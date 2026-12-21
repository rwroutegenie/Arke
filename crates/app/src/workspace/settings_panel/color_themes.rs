//! Settings › Appearance: colour themes. A dropdown with every theme (the 84 built-in ones, then
//! the user's own), a gallery of tiles of them, and an editor for the user's own themes: make one
//! from the colours showing, rename it, change its colours, delete it.

use std::borrow::Cow;

use gpui::{AnyElement, ClickEvent, Context, Entity, Focusable as _, Window, div, prelude::*, px};
use routgenie_ui::themes::{self, PRESETS};
use rust_i18n::t;

use super::rows::{card, choice_with, expander, set, text_button};
use super::tiles::color_theme_tiles;
use super::{Page, SettingsPanel};
use crate::assets::Icon;
use crate::settings::{Accent, CUSTOM_PREFIX, CustomTheme, Settings, SettingsStore};
use crate::text_input::{InputEvent, TextInput};
use crate::theme;

/// The colours the editor offers, as an index into the theme's colours and the name shown: the
/// ones the window's palette is made of.
pub(super) const EDITABLE: [(usize, &str); 7] = [
    (themes::WINDOW, "settings.ct_window"),
    (themes::BASE, "settings.ct_paper"),
    (themes::TOOLTIP_BASE, "settings.ct_menus"),
    (themes::TEXT, "settings.ct_text"),
    (themes::HIGHLIGHT, "settings.ct_accent"),
    (themes::HIGHLIGHT_TEXT, "settings.ct_accent_text"),
    (themes::BRIGHT_TEXT, "settings.ct_alert"),
];

const GALLERY: &str = "color-gallery";
const EDITOR: &str = "custom-themes";

/// The dropdown's options: 0 is no colour theme, then the built-in ones, then the user's own.
fn options(s: &Settings) -> Vec<(usize, Cow<'static, str>)> {
    let mut options = vec![(0, t!("settings.color_theme_none"))];
    options.extend(
        PRESETS
            .iter()
            .enumerate()
            .map(|(ix, preset)| (ix + 1, Cow::Borrowed(preset.name))),
    );
    options.extend(s.custom_themes.iter().enumerate().map(|(ix, custom)| {
        (
            PRESETS.len() + 1 + ix,
            Cow::Owned(format!(
                "{} ({})",
                custom.name,
                t!("settings.color_theme_custom_tag")
            )),
        )
    }));
    options
}

/// The option the settings stand for.
fn current(s: &Settings) -> usize {
    if let Some(ix) = s.picked_custom_theme() {
        return PRESETS.len() + 1 + ix;
    }
    PRESETS
        .iter()
        .position(|preset| preset.id == s.color_theme)
        .map_or(0, |ix| ix + 1)
}

/// What `color_theme` holds for option `ix`.
fn value_of(s: &Settings, ix: usize) -> String {
    if ix == 0 {
        return String::new();
    }
    if let Some(preset) = PRESETS.get(ix - 1) {
        return preset.id.to_owned();
    }
    s.custom_themes
        .get(ix - 1 - PRESETS.len())
        .map_or_default(|custom| format!("{CUSTOM_PREFIX}{}", custom.name))
}

/// The label of the setting, for "Reset to default".
pub(super) fn label(s: &Settings) -> Cow<'static, str> {
    options(s)
        .into_iter()
        .find(|(ix, _)| *ix == current(s))
        .map_or_else(|| t!("settings.color_theme_none"), |(_, label)| label)
}

/// The dropdown of every colour theme.
pub(super) fn dropdown(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let options = options(p.s);
    card(
        Icon::Theme,
        t!("settings.color_theme"),
        Some(Cow::Owned(
            t!("settings.color_theme_desc", count = PRESETS.len()).into_owned(),
        )),
        choice_with(
            "color-theme",
            &options,
            current(p.s),
            move |ix: usize, cx| {
                set(cx, move |st| {
                    let value = value_of(st, ix);
                    st.color_theme = value;
                });
            },
            None,
            p.ui,
        ),
    )
}

/// The gallery: every theme as a tile, in a card that opens and closes.
pub(super) fn gallery(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let focus = &p.panel.radios[2];
    let focused = focus.is_focused(p.window);
    let held = (focused, focused && p.window.last_input_was_keyboard());
    let count = PRESETS.len() + p.s.custom_themes.len();
    let summary = div()
        .text_size(theme::fs_13())
        .text_color(theme::text_muted())
        .child(label(p.s).into_owned())
        .into_any_element();
    expander(
        GALLERY,
        Icon::Theme,
        t!("settings.color_gallery"),
        Cow::Owned(t!("settings.color_gallery_desc", count = count).into_owned()),
        summary,
        p.panel.expanded.contains(GALLERY),
        color_theme_tiles(p.s, focus, held),
        cx,
    )
}

/// The editor of the user's own themes.
pub(super) fn editor(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let s = p.s;
    let picked = s.picked_custom_theme();
    let summary = div()
        .text_size(theme::fs_13())
        .text_color(theme::text_muted())
        .child(match picked {
            Some(ix) => s.custom_themes[ix].name.clone(),
            None => s.custom_themes.len().to_string(),
        })
        .into_any_element();
    expander(
        EDITOR,
        Icon::Theme,
        t!("settings.custom_themes"),
        t!("settings.custom_themes_desc"),
        summary,
        p.panel.expanded.contains(EDITOR),
        editor_body(p, picked, cx),
        cx,
    )
}

fn editor_body(
    p: &Page<'_>,
    picked: Option<usize>,
    cx: &mut Context<SettingsPanel>,
) -> AnyElement {
    let panel = p.panel;
    let buttons = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(theme::s_8())
        .child(text_button(
            "custom-theme-new",
            t!("settings.custom_theme_new"),
            cx.listener(|_, _: &ClickEvent, _, cx| new_theme(cx)),
        ))
        .when(picked.is_some(), |d| {
            d.child(text_button(
                "custom-theme-delete",
                t!("settings.custom_theme_delete"),
                cx.listener(|_, _: &ClickEvent, _, cx| delete_theme(cx)),
            ))
        });
    let mut body = div().flex().flex_col().gap(theme::s_12()).child(buttons);
    let Some(ix) = picked else {
        return body
            .child(
                div()
                    .text_size(theme::fs_13())
                    .text_color(theme::text_muted())
                    .child(t!("settings.custom_theme_hint").into_owned()),
            )
            .into_any_element();
    };
    let colors = p.s.custom_themes[ix].resolve();
    body = body.child(input_row(
        t!("settings.custom_theme_name").into_owned(),
        None,
        &panel.theme_name_input,
        p.window,
        cx,
    ));
    for (slot, (index, key)) in EDITABLE.iter().enumerate() {
        body = body.child(input_row(
            t!(*key).into_owned(),
            Some(colors[*index]),
            &panel.theme_inputs[slot],
            p.window,
            cx,
        ));
    }
    body.into_any_element()
}

/// A label, a swatch of the colour and the field to type it in.
fn input_row(
    label: String,
    swatch: Option<u32>,
    input: &Entity<TextInput>,
    window: &Window,
    cx: &Context<SettingsPanel>,
) -> AnyElement {
    let field = crate::components::field(input, window, cx)
        .w(theme::scaled_px(if swatch.is_some() { 110. } else { 220. }))
        .h(theme::h_ctl_sm())
        .text_size(theme::fs_12());
    div()
        .flex()
        .items_center()
        .gap(theme::s_12())
        .child(
            div()
                .w(theme::scaled_px(180.))
                .flex_none()
                .text_size(theme::fs_13())
                .child(label),
        )
        .child(match swatch {
            Some(color) => div()
                .size(theme::scaled_px(20.))
                .flex_none()
                .rounded(theme::r_4())
                .border_1()
                .border_color(theme::line_strong())
                .bg(gpui::rgb(color))
                .into_any_element(),
            None => div().w(px(0.)).into_any_element(),
        })
        .child(field)
        .into_any_element()
}

/// A new theme of the user's, from the colours showing, and picks it.
fn new_theme(cx: &mut gpui::App) {
    set(cx, |st| {
        let colors = st.color_theme_colors().unwrap_or_else(|| {
            themes::preset(if theme::is_dark() { "dark" } else { "light" })
                .map_or([0; 17], |preset| preset.colors)
        });
        let mut number = st.custom_themes.len() + 1;
        let name = loop {
            let name = format!("My theme {number}");
            if st.custom_themes.iter().all(|t| t.name != name) {
                break name;
            }
            number += 1;
        };
        st.color_theme = format!("{CUSTOM_PREFIX}{name}");
        st.custom_themes.push(CustomTheme::new(name, &colors));
    });
}

/// Deletes the theme picked; the plain Light or Dark are used again.
fn delete_theme(cx: &mut gpui::App) {
    set(cx, |st| {
        if let Some(ix) = st.picked_custom_theme() {
            st.custom_themes.remove(ix);
            st.color_theme.clear();
        }
    });
}

impl SettingsPanel {
    /// The editor's boxes: slot 0 of `index` is the name, then the colours of [`EDITABLE`].
    pub(super) fn on_theme_input(
        &mut self,
        index: usize,
        input: &Entity<TextInput>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = input.read(cx).committed_text();
        if index == 0 {
            let name = text.trim().to_owned();
            if *event == InputEvent::Confirm && !name.is_empty() {
                set(cx, move |st| {
                    let Some(ix) = st.picked_custom_theme() else {
                        return;
                    };
                    let taken = st
                        .custom_themes
                        .iter()
                        .enumerate()
                        .any(|(other, t)| other != ix && t.name == name);
                    if !taken {
                        st.custom_themes[ix].name.clone_from(&name);
                        st.color_theme = format!("{CUSTOM_PREFIX}{name}");
                    }
                });
            }
        } else if let Some(&(color_ix, _)) = EDITABLE.get(index - 1) {
            // Six digits apply as they are typed; shorthand like #abc needs Enter.
            let complete = text.trim().trim_start_matches('#').len() == 6;
            if (complete || *event == InputEvent::Confirm)
                && let Some(color) = Accent::parse_hex(&text)
            {
                set(cx, move |st| {
                    if let Some(ix) = st.picked_custom_theme() {
                        st.custom_themes[ix].set(color_ix, color);
                    }
                });
            }
        }
        if matches!(event, InputEvent::Confirm | InputEvent::Cancel) {
            window.focus(&self.focus, cx);
            self.sync_theme_inputs(window, cx);
        }
    }

    /// Keeps the editor's boxes showing the theme picked (the ones being typed in are left alone).
    pub(super) fn sync_theme_inputs(&mut self, window: &Window, cx: &mut Context<Self>) {
        let shown = {
            let store = SettingsStore::global(cx).read(cx);
            store
                .settings
                .picked_custom_theme()
                .map(|ix| &store.settings.custom_themes[ix])
                .map(|custom| (custom.name.clone(), custom.resolve()))
        };
        let (name, colors) = shown.unwrap_or_default();
        let mut sync = |input: &Entity<TextInput>, text: String, cx: &mut Context<Self>| {
            if input.focus_handle(cx).is_focused(window) {
                return;
            }
            input.update(cx, |input, cx| {
                if input.text() != text {
                    input.set_text(text, cx);
                }
            });
        };
        sync(&self.theme_name_input.clone(), name, cx);
        for (slot, (index, _)) in EDITABLE.iter().enumerate() {
            let text = if colors == [0; 17] {
                String::new()
            } else {
                Accent::hex(colors[*index])
            };
            sync(&self.theme_inputs[slot].clone(), text, cx);
        }
    }
}
