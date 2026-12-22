//! The tree size window: scanning, the rows and the buttons.

use std::collections::HashSet;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, FocusHandle, Focusable, IntoElement, KeyBinding,
    Render, ScrollStrategy, UniformListScrollHandle, Window, WindowControlArea, WindowOptions,
    actions, div, prelude::*, px, relative, size, uniform_list,
};
use routgenie_core::filetype::FileKind;
use routgenie_core::format::format_size;
use routgenie_core::takeover::Target;
use rust_i18n::t;

use super::{Tree, scan};
use crate::chrome::ChromeExt as _;
use crate::explorer::{Services, caption_buttons, kind_icon, spawn_thread};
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

enum Msg {
    Progress(u64, u64),
    Done(Option<Tree>),
}

struct SizeTree {
    services: Services,
    folder: PathBuf,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    tree: Option<Arc<Tree>>,
    scanning: bool,
    cancel: Arc<AtomicBool>,
    seen: (u64, u64),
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
            tree: None,
            scanning: false,
            cancel: Arc::new(AtomicBool::new(false)),
            seen: (0, 0),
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
        self.scanning = true;
        self.seen = (0, 0);
        self.error = None;
        let (tx, rx) = flume::unbounded::<Msg>();
        let fs = Arc::clone(&self.services.fs);
        let folder = self.folder.clone();
        spawn_thread("tree-size-scan", move || {
            let progress = tx.clone();
            let tree = scan(&*fs, &folder, &cancel, &|files, bytes| {
                let _ = progress.send(Msg::Progress(files, bytes));
            });
            let _ = tx.send(Msg::Done(tree));
        });
        cx.spawn(async move |this, cx| {
            while let Ok(msg) = rx.recv_async().await {
                let finished = matches!(msg, Msg::Done(_));
                let alive = this
                    .update(cx, |this, cx| {
                        if this.generation == generation {
                            this.handle(msg, cx);
                        }
                    })
                    .is_ok();
                if !alive || finished {
                    return;
                }
            }
        })
        .detach();
        cx.notify();
    }

    fn handle(&mut self, msg: Msg, cx: &mut Context<Self>) {
        match msg {
            Msg::Progress(files, bytes) => self.seen = (files, bytes),
            Msg::Done(tree) => {
                self.scanning = false;
                if let Some(tree) = tree {
                    self.seen = (tree.nodes[0].files, tree.nodes[0].size);
                    self.expanded = HashSet::from([0]);
                    self.selected = Some(0);
                    self.tree = Some(Arc::new(tree));
                    self.rebuild();
                }
            }
        }
        cx.notify();
    }

    /// Lists the rows of the folders that are open.
    fn rebuild(&mut self) {
        self.rows.clear();
        let Some(tree) = &self.tree else { return };
        let mut stack = vec![(0_u32, 0_u16)];
        while let Some((id, depth)) = stack.pop() {
            self.rows.push((id, depth));
            if self.expanded.contains(&id) {
                for child in tree.nodes[id as usize].children.iter().rev() {
                    stack.push((*child, depth + 1));
                }
            }
        }
    }

    fn row_of(&self, id: u32) -> Option<usize> {
        self.rows.iter().position(|(n, _)| *n == id)
    }

    fn toggle(&mut self, id: u32) {
        let folder = self
            .tree
            .as_ref()
            .is_some_and(|t| t.nodes[id as usize].dir && !t.nodes[id as usize].children.is_empty());
        if folder && !self.expanded.remove(&id) {
            self.expanded.insert(id);
        }
        self.rebuild();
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
            .tree
            .as_ref()
            .and_then(|t| t.nodes[id as usize].children.first().copied())
        {
            self.selected = Some(first);
        }
        if let Some(ix) = self.selected.and_then(|id| self.row_of(id)) {
            self.scroll.scroll_to_item(ix, ScrollStrategy::Nearest);
        }
        cx.notify();
    }

    fn close_selected(&mut self, cx: &mut Context<Self>) {
        let (Some(id), Some(tree)) = (self.selected, self.tree.clone()) else {
            return;
        };
        if self.expanded.contains(&id) {
            self.toggle(id);
        } else if id != 0 {
            self.selected = Some(tree.nodes[id as usize].parent);
        }
        if let Some(ix) = self.selected.and_then(|id| self.row_of(id)) {
            self.scroll.scroll_to_item(ix, ScrollStrategy::Nearest);
        }
        cx.notify();
    }

    fn selected_path(&self) -> Option<PathBuf> {
        Some(self.tree.as_ref()?.path_of(self.selected?))
    }

    /// Shows the selected item in the folder it is in, in the explorer's window used last.
    fn show_in_explorer(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.selected_path() else {
            return;
        };
        let (folder, select) = match (path.parent(), path.file_name()) {
            (Some(parent), Some(name)) => (
                parent.to_path_buf(),
                vec![Arc::<str>::from(name.to_string_lossy().as_ref())],
            ),
            _ => (path, Vec::new()),
        };
        let last = cx
            .try_global::<crate::workspace::LastActiveWindow>()
            .and_then(|l| l.0)
            .and_then(|w| w.downcast::<crate::workspace::Workspace>());
        let window = last.or_else(|| {
            cx.windows()
                .into_iter()
                .rev()
                .find_map(|w| w.downcast::<crate::workspace::Workspace>())
        });
        if let Some(window) = window {
            let _ = window.update(cx, |workspace, window, cx| {
                workspace.open_external(Target::Folder(folder), select, window, cx);
                window.activate_window();
            });
        }
    }

    fn reveal(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.selected_path() else {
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

    #[expect(
        clippy::too_many_lines,
        reason = "one row: bar, name and three columns"
    )]
    fn render_rows(&mut self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(tree) = self.tree.clone() else {
            return Vec::new();
        };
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
                let open = self.expanded.contains(&id);
                let has_kids = !node.children.is_empty();
                let selected = self.selected == Some(id);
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
                    .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
                        this.selected = Some(id);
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

    fn footer(&self, cx: &mut Context<Self>) -> AnyElement {
        let status = if self.scanning {
            t!(
                "tree.scanning",
                files = self.seen.0,
                size = format_size(self.seen.1)
            )
            .into_owned()
        } else if let Some(tree) = &self.tree {
            let mut text = t!(
                "tree.done",
                files = tree.nodes[0].files,
                size = format_size(tree.nodes[0].size)
            )
            .into_owned();
            if tree.unreadable > 0 {
                text.push_str(" · ");
                text.push_str(&t!("tree.skipped", count = tree.unreadable));
            }
            text
        } else {
            String::new()
        };
        let have = self.selected.is_some() && self.tree.is_some();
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
                    Self::show_in_explorer,
                ))
                .child(button(
                    "tree-reveal",
                    t!("tree.reveal").to_string(),
                    Self::reveal,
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
                        files = self.seen.0,
                        size = format_size(self.seen.1)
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
            .child(self.footer(cx))
            .children(crate::chrome::resize_frame(window))
    }
}
