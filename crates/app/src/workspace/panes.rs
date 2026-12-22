//! Dual pane: splitting a tab and merging two, the panes' layout, and drawing the area under the
//! title row with the divider between the panes and their shared preview.

use std::path::{Path, PathBuf};
use std::time::Instant;

use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{
    AnyElement, Bounds, Context, EntityId, MouseDownEvent, MouseMoveEvent, Pixels, Window, canvas,
    div, prelude::*, px,
};
use rust_i18n::t;

use super::layout_tree::{Node, drag_divider};
use super::{DraggedTab, Tab, Workspace};
use crate::explorer::PaneInfo;
use crate::splitter::{DragEnd, Splitter};
use crate::theme;

/// Minimum width of each side in dual pane.
fn pane_min() -> gpui::Pixels {
    crate::theme::scaled_px(420.)
}

thread_local! {
    /// Where each split of a tab's layout tree (by its path from the root) was drawn last, to turn
    /// the pointer's place into a share while a divider is dragged.
    static SPLIT_BOUNDS: RefCell<HashMap<Vec<u8>, Bounds<Pixels>>> = RefCell::new(HashMap::new());
    /// The divider of the layout tree being dragged: its split's path and the child it follows.
    static GUTTER: RefCell<Option<(Vec<u8>, usize)>> = const { RefCell::new(None) };
}

/// Size of one square of the drop targets drawn in the middle of a pane while a tab is dragged.
fn zone_size() -> Pixels {
    crate::theme::scaled_px(44.)
}

impl Tab {
    /// The panes' arrangement as a tree: the one kept for three or more, or what the ratio and
    /// direction say for two.
    pub(super) fn tree(&self) -> Node {
        if let Some(layout) = &self.layout {
            return layout.clone();
        }
        let ids: Vec<EntityId> = self.panes.iter().map(|p| p.view.entity_id()).collect();
        match ids.as_slice() {
            [only] => Node::Leaf(*only),
            [a, b] => Node::Split {
                stacked: self.stacked,
                kids: vec![
                    (Node::Leaf(*a), self.ratio),
                    (Node::Leaf(*b), 1. - self.ratio),
                ],
            },
            _ => Node::Split {
                stacked: false,
                kids: ids.iter().map(|id| (Node::Leaf(*id), 1.)).collect(),
            },
        }
    }

    /// Takes `root` as the arrangement: the panes in its drawing order, two of them back in the
    /// ratio and direction a tab keeps for a pair. The active pane stays the same one.
    pub(super) fn apply_tree(&mut self, root: Node) {
        let leaves = root.leaves();
        let active = self.panes.get(self.active_pane).map(|p| p.view.entity_id());
        self.panes.sort_by_key(|p| {
            leaves
                .iter()
                .position(|l| *l == p.view.entity_id())
                .unwrap_or(usize::MAX)
        });
        self.active_pane = active
            .and_then(|id| self.panes.iter().position(|p| p.view.entity_id() == id))
            .unwrap_or(0);
        match root.as_pair() {
            Some((stacked, ratio)) if self.panes.len() == 2 => {
                self.stacked = stacked;
                self.ratio = ratio.clamp(0.2, 0.8);
                self.layout = None;
            }
            _ if self.panes.len() <= 1 => self.layout = None,
            _ => self.layout = Some(root),
        }
    }
}

/// Where a tab dropped on the content area goes next to the one shown there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dock {
    Left,
    Right,
    Up,
    Down,
}

impl Dock {
    /// The dropped tab is the first pane (the left or the top one).
    const fn first(self) -> bool {
        matches!(self, Self::Left | Self::Up)
    }

    /// The panes are one above the other.
    const fn stacked(self) -> bool {
        matches!(self, Self::Up | Self::Down)
    }
}

/// A split tab put together by dragging a tab onto another (`merge_tabs`): what the dragged tab
/// had of its own, so closing the split gives both tabs back (#1300).
pub(super) struct Merged {
    /// The dragged tab's id and its side.
    id: u64,
    side: gpui::EntityId,
    pinned: bool,
    name: Option<String>,
    /// The split tab took its pin from the dragged tab.
    carried: bool,
}

impl Merged {
    /// The split tab was pinned or unpinned since: that is the choice for the tab left after
    /// closing the split, and the dragged tab comes back without a pin.
    pub(super) fn repinned(&mut self) {
        self.pinned = false;
        self.name = None;
        self.carried = false;
    }
}

impl Workspace {
    /// Splits a tab into two panes, opening `path` on the right as the active side. In a pinned
    /// tab that side isn't pinned: it opens on the tab's own folder, so kept there it could never
    /// show another one (#1366).
    pub(crate) fn split(
        &mut self,
        tab_ix: usize,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.tabs.get(tab_ix).is_none_or(Tab::is_split) {
            return;
        }
        let mut pane = self.make_pane(path, None, Instant::now(), window, cx);
        self.split_cue.0 = Some(pane.view.entity_id());
        self.split_cue.1.fire();
        let tab = &mut self.tabs[tab_ix];
        tab.hold_all();
        pane.free = tab.pinned;
        tab.panes.push(pane);
        tab.active_pane = 1;
        tab.ratio = 0.5;
        tab.stacked = false;
        self.active = tab_ix;
        self.focus_active(window, cx);
        cx.notify();
    }

    /// Unsplits, keeping `keep` and closing the other side, as closing a tab does: Ctrl+Shift+T
    /// brings it back as a tab of its own. Splitting and unsplitting over and over doesn't pile
    /// up tabs (#796). A split put together from two tabs comes apart into them instead (#1300).
    pub(super) fn unsplit(
        &mut self,
        tab_ix: usize,
        keep: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tab) = self.tabs.get(tab_ix).filter(|t| t.is_split()) else {
            return;
        };
        if tab.merged.is_some() {
            self.take_apart(tab_ix, keep, window, cx);
            return;
        }
        self.close_pane(tab_ix, 1 - keep.min(1), window, cx);
    }

    /// Splits tab `tab_ix`, put together from two tabs (`merge_tabs`), into them again: the side
    /// that came from the dragged tab is that tab once more, right after this one, with its id,
    /// pin and name. Side `keep` is the one shown after.
    fn take_apart(
        &mut self,
        tab_ix: usize,
        keep: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tab = &mut self.tabs[tab_ix];
        let Some(merged) = tab.merged.take() else {
            return;
        };
        let Some(side) = tab
            .panes
            .iter()
            .position(|p| p.view.entity_id() == merged.side)
        else {
            return;
        };
        let shown = tab.panes[keep.min(1)].view.entity_id();
        let mut pane = tab.panes.remove(side);
        pane.free = false;
        tab.active_pane = 0;
        tab.synced = false;
        if tab.compare.take().is_some() {
            for half in [&tab.panes[0], &pane] {
                half.view.update(cx, |e, cx| e.set_compare(None, cx));
            }
        }
        if merged.carried {
            tab.pinned = false;
            tab.name = None;
        }
        let mut back = Tab::new(pane);
        back.id = merged.id;
        back.pinned = merged.pinned;
        back.name = merged.name;
        // A new tab takes its share again.
        self.release_tab_widths();
        self.tabs.insert(tab_ix + 1, back);
        self.keep_pins_first();
        self.active = self
            .tabs
            .iter()
            .position(|t| t.panes.iter().any(|p| p.view.entity_id() == shown))
            .unwrap_or(0);
        self.sync_locks(cx);
        self.focus_active(window, cx);
        cx.notify();
    }

    /// Drops tab `from` on an edge of the content area: merges it with tab `into` as a split, `from`
    /// on the side `dock` says (left or right, above or below).
    /// A pinned `from` keeps its pin: the merged tab is pinned too, in the place `from` had, so
    /// closing a side later doesn't leave the pinned folder behind as an ordinary tab (#1300).
    pub(crate) fn merge_tabs(
        &mut self,
        from: usize,
        into: usize,
        dock: Dock,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if from == into
            || from >= self.tabs.len()
            || into >= self.tabs.len()
            || self.tabs[from].is_split()
            || self.tabs[into].is_split()
        {
            return;
        }
        let moved = self.tabs.remove(from);
        let mut into = if from < into { into - 1 } else { into };
        self.tabs[into].synced = false;
        let carries_pin = moved.pinned && !self.tabs[into].pinned;
        // Closing the split gives both tabs back (#1300).
        let merged = moved.panes.first().map(|pane| Merged {
            id: moved.id,
            side: pane.view.entity_id(),
            pinned: moved.pinned,
            name: moved.name.clone(),
            carried: carries_pin,
        });
        let tab = &mut self.tabs[into];
        tab.merged = merged;
        if carries_pin {
            tab.pinned = true;
            tab.name = moved.name;
        }
        if dock.first() {
            let mut panes = moved.panes;
            panes.append(&mut tab.panes);
            tab.panes = panes;
            tab.active_pane = 0;
        } else {
            tab.panes.extend(moved.panes);
            tab.active_pane = 1;
        }
        tab.hold_all();
        tab.ratio = 0.5;
        tab.stacked = dock.stacked();
        if carries_pin {
            // Back among the pinned tabs, where `from` was (they are always a prefix).
            let pinned = self.tabs.iter().filter(|t| t.pinned).count();
            let to = from.min(pinned - 1);
            let merged = self.tabs.remove(into);
            self.tabs.insert(to, merged);
            into = to;
            self.sync_locks(cx);
        }
        self.active = into;
        self.focus_active(window, cx);
        cx.notify();
    }

    /// Drops tab `from` next to pane `target` of tab `into`, which may be split already: the pane
    /// of `from` joins its panes at the side `dock` says. A tab that isn't split yet is merged
    /// the way `merge_tabs` does.
    pub(crate) fn dock_tab(
        &mut self,
        from: usize,
        into: usize,
        target: EntityId,
        dock: Dock,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if from == into
            || from >= self.tabs.len()
            || into >= self.tabs.len()
            || self.tabs[from].is_split()
        {
            return;
        }
        if !self.tabs[into].is_split() {
            self.merge_tabs(from, into, dock, window, cx);
            return;
        }
        let moved = self.tabs.remove(from);
        let into = if from < into { into - 1 } else { into };
        let Some(pane) = moved.panes.into_iter().next() else {
            return;
        };
        let new = pane.view.entity_id();
        let tab = &mut self.tabs[into];
        tab.synced = false;
        tab.merged = None;
        if tab.compare.take().is_some() {
            for side in &tab.panes {
                side.view.update(cx, |e, cx| e.set_compare(None, cx));
            }
        }
        let target = if tab.panes.iter().any(|p| p.view.entity_id() == target) {
            target
        } else {
            tab.view().entity_id()
        };
        let mut root = tab.tree();
        root.dock(target, new, dock.stacked(), dock.first());
        tab.panes.push(pane);
        tab.hold_all();
        tab.active_pane = tab.panes.len() - 1;
        tab.apply_tree(root);
        self.active = into;
        self.focus_active(window, cx);
        cx.notify();
    }

    /// Before paint, gives each pane its layout info (split, active, the other side's folder).
    pub(super) fn sync_panes(&mut self, cx: &mut Context<Self>) {
        let tab = &self.tabs[self.active];
        let split = tab.is_split();
        // A side showing Home (#1031) has no folder in sight to preview or to send items to.
        let home = |i: usize| {
            tab.panes
                .get(i)
                .is_some_and(|p| self.home_of(p.view.entity_id()).is_some())
        };
        // Split view shows one preview for the tab, at its right end, following the active side.
        // A side in the column view previews in its own last column instead, so none is drawn
        // then: it would only say so, in a panel taking room from the columns (#806).
        let active = tab.view().read(cx);
        let shared = if split
            && tab.layout.is_none()
            && !tab.stacked
            && !home(tab.active_pane)
            && active.display.preview_pane
            && !active.columns_active()
        {
            let mins = [0, 1].map(|i| tab.panes[i].view.read(cx).bare_list_width());
            let wants = [0, 1].map(|i| tab.panes[i].view.read(cx).comfy_list_width());
            crate::explorer::shared_preview(
                self.last_viewport_width,
                self.panes_width_hint(),
                tab.ratio,
                mins,
                wants,
                crate::prefs::preview_width(),
            )
        } else {
            None
        };
        let reserve = shared.map_or(px(0.), crate::explorer::SharedPreview::reserve);
        let paths: Vec<Option<PathBuf>> = tab
            .panes
            .iter()
            .map(|p| p.view.read(cx).current_path().map(Path::to_path_buf))
            .collect();
        let last = tab.panes.len() - 1;
        for (i, pane) in tab.panes.iter().enumerate() {
            let info = PaneInfo {
                split,
                active: i == tab.active_pane,
                peer: if split && !home(1 - i.min(1)) {
                    paths[1 - i.min(1)].clone()
                } else {
                    None
                },
                synced: split && tab.synced && !tab.pinned,
                syncable: split && !tab.pinned,
                comparing: split && tab.compare.is_some(),
                pair_toggles: split && i == last,
                share: match (split && !tab.stacked, i) {
                    _ if tab.layout.is_some() => 1. / tab.panes.len() as f32,
                    (false, _) => 1.,
                    (true, 0) => tab.ratio,
                    (true, _) => 1. - tab.ratio,
                },
                reserve,
                trailing: shared.is_some() && i == last,
                preview_host: shared.filter(|_| i == tab.active_pane),
            };
            pane.view.update(cx, |e, cx| e.set_pane_info(info, cx));
        }
        self.shared_preview = shared;
    }

    /// The divider between the panes moved: they share what the tab's preview leaves at that
    /// ratio, each keeping at least `pane_min()` so the top bar and columns don't get crushed.
    fn drag_pane_gutter(&mut self, x: gpui::Pixels, window: &Window, cx: &mut Context<Self>) {
        let reserve = self
            .shared_preview
            .map_or(px(0.), crate::explorer::SharedPreview::reserve);
        let width = window.viewport_size().width - theme::sidebar_width() - reserve;
        let ratio = (x - theme::sidebar_width()) / width;
        let min = (pane_min() / width).min(0.5);
        self.tabs[self.active].ratio = ratio.clamp(min, 1. - min);
        cx.notify();
    }

    /// The divider between stacked panes moved: the top pane takes the share of the area under the
    /// title rows that the pointer is at, each keeping some height.
    fn drag_pane_gutter_y(&mut self, y: gpui::Pixels, window: &Window, cx: &mut Context<Self>) {
        let top = Self::top_rows_height(cx);
        let height = window.viewport_size().height - top - theme::paper_gap();
        let ratio = (y - top) / height;
        let min = (crate::theme::scaled_px(160.) / height).min(0.5);
        self.tabs[self.active].ratio = ratio.clamp(min, 1. - min);
        cx.notify();
    }

    /// The title row (search box, window buttons) over the tab's panes. The active pane draws it,
    /// with its own search box; it spans both panes of a split, so splitting doesn't move it.
    /// With the tabs in the title bar the window draws the title row (`title_bar.rs`), and the
    /// search is in each pane's path box.
    /// A side showing Home has Home's title row while it is the active one (#1031).
    pub(super) fn render_panes(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let home_row = self.home_title_row(window, cx);
        let title_row = home_row.or_else(|| {
            if Self::tabs_in_title(cx) {
                return None;
            }
            let view = self.active_view().clone();
            let title = self.title_layout.clone();
            let row = view.update(cx, |e, cx| e.render_title_row(&title, window, cx));
            // Without the sidebar's column (`theme::sidebar_gone`), the row starts with what its
            // top row had: the mark and Settings.
            if !theme::sidebar_gone() {
                return Some(row);
            }
            Some(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .child(Self::window_lead(cx))
                    .child(div().flex_1().min_w_0().child(row))
                    .into_any_element(),
            )
        });
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .children(title_row)
            .children(self.tab_strip_under_bar(window, cx))
            .child(self.render_pane_area(window, cx))
            .into_any_element()
    }

    fn render_pane_area(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let tab = &self.tabs[self.active];
        // While the layout editor is open a split tab shows both panes, the other one faded
        // (`edit_layout.rs`): one pane bar is arranged for both, and both draw it.
        if !tab.is_split() {
            return self.render_single(tab, cx);
        }
        if let Some(layout) = &tab.layout {
            return div()
                .relative()
                .flex()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(self.render_node(layout, &[], window, cx))
                .into_any_element();
        }
        if tab.stacked {
            return self.render_stacked_panes(tab, window, cx);
        }
        // Zero-width divider; the hit area extends left into the gap between the two papers,
        // centered on it.
        let gap = theme::paper_gap();
        let hit = div()
            .absolute()
            .top_0()
            .bottom(gap)
            .left(-gap / 2. - theme::s_6())
            .w(theme::s_12())
            .flex()
            .items_center()
            .justify_center();
        let pill = div()
            .w(crate::theme::scaled_px(3.))
            .h(theme::s_32() + theme::s_8())
            .rounded(theme::R_FULL)
            .bg(theme::line_strong());
        let handle = Splitter::new("pane-gutter", gpui::CursorStyle::ResizeColumn)
            .round(true)
            .dragging(self.dividers.panes)
            .on_start(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.dividers.panes = true;
                cx.notify();
            }))
            // Double click resets to 50/50.
            .on_double_click(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.tabs[this.active].ratio = 0.5;
                cx.notify();
            }))
            .on_drag(cx.listener(|this, e: &MouseMoveEvent, window, cx| {
                this.drag_pane_gutter(e.position.x, window, cx);
            }))
            .on_end(cx.listener(|this, _: &DragEnd, _, cx| {
                if std::mem::take(&mut this.dividers.panes) {
                    cx.notify();
                }
            }))
            .render(hit, pill);
        let gutter = div().relative().w(px(0.)).h_full().child(handle);
        // The divider's ratio applies to what the shared preview leaves. The right pane's box runs
        // on under the preview, and the preview sits on top of it.
        let reserve = self
            .shared_preview
            .map_or(px(0.), crate::explorer::SharedPreview::reserve);
        let shared = self.shared_preview.and_then(|shared| {
            let host = tab.view().clone();
            let preview = host.update(cx, |e, cx| e.render_shared_preview(window, cx))?;
            Some(
                div()
                    .absolute()
                    .top_0()
                    .bottom(gap)
                    .right(gap)
                    .w(shared.width)
                    .child(preview),
            )
        });
        // A side showing Home draws it in its place; the other side stays (#1031).
        let left = self
            .render_home_side(0, window, cx)
            .unwrap_or_else(|| tab.panes[0].view.clone().into_any_element());
        let left = self.with_pane_header(self.active, 0, left, cx);
        let left = self.with_dock(left, tab.panes[0].view.entity_id(), cx);
        let right = self
            .render_home_side(1, window, cx)
            .unwrap_or_else(|| tab.panes[1].view.clone().into_any_element());
        let right = self.with_pane_header(self.active, 1, right, cx);
        let right = self.with_dock(right, tab.panes[1].view.entity_id(), cx);
        div()
            .relative()
            .flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(
                div()
                    .h_full()
                    .w((self.panes_width_hint() - reserve) * tab.ratio)
                    .flex_none()
                    .child(left),
            )
            .child(gutter)
            .child(self.render_split_right(tab, right, window))
            .children(shared)
            .into_any_element()
    }

    /// A tab with one pane, with the drop targets over it while a tab is dragged.
    fn render_single(&self, tab: &Tab, cx: &mut Context<Self>) -> AnyElement {
        let content = tab.view().clone().into_any_element();
        let content = self.with_dock(content, tab.view().entity_id(), cx);
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(content)
            .into_any_element()
    }

    /// The panes of a tab split one above the other, with a divider between them.
    fn render_stacked_panes(
        &self,
        tab: &Tab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let gap = theme::paper_gap();
        let hit = div()
            .absolute()
            .left_0()
            .right_0()
            .top(-gap / 2. - theme::s_6())
            .h(theme::s_12())
            .flex()
            .items_center()
            .justify_center();
        let pill = div()
            .h(crate::theme::scaled_px(3.))
            .w(theme::s_32() + theme::s_8())
            .rounded(theme::R_FULL)
            .bg(theme::line_strong());
        let handle = Splitter::new("pane-gutter", gpui::CursorStyle::ResizeRow)
            .round(true)
            .dragging(self.dividers.panes)
            .on_start(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.dividers.panes = true;
                cx.notify();
            }))
            .on_double_click(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.tabs[this.active].ratio = 0.5;
                cx.notify();
            }))
            .on_drag(cx.listener(|this, e: &MouseMoveEvent, window, cx| {
                this.drag_pane_gutter_y(e.position.y, window, cx);
            }))
            .on_end(cx.listener(|this, _: &DragEnd, _, cx| {
                if std::mem::take(&mut this.dividers.panes) {
                    cx.notify();
                }
            }))
            .render(hit, pill);
        let gutter = div().relative().h(px(0.)).w_full().child(handle);
        let first = self
            .render_home_side(0, window, cx)
            .unwrap_or_else(|| tab.panes[0].view.clone().into_any_element());
        let first = self.with_pane_header(self.active, 0, first, cx);
        let first = self.with_dock(first, tab.panes[0].view.entity_id(), cx);
        let second = self
            .render_home_side(1, window, cx)
            .unwrap_or_else(|| tab.panes[1].view.clone().into_any_element());
        let second = self.with_pane_header(self.active, 1, second, cx);
        let second = self.with_dock(second, tab.panes[1].view.entity_id(), cx);
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(
                div()
                    .w_full()
                    .h(gpui::relative(tab.ratio))
                    .flex_none()
                    .child(first),
            )
            .child(gutter)
            .child(div().w_full().flex_1().min_h_0().child(second))
            .into_any_element()
    }

    /// A pane of a split tab under a bar of its own, as the sections of a terminal multiplexer
    /// have: the folder or page it shows and a cross that closes it (a split put together from two
    /// tabs comes apart into them again). Clicking the bar makes it the active pane.
    fn with_pane_header(
        &self,
        tab_ix: usize,
        side: usize,
        content: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tab = &self.tabs[tab_ix];
        let view = tab.panes[side].view.clone();
        let title = match self.page_title(view.entity_id()) {
            Some((title, _)) => title,
            None => view
                .read(cx)
                .display_path()
                .map_or_default(super::sidebar::display_name),
        };
        let active = tab.active_pane == side;
        let close = crate::components::IconButton::new(
            ("pane-close", side),
            crate::assets::Icon::Close,
            t!("palette.hint_close"),
        )
        .size(crate::components::IconButtonSize::Small)
        .quiet()
        .into_div()
        .on_click(cx.listener(move |this, _: &gpui::ClickEvent, window, cx| {
            // The pane goes and the others stay; the bar's own click must not follow it (its
            // pane is gone by then).
            cx.stop_propagation();
            this.close_pane(tab_ix, side, window, cx);
        }));
        let bar = div()
            .id(("pane-bar", side))
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(theme::s_8())
            .h(theme::h_row_side())
            .px(theme::s_8())
            .border_b_1()
            .border_color(if active {
                theme::signal()
            } else {
                theme::line_strong()
            })
            .text_color(if active {
                theme::text()
            } else {
                theme::text_muted()
            })
            .on_click(cx.listener(move |this, _: &gpui::ClickEvent, window, cx| {
                if let Some(tab) = this
                    .tabs
                    .get_mut(tab_ix)
                    .filter(|tab| side < tab.panes.len())
                {
                    tab.active_pane = side;
                }
                this.focus_active(window, cx);
                cx.notify();
            }))
            .child(div().min_w_0().truncate().child(title))
            .child(close);
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(bar)
            .child(div().flex_1().min_h_0().w_full().child(content))
            .into_any_element()
    }

    /// The right pane of a split tab, `right` drawn. Just split, it slides in from the right as
    /// it fades in, already laid out (the left pane has its new width at once) and taking clicks.
    fn render_split_right(&self, tab: &Tab, right: AnyElement, window: &Window) -> gpui::Div {
        let id = tab.panes[1].view.entity_id();
        let pane = div().h_full().flex_1().min_w_0().child(right);
        if self.split_cue.0 == Some(id) {
            let ease = crate::motion::ease_out;
            self.split_cue
                .1
                .slide(pane, window, ease, crate::motion::SLIDE_LG, 0.)
        } else {
            pane
        }
    }

    /// The tab a dragged tab is docked into: the one shown, or for the shown tab itself the one
    /// that was shown before it (else its neighbour), so any tab can be dragged, not only one
    /// that isn't in front.
    fn dock_into(&self, from: usize) -> Option<usize> {
        if self.tabs.get(from).is_none_or(Tab::is_split) {
            return None;
        }
        if from != self.active {
            return Some(self.active);
        }
        let before = self
            .tab_drag
            .previous
            .and_then(|id| self.tabs.iter().position(|t| t.id == id))
            .filter(|&ix| ix != from);
        before.or_else(|| {
            if from + 1 < self.tabs.len() {
                Some(from + 1)
            } else {
                from.checked_sub(1)
            }
        })
    }

    /// `content`, the pane `leaf`, with the drop targets over it while a tab is dragged.
    fn with_dock(&self, content: AnyElement, leaf: EntityId, cx: &mut Context<Self>) -> AnyElement {
        match self.dock_overlay(leaf, cx) {
            Some(overlay) => div()
                .relative()
                .size_full()
                .child(content)
                .child(overlay)
                .into_any_element(),
            None => content,
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "the five targets, each with its tooltip, and where they sit"
    )]
    /// While a tab is dragged, a small cross of drop targets in the middle of each pane: the four
    /// arrows put the tab above, below, left or right of that pane, and the middle puts it back
    /// in the tab bar.
    fn dock_overlay(&self, leaf: EntityId, cx: &mut Context<Self>) -> Option<AnyElement> {
        let from = self.tab_drag.tab?;
        let into = self.dock_into(from)?;
        let into_id = self.tabs[into].id;
        // The pane of the other tab the dragged one is docked next to, when it is the shown one
        // that is dragged.
        let target = if from == self.active {
            self.tabs[into].view().entity_id()
        } else {
            leaf
        };
        let size = zone_size();
        let seed = leaf.as_u64() as usize;
        let zone = |name: &'static str,
                    glyph: &'static str,
                    label: String,
                    dock: Option<Dock>,
                    cx: &mut Context<Self>| {
            div()
                .id((name, seed))
                .size(size)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(theme::r_8())
                .border_2()
                .border_color(theme::signal_line())
                .bg(theme::overlay())
                .text_color(theme::text())
                .font_weight(theme::FW_STRONG)
                .child(glyph)
                .tooltip(crate::workspace::tooltip(label))
                .drag_over::<DraggedTab>(|s, _, _, _| {
                    s.border_color(theme::signal()).bg(theme::signal_wash())
                })
                .on_drop(cx.listener(move |this, dragged: &DraggedTab, window, cx| {
                    // The tab may already have moved during the drag; use its current index.
                    let from = this.tab_drag.tab.take().unwrap_or(dragged.ix);
                    let Some(dock) = dock else {
                        // The middle: the tab stays in the tab bar, where the drag left it.
                        cx.notify();
                        return;
                    };
                    if let Some(into) = this.tabs.iter().position(|t| t.id == into_id) {
                        this.dock_tab(from, into, target, dock, window, cx);
                    }
                }))
        };
        let blank = || div().size(size).flex_none();
        let row = |cells: [AnyElement; 3]| div().flex().gap(theme::s_4()).children(cells);
        let up = zone(
            "dock-up",
            "↑",
            t!("split.zone_up").to_string(),
            Some(Dock::Up),
            cx,
        );
        let down = zone(
            "dock-down",
            "↓",
            t!("split.zone_down").to_string(),
            Some(Dock::Down),
            cx,
        );
        let left = zone(
            "dock-left",
            "←",
            t!("split.zone_left").to_string(),
            Some(Dock::Left),
            cx,
        );
        let right = zone(
            "dock-right",
            "→",
            t!("split.zone_right").to_string(),
            Some(Dock::Right),
            cx,
        );
        let middle = zone(
            "dock-middle",
            "•",
            t!("split.zone_center").to_string(),
            None,
            cx,
        );
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme::s_4())
                        .child(row([
                            blank().into_any_element(),
                            up.into_any_element(),
                            blank().into_any_element(),
                        ]))
                        .child(row([
                            left.into_any_element(),
                            middle.into_any_element(),
                            right.into_any_element(),
                        ]))
                        .child(row([
                            blank().into_any_element(),
                            down.into_any_element(),
                            blank().into_any_element(),
                        ])),
                )
                .into_any_element(),
        )
    }

    /// A node of the layout tree of three or more panes: a pane under its bar, or a row or column
    /// of nodes with a divider between each two. `path` leads to it from the root.
    fn render_node(
        &self,
        node: &Node,
        path: &[u8],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tab = &self.tabs[self.active];
        match node {
            Node::Leaf(id) => {
                let Some(side) = tab.panes.iter().position(|p| p.view.entity_id() == *id) else {
                    return div().into_any_element();
                };
                let content = self
                    .render_home_side(side, window, cx)
                    .unwrap_or_else(|| tab.panes[side].view.clone().into_any_element());
                let content = self.with_pane_header(self.active, side, content, cx);
                let content = self.with_dock(content, *id, cx);
                div()
                    .size_full()
                    .min_w_0()
                    .min_h_0()
                    .child(content)
                    .into_any_element()
            }
            Node::Split { stacked, kids } => {
                let stacked = *stacked;
                let here = path.to_vec();
                let record = canvas(
                    {
                        let here = here.clone();
                        move |bounds, _, _| {
                            SPLIT_BOUNDS.with(|m| m.borrow_mut().insert(here, bounds));
                        }
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full();
                let gap = theme::paper_gap();
                let mut split = div().relative().flex().size_full().min_w_0().min_h_0();
                if stacked {
                    split = split.flex_col();
                }
                split = split.child(record);
                for (ix, (kid, weight)) in kids.iter().enumerate() {
                    if ix > 0 {
                        split = split.child(self.tree_gutter(&here, ix - 1, stacked, gap, cx));
                    }
                    let mut child_path = here.clone();
                    child_path.push(u8::try_from(ix).unwrap_or(u8::MAX));
                    let mut cell = div()
                        .min_w_0()
                        .min_h_0()
                        .overflow_hidden()
                        .child(self.render_node(kid, &child_path, window, cx));
                    cell.style().flex_grow = Some(*weight);
                    cell.style().flex_shrink = Some(1.);
                    split = split.child(cell.flex_basis(px(0.)));
                }
                split.into_any_element()
            }
        }
    }

    /// The divider after child `at` of the split at `path`.
    fn tree_gutter(
        &self,
        path: &[u8],
        at: usize,
        stacked: bool,
        gap: Pixels,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (hit, pill, cursor) = if stacked {
            (
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(-gap / 2. - theme::s_6())
                    .h(theme::s_12())
                    .flex()
                    .items_center()
                    .justify_center(),
                div()
                    .h(theme::scaled_px(3.))
                    .w(theme::s_32() + theme::s_8())
                    .rounded(theme::R_FULL)
                    .bg(theme::line_strong()),
                gpui::CursorStyle::ResizeRow,
            )
        } else {
            (
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(-gap / 2. - theme::s_6())
                    .w(theme::s_12())
                    .flex()
                    .items_center()
                    .justify_center(),
                div()
                    .w(theme::scaled_px(3.))
                    .h(theme::s_32() + theme::s_8())
                    .rounded(theme::R_FULL)
                    .bg(theme::line_strong()),
                gpui::CursorStyle::ResizeColumn,
            )
        };
        let me = (path.to_vec(), at);
        let mine = move |me: &(Vec<u8>, usize)| GUTTER.with(|g| g.borrow().as_ref() == Some(me));
        let handle = Splitter::new(("tree-gutter", at + 1000 * path.len()), cursor)
            .round(true)
            .dragging(mine(&me))
            .on_start({
                let me = me.clone();
                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                    GUTTER.with(|g| *g.borrow_mut() = Some(me.clone()));
                    this.dividers.panes = true;
                    cx.notify();
                })
            })
            .on_drag({
                let me = me.clone();
                cx.listener(move |this, e: &MouseMoveEvent, _, cx| {
                    if mine(&me) {
                        this.drag_tree_gutter(&me.0, me.1, e.position, cx);
                    }
                })
            })
            .on_end(cx.listener(|this, _: &DragEnd, _, cx| {
                GUTTER.with(|g| g.borrow_mut().take());
                if std::mem::take(&mut this.dividers.panes) {
                    cx.notify();
                }
            }))
            .render(hit, pill);
        let (w, h) = if stacked {
            (None, Some(px(0.)))
        } else {
            (Some(px(0.)), None)
        };
        div()
            .relative()
            .flex_none()
            .when_some(w, |d, w| d.w(w).h_full())
            .when_some(h, |d, h| d.h(h).w_full())
            .child(handle)
            .into_any_element()
    }

    /// A divider of the layout tree moved: the children beside it take the shares the pointer is
    /// at.
    fn drag_tree_gutter(
        &mut self,
        path: &[u8],
        at: usize,
        pointer: gpui::Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let Some(bounds) = SPLIT_BOUNDS.with(|m| m.borrow().get(path).copied()) else {
            return;
        };
        let Some(Node::Split { stacked, kids }) = self
            .tabs
            .get_mut(self.active)
            .and_then(|tab| tab.layout.as_mut())
            .and_then(|root| root.at_mut(path))
        else {
            return;
        };
        let share = if *stacked {
            (pointer.y - bounds.top()) / bounds.size.height
        } else {
            (pointer.x - bounds.left()) / bounds.size.width
        };
        drag_divider(kids, at, share);
        cx.notify();
    }

    /// Content area width (right of the sidebar), from the last painted viewport width.
    fn panes_width_hint(&self) -> gpui::Pixels {
        self.last_viewport_width - theme::sidebar_width()
    }
}
