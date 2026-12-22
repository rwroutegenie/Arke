//! The tree size window: scanning, the rows and the buttons.

use std::collections::HashSet;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, ClipboardItem, Context, FocusHandle, Focusable,
    IntoElement, KeyBinding, MouseButton, MouseDownEvent, Pixels, Point, Render, ScrollStrategy,
    UniformListScrollHandle, Window, WindowControlArea, WindowOptions, actions, deferred, div,
    prelude::*, px, relative, size, uniform_list,
};
use routgenie_core::filetype::FileKind;
use routgenie_core::format::format_size;
use routgenie_core::takeover::Target;
use rust_i18n::t;

use super::{Shared, Tree, scan};
use crate::chrome::ChromeExt as _;
use crate::explorer::{Services, caption_buttons, kind_icon, spawn_thread};
use crate::shell::FileOp;
use crate::theme::{self, UiFont as _};

actions!(
    size_tree,
    [
        /// Closes the window.
        CloseTree,
        /// Moves the selection to the next row.
        RowDown,
        /// Moves the selection to the previous row.
        RowUp,
        /// Opens the selected folder, or goes into it.
        RowOpen,
        /// Closes the selected folder, or goes to the folder holding the item.
        RowClose,
    ]
);

/// What a row of the menu does to node `id`.
type Act = fn(&mut SizeTree, u32, &mut Context<SizeTree>);

const CONTEXT: &str = "SizeTree";
const ROW_H: f32 = 26.;
const INDENT: f32 = 18.;

/// Adds the window's keys.
pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", CloseTree, Some(CONTEXT)),
        KeyBinding::new("ctrl-w", CloseTree, Some(CONTEXT)),
        KeyBinding::new("down", RowDown, Some(CONTEXT)),
        KeyBinding::new("up", RowUp, Some(CONTEXT)),
        KeyBinding::new("right", RowOpen, Some(CONTEXT)),
        KeyBinding::new("left", RowClose, Some(CONTEXT)),
    ]);
}

/// Opens a window for `folder`, scanning it at once.
pub(crate) fn open(services: Services, folder: PathBuf, cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(980.), px(700.)), cx);
    let result = cx.open_window(
        WindowOptions {
            window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some(window_title(&folder).into()),
                appears_transparent: true,
                ..Default::default()
            }),
            window_decorations: Some(crate::chrome::DECORATIONS),
            focus: true,
            app_id: crate::app_windows::window_app_id(),
            window_min_size: Some(size(px(560.), px(380.))),
            window_background: if theme::mica() {
                gpui::WindowBackgroundAppearance::MicaBackdrop
            } else {
                gpui::WindowBackgroundAppearance::Opaque
            },
            ..Default::default()
        },
        move |window, cx| cx.new(|cx| SizeTree::new(services, folder, window, cx)),
    );
    if let Err(err) = result {
        log::error!("cannot open the tree size window: {err:#}");
    }
}

fn window_title(folder: &std::path::Path) -> String {
    let name = folder.file_name().map_or_else(
        || folder.to_string_lossy().into_owned(),
        |n| n.to_string_lossy().into_owned(),
    );
    format!("{name} - {}", t!("tree.title"))
}

struct SizeTree {
    services: Services,
    folder: PathBuf,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    shared: Arc<Shared>,
    scanning: bool,
    cancel: Arc<AtomicBool>,
    /// Files, bytes and unreadable folders of the whole tree, as of the last redraw.
    totals: (u64, u64, u64),
    /// The row menu: the node and where it was asked for.
    menu: Option<(u32, Point<Pixels>)>,
    /// A delete waiting for the user's yes: the node, and whether it goes to the trash.
    confirm: Option<(u32, bool)>,
    expanded: HashSet<u32>,
    /// What is drawn: node and depth, in order.
    rows: Vec<(u32, u16)>,
    selected: Option<u32>,
    error: Option<String>,
    /// Bumped by each scan: a scan that was replaced says nothing more.
    generation: u64,
}

impl Focusable for SizeTree {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl SizeTree {
    fn new(
        services: Services,
        folder: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        crate::workspace::apply_theme(window, cx);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let mut this = Self {
            services,
            folder,
            focus,
            scroll: UniformListScrollHandle::new(),
            shared: Arc::new(Shared::default()),
            scanning: false,
            cancel: Arc::new(AtomicBool::new(false)),
            totals: (0, 0, 0),
            menu: None,
            confirm: None,
            expanded: HashSet::new(),
            rows: Vec::new(),
            selected: None,
            error: None,
            generation: 0,
        };
        this.start(cx);
        this
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        self.cancel.store(true, Ordering::Relaxed);
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel = Arc::clone(&cancel);
        self.generation += 1;
        let generation = self.generation;
        let shared = Arc::new(Shared {
            tree: std::sync::Mutex::new(Tree::new(&self.folder)),
            done: AtomicBool::new(false),
        });
        self.shared = Arc::clone(&shared);
        self.scanning = true;
        self.error = None;
        self.menu = None;
        self.confirm = None;
        self.expanded = HashSet::from([0]);
        self.selected = Some(0);
        self.refresh();
        let fs = Arc::clone(&self.services.fs);
        let folder = self.folder.clone();
        let filling = Arc::clone(&shared);
        spawn_thread("tree-size-scan", move || {
            scan(&*fs, &folder, &cancel, &filling);
            filling.done.store(true, Ordering::Release);
        });
        // The window follows the scan: what it has found is drawn a few times a second, biggest
        // first, so a folder that grows past another takes its place above it.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
                let more = this
                    .update(cx, |this, cx| {
                        if this.generation != generation {
                            return false;
                        }
                        let finished = shared.done.load(Ordering::Acquire);
                        this.refresh();
                        if finished {
                            this.scanning = false;
                        }
                        cx.notify();
                        !finished
                    })
                    .unwrap_or(false);
                if !more {
                    return;
                }
            }
        })
        .detach();
        cx.notify();
    }

    /// Reads the tree as it is now: the totals, and the rows of the folders that are open.
    fn refresh(&mut self) {
        let Ok(tree) = self.shared.tree.lock() else {
            return;
        };
        self.totals = (tree.nodes[0].files, tree.nodes[0].size, tree.unreadable);
        self.rows.clear();
        let mut stack = vec![(0_u32, 0_u16)];
        while let Some((id, depth)) = stack.pop() {
            self.rows.push((id, depth));
            if self.expanded.contains(&id) {
                for child in tree.sorted(id).into_iter().rev() {
                    stack.push((child, depth + 1));
                }
            }
        }
    }

    fn row_of(&self, id: u32) -> Option<usize> {
        self.rows.iter().position(|(n, _)| *n == id)
    }

    fn toggle(&mut self, id: u32) {
        let folder = self.shared.tree.lock().is_ok_and(|t| {
            let n = &t.nodes[id as usize];
            n.dir && !n.children.is_empty()
        });
        if folder && !self.expanded.remove(&id) {
            self.expanded.insert(id);
        }
        self.refresh();
    }

    fn select_row(&mut self, ix: usize, cx: &mut Context<Self>) {
        if let Some((id, _)) = self.rows.get(ix) {
            self.selected = Some(*id);
            self.scroll.scroll_to_item(ix, ScrollStrategy::Nearest);
            cx.notify();
        }
    }

    fn step(&mut self, down: bool, cx: &mut Context<Self>) {
        let at = self.selected.and_then(|id| self.row_of(id)).unwrap_or(0);
        let to = if down {
            (at + 1).min(self.rows.len().saturating_sub(1))
        } else {
            at.saturating_sub(1)
        };
        self.select_row(to, cx);
    }

    fn open_selected(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected else { return };
        if !self.expanded.contains(&id) {
            self.toggle(id);
        } else if let Some(first) = self
            .shared
            .tree
            .lock()
            .ok()
            .and_then(|t| t.sorted(id).first().copied())
        {
            self.selected = Some(first);
        }
        if let Some(ix) = self.selected.and_then(|id| self.row_of(id)) {
            self.scroll.scroll_to_item(ix, ScrollStrategy::Nearest);
        }
        cx.notify();
    }

    fn close_selected(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.selected else { return };
        if self.expanded.contains(&id) {
            self.toggle(id);
        } else if id != 0
            && let Ok(tree) = self.shared.tree.lock()
        {
            self.selected = Some(tree.nodes[id as usize].parent);
        }
        if let Some(ix) = self.selected.and_then(|id| self.row_of(id)) {
            self.scroll.scroll_to_item(ix, ScrollStrategy::Nearest);
        }
        cx.notify();
    }

    /// The path and kind of node `id`.
    fn item(&self, id: u32) -> Option<(PathBuf, bool)> {
        let tree = self.shared.tree.lock().ok()?;
        Some((tree.path_of(id), tree.nodes[id as usize].dir))
    }

    fn explorer_window(cx: &App) -> Option<gpui::WindowHandle<crate::workspace::Workspace>> {
        let last = cx
            .try_global::<crate::workspace::LastActiveWindow>()
            .and_then(|l| l.0)
            .and_then(|w| w.downcast::<crate::workspace::Workspace>());
        last.or_else(|| {
            cx.windows()
                .into_iter()
                .rev()
                .find_map(|w| w.downcast::<crate::workspace::Workspace>())
        })
    }

    /// Shows node `id` in Routgenie Explorer: a folder is opened, a file is selected in its folder.
    fn show_in_explorer(&mut self, id: u32, enter: bool, cx: &mut Context<Self>) {
        let Some((path, dir)) = self.item(id) else {
            return;
        };
        let (folder, select) = match (enter && dir, path.parent(), path.file_name()) {
            (true, ..) | (false, None, _) | (false, _, None) => (path, Vec::new()),
            (false, Some(parent), Some(name)) => (
                parent.to_path_buf(),
                vec![Arc::<str>::from(name.to_string_lossy().as_ref())],
            ),
        };
        if let Some(window) = Self::explorer_window(cx) {
            let _ = window.update(cx, |workspace, window, cx| {
                workspace.open_external(Target::Folder(folder), select, window, cx);
                window.activate_window();
            });
        }
    }

    fn reveal(&mut self, id: u32, cx: &mut Context<Self>) {
        let Some((path, _)) = self.item(id) else {
            return;
        };
        let shell = Arc::clone(&self.services.shell);
        let (tx, rx) = flume::bounded::<Result<(), String>>(1);
        spawn_thread("tree-size-reveal", move || {
            let _ = tx.send(
                shell
                    .reveal_in_explorer(&path, true)
                    .map_err(|e| e.to_string()),
            );
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Err(e)) = rx.recv_async().await {
                let _ = this.update(cx, |this, cx| {
                    this.error = Some(e);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Opens a file with its program, a folder in Routgenie Explorer.
    fn open_item(&mut self, id: u32, cx: &mut Context<Self>) {
        let Some((path, dir)) = self.item(id) else {
            return;
        };
        if dir {
            self.show_in_explorer(id, true, cx);
            return;
        }
        let shell = Arc::clone(&self.services.shell);
        spawn_thread("tree-size-open", move || {
            if let Err(e) = shell.open(&path, None) {
                log::warn!("cannot open {}: {e}", path.display());
            }
        });
    }

    fn copy_path(&mut self, id: u32, cx: &mut Context<Self>) {
        if let Some((path, _)) = self.item(id) {
            cx.write_to_clipboard(ClipboardItem::new_string(
                path.to_string_lossy().into_owned(),
            ));
        }
    }

    fn properties(&mut self, id: u32, cx: &mut Context<Self>) {
        if let Some(target) = self.item(id) {
            crate::properties::open(self.services.clone(), vec![target], cx);
        }
    }

    /// Deletes the item the user said yes to, off the window's thread, then takes it out of the
    /// tree.
    fn delete_confirmed(&mut self, cx: &mut Context<Self>) {
        let Some((id, recycle)) = self.confirm.take() else {
            return;
        };
        let Some((path, _)) = self.item(id) else {
            return;
        };
        let shell = Arc::clone(&self.services.shell);
        let (tx, rx) = flume::bounded::<Result<(), String>>(1);
        spawn_thread("tree-size-delete", move || {
            let op = FileOp::Delete {
                paths: vec![path],
                recycle,
            };
            let _ = tx.send(
                shell
                    .file_op(&op, None)
                    .map(|_| ())
                    .map_err(|e| e.to_string()),
            );
        });
        cx.spawn(async move |this, cx| {
            let Ok(result) = rx.recv_async().await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(()) => {
                        if let Ok(mut tree) = this.shared.tree.lock() {
                            let parent = tree.nodes[id as usize].parent;
                            tree.remove(id);
                            if this.selected == Some(id) {
                                this.selected = Some(parent);
                            }
                        }
                        this.expanded.remove(&id);
                        this.refresh();
                    }
                    Err(e) => this.error = Some(e),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one row: bar, name and three columns"
    )]
    fn render_rows(&mut self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Ok(tree) = self.shared.tree.lock() else {
            return Vec::new();
        };
        let (selected_id, open_ids) = (self.selected, &self.expanded);
        range
            .filter_map(|ix| self.rows.get(ix).map(|r| (ix, *r)))
            .map(|(ix, (id, depth))| {
                let node = &tree.nodes[id as usize];
                let parent_size = tree.nodes[node.parent as usize].size;
                let share = if id == 0 || parent_size == 0 {
                    1.0
                } else {
                    node.size as f32 / parent_size as f32
                };
                let open = open_ids.contains(&id);
                let has_kids = !node.children.is_empty();
                let selected = selected_id == Some(id);
                let chevron = if !has_kids {
                    ""
                } else if open {
                    "\u{25be}"
                } else {
                    "\u{25b8}"
                };
                div()
                    .id(("size-row", ix))
                    .relative()
                    .h(px(ROW_H))
                    .w_full()
                    .flex()
                    .items_center()
                    .when(selected, |d| d.bg(theme::selection()))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                            this.selected = Some(id);
                            this.confirm = None;
                            this.menu = Some((id, event.position));
                            cx.notify();
                        }),
                    )
                    .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                        this.selected = Some(id);
                        this.menu = None;
                        if event.click_count() >= 2 {
                            this.toggle(id);
                        }
                        cx.notify();
                    }))
                    // The share of the folder it is in, like TreeSize's bars.
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top(px(2.))
                            .bottom(px(2.))
                            .w(relative(share.clamp(0., 1.)))
                            .bg(theme::selection())
                            .opacity(0.45),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap(theme::s_6())
                            .pl(px(8. + f32::from(depth) * INDENT))
                            .child(
                                div()
                                    .id(("size-chev", ix))
                                    .w(px(14.))
                                    .flex_none()
                                    .text_color(theme::text_muted())
                                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                        this.selected = Some(id);
                                        this.toggle(id);
                                        cx.stop_propagation();
                                        cx.notify();
                                    }))
                                    .child(chevron),
                            )
                            .child(kind_icon(
                                if node.dir { FileKind::Folder } else { FileKind::Other },
                                px(16.),
                            ))
                            .child(div().min_w_0().truncate().child(node.name.clone())),
                    )
                    .child(
                        div()
                            .w(px(96.))
                            .flex_none()
                            .text_right()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(format_size(node.size)),
                    )
                    .child(
                        div()
                            .w(px(76.))
                            .flex_none()
                            .text_right()
                            .text_color(theme::text_muted())
                            .child(if id == 0 {
                                String::new()
                            } else {
                                format!("{:.1} %", share * 100.)
                            }),
                    )
                    .child(
                        div()
                            .w(px(88.))
                            .flex_none()
                            .pr(theme::s_12())
                            .text_right()
                            .text_color(theme::text_muted())
                            .child(if node.dir { node.files.to_string() } else { String::new() }),
                    )
                    .into_any_element()
            })
            .collect()
    }

    fn title_bar(&self, window: &Window) -> AnyElement {
        div()
            .flex_none()
            .h(px(44.))
            .flex()
            .items_center()
            .child(
                div()
                    .id("tree-titlebar")
                    .caption_area(WindowControlArea::Drag)
                    .flex_1()
                    .h_full()
                    .px(theme::s_16())
                    .when(cfg!(target_os = "macos"), |d| d.pl(px(80.)))
                    .flex()
                    .items_center()
                    .text_size(theme::fs_13())
                    .text_color(theme::text_muted())
                    .child(div().truncate().child(window_title(&self.folder))),
            )
            .child(div().pr(theme::s_8()).child(caption_buttons(window)))
            .into_any_element()
    }

    fn header() -> AnyElement {
        let cell = |w: f32, label: String| div().w(px(w)).flex_none().text_right().child(label);
        div()
            .flex_none()
            .h(px(ROW_H))
            .flex()
            .items_center()
            .text_size(theme::fs_12())
            .text_color(theme::text_muted())
            .border_b_1()
            .border_color(theme::line())
            .child(
                div()
                    .flex_1()
                    .pl(px(8.))
                    .child(t!("tree.col_name").to_string()),
            )
            .child(cell(96., t!("tree.col_size").to_string()))
            .child(cell(76., t!("tree.col_percent").to_string()))
            .child(
                div()
                    .w(px(88.))
                    .flex_none()
                    .pr(theme::s_12())
                    .text_right()
                    .child(t!("tree.col_files").to_string()),
            )
            .into_any_element()
    }

    /// "Move to the trash?" / "Delete for good?" with Yes and Cancel, above the footer.
    fn confirm_strip(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (id, recycle) = self.confirm?;
        let name = self.shared.tree.lock().ok()?.nodes[id as usize]
            .name
            .clone();
        let question = if recycle {
            t!("tree.confirm_trash", name = name)
        } else {
            t!("tree.confirm_delete", name = name)
        };
        let button = |key: &'static str, label: String, yes: bool| {
            crate::components::Button::new(key, label)
                .in_row()
                .key_stop()
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if yes {
                        this.delete_confirmed(cx);
                    } else {
                        this.confirm = None;
                        cx.notify();
                    }
                }))
                .into_any_element()
        };
        Some(
            div()
                .flex_none()
                .mx(theme::s_8())
                .mt(theme::s_8())
                .px(theme::s_12())
                .py(theme::s_8())
                .rounded(theme::r_12())
                .bg(theme::danger_wash(false))
                .border_1()
                .border_color(theme::danger_line())
                .flex()
                .items_center()
                .gap(theme::s_8())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(question.into_owned()),
                )
                .child(button("tree-yes", t!("tree.yes").to_string(), true))
                .child(button("tree-no", t!("tree.cancel").to_string(), false))
                .into_any_element(),
        )
    }

    /// The right-click menu of a row, over everything.
    fn row_menu(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (id, at) = self.menu?;
        let root = id == 0;
        let mut rows: Vec<(String, Act, bool)> = vec![
            (
                t!("tree.open").to_string(),
                |t, id, cx| t.open_item(id, cx),
                false,
            ),
            (
                t!("tree.show_here").to_string(),
                |t, id, cx| t.show_in_explorer(id, false, cx),
                false,
            ),
            (
                t!("tree.reveal").to_string(),
                |t, id, cx| t.reveal(id, cx),
                false,
            ),
            (
                t!("tree.copy_path").to_string(),
                |t, id, cx| t.copy_path(id, cx),
                false,
            ),
            (
                t!("menu.properties").to_string(),
                |t, id, cx| t.properties(id, cx),
                false,
            ),
        ];
        if !root {
            rows.push((
                t!("tree.trash").to_string(),
                |t, id, _| t.confirm = Some((id, true)),
                true,
            ));
            rows.push((
                t!("tree.delete_forever").to_string(),
                |t, id, _| t.confirm = Some((id, false)),
                false,
            ));
        }
        let bounds = window.bounds().size;
        let (w, h) = (
            240.,
            12. + 30. * f32::from(u8::try_from(rows.len()).unwrap_or(9)),
        );
        let x = f32::from(at.x)
            .min(f32::from(bounds.width) - w - 8.)
            .max(8.);
        let y = f32::from(at.y)
            .min(f32::from(bounds.height) - h - 8.)
            .max(8.);
        let items = rows
            .into_iter()
            .enumerate()
            .map(|(ix, (label, act, rule))| {
                div()
                    .id(("tree-menu", ix))
                    .h(px(30.))
                    .px(theme::s_12())
                    .flex()
                    .items_center()
                    .rounded(theme::r_12())
                    .when(rule, |d| {
                        d.mt(px(4.)).border_t_1().border_color(theme::line())
                    })
                    .hover(|s| s.bg(theme::selection()))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.menu = None;
                        act(this, id, cx);
                        cx.notify();
                    }))
                    .child(label)
            });
        Some(
            deferred(
                div()
                    .id("tree-menu-backdrop")
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                            this.menu = None;
                            cx.notify();
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                            this.menu = None;
                            cx.notify();
                        }),
                    )
                    .child(
                        div()
                            .id("tree-menu-panel")
                            .absolute()
                            .left(px(x))
                            .top(px(y))
                            .w(px(w))
                            .p(px(6.))
                            .rounded(theme::r_12())
                            .bg(theme::card())
                            .border_1()
                            .border_color(theme::line())
                            .shadow(theme::elev_1())
                            .occlude()
                            .children(items),
                    ),
            )
            .with_priority(1)
            .into_any_element(),
        )
    }

    fn footer(&self, cx: &mut Context<Self>) -> AnyElement {
        let (files, bytes, unreadable) = self.totals;
        let mut status = if self.scanning {
            t!("tree.scanning", files = files, size = format_size(bytes)).into_owned()
        } else {
            t!("tree.done", files = files, size = format_size(bytes)).into_owned()
        };
        if unreadable > 0 && !self.scanning {
            status.push_str(" · ");
            status.push_str(&t!("tree.skipped", count = unreadable));
        }
        let have = self.selected.is_some();
        let button = |id: &'static str, label: String, on: fn(&mut Self, &mut Context<Self>)| {
            crate::components::Button::new(id, label)
                .in_row()
                .key_stop()
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| on(this, cx)))
                .into_any_element()
        };
        div()
            .flex_none()
            .px(theme::s_16())
            .py(theme::s_12())
            .flex()
            .items_center()
            .gap(theme::s_8())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(theme::fs_12())
                    .text_color(if self.error.is_some() {
                        theme::danger()
                    } else {
                        theme::text_muted()
                    })
                    .child(self.error.clone().unwrap_or(status)),
            )
            .when(have, |d| {
                d.child(button(
                    "tree-show",
                    t!("tree.show_here").to_string(),
                    |this, cx| {
                        if let Some(id) = this.selected {
                            this.show_in_explorer(id, false, cx);
                        }
                    },
                ))
                .child(button(
                    "tree-reveal",
                    t!("tree.reveal").to_string(),
                    |this, cx| {
                        if let Some(id) = this.selected {
                            this.reveal(id, cx);
                        }
                    },
                ))
            })
            .child(if self.scanning {
                button("tree-stop", t!("tree.stop").to_string(), |this, cx| {
                    this.cancel.store(true, Ordering::Relaxed);
                    cx.notify();
                })
            } else {
                button("tree-rescan", t!("tree.rescan").to_string(), Self::start)
            })
            .into_any_element()
    }
}

impl Render for SizeTree {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::a11y::sync(window);
        crate::redraw::drawing(cx.entity_id());
        let list = if self.rows.is_empty() {
            div()
                .p(theme::s_16())
                .text_color(theme::text_muted())
                .child(if self.scanning {
                    t!(
                        "tree.scanning",
                        files = self.totals.0,
                        size = format_size(self.totals.1)
                    )
                    .into_owned()
                } else {
                    t!("tree.empty").into_owned()
                })
                .into_any_element()
        } else {
            uniform_list(
                "size-tree-rows",
                self.rows.len(),
                cx.processor(|this, range: Range<usize>, _, cx| this.render_rows(range, cx)),
            )
            .track_scroll(&self.scroll)
            .size_full()
            .into_any_element()
        };
        div()
            .id("size-tree")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &CloseTree, window, _| {
                this.cancel.store(true, Ordering::Relaxed);
                window.remove_window();
            }))
            .on_action(cx.listener(|this, _: &RowDown, _, cx| this.step(true, cx)))
            .on_action(cx.listener(|this, _: &RowUp, _, cx| this.step(false, cx)))
            .on_action(cx.listener(|this, _: &RowOpen, _, cx| this.open_selected(cx)))
            .on_action(cx.listener(|this, _: &RowClose, _, cx| this.close_selected(cx)))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::frame())
            .ui_font()
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .child(self.title_bar(window))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .mx(theme::s_8())
                    .rounded(theme::r_12())
                    .bg(theme::paper())
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .child(Self::header())
                    .child(div().flex_1().min_h_0().child(list)),
            )
            .children(self.confirm_strip(cx))
            .child(self.footer(cx))
            .children(self.row_menu(window, cx))
            .children(crate::chrome::resize_frame(window))
    }
}
