//! Pieces that several pages have in common.

use super::session::Session;
use crate::engine::error::Error;
use crate::texts::Texts;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Icon, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ClickEvent, Div, ElementId, Entity, Hsla, SharedString, Window, div, px};
use std::path::Path;

pub fn heading(text: impl Into<SharedString>) -> Div {
    div().text_sm().font_semibold().child(text.into())
}

pub fn muted(text: impl Into<SharedString>, cx: &App) -> Div {
    div().text_sm().text_color(cx.theme().muted_foreground).child(text.into())
}

/// Paths, IDs and names of files, in one line that ends in dots if it has to.
pub fn mono(id: impl Into<ElementId>, text: impl Into<SharedString>, cx: &App) -> impl IntoElement {
    let text = text.into();
    let tooltip = text.clone();
    div()
        .id(id.into())
        .min_w_0()
        .truncate()
        .font_family(cx.theme().mono_font_family.clone())
        .text_size(px(13.))
        .tooltip(move |window, cx| gpui_kit::component::tooltip::Tooltip::new(tooltip.clone()).build(window, cx))
        .child(text)
}

/// A state with its color and its sign, so that the color isn't all there is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Good,
    Warning,
    Bad,
    Neutral,
}

impl Tone {
    pub fn color(self, cx: &App) -> Hsla {
        match self {
            Tone::Good => cx.theme().success,
            Tone::Warning => cx.theme().warning,
            Tone::Bad => cx.theme().danger,
            Tone::Neutral => cx.theme().muted_foreground,
        }
    }

    fn icon(self) -> Option<IconName> {
        match self {
            Tone::Good => Some(IconName::CircleCheck),
            Tone::Warning => Some(IconName::TriangleAlert),
            Tone::Bad => Some(IconName::CircleX),
            Tone::Neutral => None,
        }
    }
}

/// A sentence with the sign of its tone in front.
pub fn note(tone: Tone, text: impl IntoElement, cx: &App) -> Div {
    h_flex()
        .items_start()
        .gap_2()
        .text_sm()
        .text_color(tone.color(cx))
        .when_some(tone.icon(), |this, icon| {
            // As high as a line, so that the sign stands beside the first one.
            this.child(h_flex().h(px(20.)).flex_none().child(Icon::new(icon).small()))
        })
        .child(div().min_w_0().child(text))
}

/// Why a file can't be used. Missing keys are already explained above the files.
pub fn file_trouble(error: &Error, texts: &Texts, cx: &App) -> Div {
    match error {
        Error::NoKeys => muted(texts.no_keys, cx),
        error => note(Tone::Bad, texts.error(error), cx),
    }
}

pub fn card(cx: &App) -> Div {
    v_flex().w_full().border_1().border_color(cx.theme().border).rounded(cx.theme().radius).bg(cx.theme().popover)
}

/// The large area of an empty page.
pub fn drop_area(title: &'static str, hint: &'static str, buttons: Vec<AnyElement>, cx: &App) -> Div {
    v_flex()
        .flex_1()
        .min_h(px(200.))
        .items_center()
        .justify_center()
        .gap_4()
        .p_6()
        .border_1()
        .border_dashed()
        .border_color(cx.theme().input)
        .rounded(cx.theme().radius)
        .child(Icon::new(IconName::FolderInput).size(px(24.)).text_color(cx.theme().muted_foreground))
        .child(
            v_flex().items_center().gap_1().text_center().child(div().font_semibold().child(title)).child(muted(hint, cx).max_w(px(440.))),
        )
        .child(h_flex().gap_2().children(buttons))
}

/// A button that only shows a cross.
pub fn remove_button(
    id: impl Into<ElementId>,
    label: String,
    disabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    use gpui_kit::component::button::ButtonVariants as _;
    Button::new(id)
        .ghost()
        .xsmall()
        .icon(IconName::X)
        .accessibility_label(label.clone())
        .tooltip(label)
        .disabled(disabled)
        .on_click(on_click)
}

/// Free space, or how much of it is needed and whether that is too much.
#[derive(Clone, Copy, Default)]
pub struct Space {
    pub needed: Option<u64>,
    pub free: Option<u64>,
}

impl Space {
    pub fn is_too_small(&self) -> bool {
        matches!((self.needed, self.free), (Some(needed), Some(free)) if needed > free)
    }

    fn text(&self, texts: &Texts) -> Option<String> {
        let free = texts.size(self.free?);
        Some(match self.needed {
            Some(needed) if self.is_too_small() => (texts.too_little_space)(&texts.size(needed), &free),
            Some(needed) => (texts.space)(&texts.size(needed), &free),
            None => (texts.free)(&free),
        })
    }
}

/// The folder for results with a button to change it, and the button that starts the job.
pub fn output_row(
    folder: &Path,
    space: Space,
    texts: &'static Texts,
    disabled: bool,
    on_change: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    start: Button,
    cx: &App,
) -> Div {
    let tone = if space.is_too_small() { Tone::Warning } else { Tone::Neutral };
    h_flex()
        .w_full()
        .gap_4()
        .items_end()
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(heading(texts.save_to))
                .child(
                    h_flex().gap_2().min_w_0().child(mono("output-folder", folder.display().to_string(), cx)).child(
                        Button::new("change-folder")
                            .outline()
                            .xsmall()
                            .flex_none()
                            .label(texts.change)
                            .accessibility_label(format!("{}: {}", texts.save_to, texts.change))
                            .disabled(disabled)
                            .on_click(on_change),
                    ),
                )
                .child(note(tone, space.text(texts).unwrap_or_else(|| "\u{A0}".into()), cx)),
        )
        .child(start.flex_none())
}

/// Shown where packages are needed and no keys are there.
pub fn missing_keys(session: &Entity<Session>, on_open: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, cx: &App) -> Option<Div> {
    let session = session.read(cx);
    if session.key_set().is_some() || session.are_keys_being_read() {
        return None;
    }
    let texts = session.texts();
    let trouble = match &session.keys {
        super::session::Keys::Failed(error) => key_trouble(error, texts),
        _ => texts.no_keys_text.into(),
    };
    Some(
        card(cx)
            .p_4()
            .gap_3()
            .child(v_flex().gap_1().child(note(Tone::Warning, texts.no_keys_title, cx).font_semibold()).child(muted(trouble, cx)))
            .child(h_flex().child(Button::new("open-settings").outline().small().label(texts.open_settings).on_click(on_open))),
    )
}

/// About a key file, so it doesn't have to be named.
pub fn key_trouble(error: &Error, texts: &Texts) -> String {
    match error {
        Error::Io(error) if error.kind() == std::io::ErrorKind::NotFound => texts.file_gone.into(),
        error => texts.error(error),
    }
}
