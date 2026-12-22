//! Menus drawn inside their owner window, for macOS.
//!
//! GPUI has no popup window there (`WindowKind::AnchoredPopup` is rejected), so each menu level
//! is an element drawn over the window that owns it, by [`Host`] at the end of the window's view
//! tree. The same [`PopupState`] places it (the window's own area plays the monitor), so a menu
//! opens at the pointer, flips where it doesn't fit and has its submenus beside it as everywhere
//! else; it can only not reach past the window's edge.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, AnyWindowHandle, App, Bounds, Context, DispatchPhase, InteractiveElement as _,
    IntoElement, MouseButton, MouseDownEvent, ParentElement as _, Point, Render, Styled as _,
    Window, canvas, deferred, div, point, px,
};

use super::{Anchor, Cell, Content, Dismiss, Group, Monitor, PopupState, rect_to_screen};

struct Entry {
    owner: AnyWindowHandle,
    state: Rc<PopupState>,
    content: Content,
    dismiss: Dismiss,
}

thread_local! {
    static ENTRIES: RefCell<Vec<Entry>> = const { RefCell::new(Vec::new()) };
}

/// Opens a level of a menu in window `owner`: it is drawn by that window's [`Host`] from now on.
pub(super) fn open(
    owner: AnyWindowHandle,
    anchor: Anchor,
    group: &Group,
    content: Content,
    dismiss: Dismiss,
    cx: &mut App,
) -> Option<Rc<PopupState>> {
    let own_monitor = owner
        .update(cx, |_, window, _| {
            let area = rect_to_screen(
                window,
                Bounds::new(Point::default(), window.viewport_size()),
            );
            Monitor {
                bounds: area,
                work: area,
                scale: window.scale_factor(),
            }
        })
        .ok()?;
    let monitor = match &anchor {
        Anchor::Beside { parent, .. } => parent.upgrade()?.monitor.get(),
        Anchor::At(..) | Anchor::Below { .. } => own_monitor,
    };
    let state = Rc::new(PopupState {
        anchor,
        monitor: Cell::new(monitor),
        panel: Cell::new(None),
        placed: Cell::new(None),
        moves: Cell::new(0),
        frame: Cell::new(None),
        left: Cell::new(false),
        opened_up: Cell::new(None),
        window: Cell::new(None),
        group: group.clone(),
        moved_to: Cell::new(None),
        passing: Cell::new(None),
    });
    group.0.borrow_mut().push(owner);
    ENTRIES.with(|entries| {
        entries.borrow_mut().push(Entry {
            owner,
            state: Rc::clone(&state),
            content,
            dismiss,
        });
    });
    let _ = owner.update(cx, |_, window, _| window.refresh());
    Some(state)
}

/// The view at the end of a window's tree that draws its open menus.
pub struct Host;

/// `window`'s menu layer, to add last in its root view.
pub fn layer(window: &mut Window, cx: &mut App) -> AnyElement {
    window
        .use_keyed_state("routgenie-inline-menus", cx, |_, _| Host)
        .into_any_element()
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = window.window_handle();
        let levels: Vec<(Rc<PopupState>, Content, Dismiss)> = ENTRIES.with(|entries| {
            entries
                .borrow()
                .iter()
                .filter(|e| e.owner == owner)
                .map(|e| {
                    (
                        Rc::clone(&e.state),
                        Rc::clone(&e.content),
                        Rc::clone(&e.dismiss),
                    )
                })
                .collect()
        });
        if levels.is_empty() {
            return div().into_any_element();
        }
        let origin = window.bounds().origin;
        let scale = window.scale_factor();
        let mut layer = div().absolute().top_0().left_0().size_full();
        let mut shown: Vec<Rc<PopupState>> = Vec::new();
        let mut dismisses: Vec<Dismiss> = Vec::new();
        for (state, content, dismiss) in levels {
            let Some(panel) = content(state.max_height(), window, cx) else {
                ENTRIES.with(|entries| {
                    entries
                        .borrow_mut()
                        .retain(|e| !Rc::ptr_eq(&e.state, &state));
                });
                continue;
            };
            let at = state.placed.get().map(|r| {
                point(
                    px(r.left as f32 / scale) - origin.x,
                    px(r.top as f32 / scale) - origin.y,
                )
            });
            let measured = Rc::clone(&state);
            layer = layer.child(
                div()
                    .absolute()
                    .left(at.map_or(px(0.), |p| p.x))
                    .top(at.map_or(px(0.), |p| p.y))
                    // Until the panel is measured and placed it is laid out unseen.
                    .when(at.is_none(), |d| d.opacity(0.))
                    .on_children_prepainted(move |bounds, window, cx| {
                        if let Some(panel) = bounds.first() {
                            measured.drawn(*panel, window, cx);
                        }
                    })
                    .child(panel),
            );
            shown.push(state);
            dismisses.push(dismiss);
        }
        // A press beside every panel closes the menu; it still reaches what is under it.
        let outside = shown.clone();
        layer = layer.child(
            canvas(
                |_, _, _| (),
                move |_, (), window, _| {
                    let panels = outside.clone();
                    let dismisses = dismisses.clone();
                    window.on_mouse_event(move |e: &MouseDownEvent, phase, _, cx| {
                        // A right press opens a menu of its own, which replaces this one.
                        if phase != DispatchPhase::Capture
                            || e.button == MouseButton::Right
                            || panels.iter().any(|s| s.on_panel(e.position))
                        {
                            return;
                        }
                        let dismisses = dismisses.clone();
                        cx.defer(move |cx| {
                            for dismiss in &dismisses {
                                dismiss(cx);
                            }
                        });
                    });
                },
            )
            .absolute()
            .size_full(),
        );
        deferred(layer).with_priority(100).into_any_element()
    }
}
