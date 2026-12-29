//! Every piece of `parts` and those of the kit that the pages use, side by side. Only in debug builds: to look at them, not for the
//! user, so its words aren't in `texts`.

use super::parts::{
    Output, ROUND_FLOATING, SMALL, Space, Tone, bar, card, choose_files, drop_zone, foot, heading, icon_button, mono, muted, note, page,
    page_head, rows, scrolled, segments, start_button,
};
use crate::texts::Language;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Hsla, ScrollHandle, Window, div};
use std::path::Path;

pub struct GalleryPage {
    scroll: ScrollHandle,
}

impl GalleryPage {
    pub fn new() -> Self {
        Self { scroll: ScrollHandle::new() }
    }

    fn colors(cx: &Context<Self>) -> Div {
        let t = cx.theme();
        let all: [(&str, Hsla); 14] = [
            ("page", t.background),
            ("frame", t.sidebar),
            ("card", t.group_box),
            ("popover", t.popover),
            ("muted", t.muted),
            ("line", t.border),
            ("edge", t.input),
            ("chosen", t.sidebar_accent),
            ("primary", t.primary),
            ("ring", t.ring),
            ("good", t.success),
            ("warning", t.warning),
            ("bad", t.danger),
            ("text", t.foreground),
        ];
        let swatch = |(name, color): (&'static str, Hsla)| {
            let field = div().h_10().w_full().rounded(t.radius).border_1().border_color(t.border).bg(color);
            v_flex().w_20().gap_1().child(field).child(muted(name, cx))
        };
        h_flex().flex_wrap().gap_3().children(all.map(swatch))
    }

    fn buttons() -> Div {
        h_flex()
            .flex_wrap()
            .gap_2()
            .child(Button::new("primary").primary().label("Primary"))
            .child(Button::new("outline").outline().label("Outline"))
            .child(Button::new("ghost").ghost().label("Ghost"))
            .child(Button::new("danger").danger().label("Stop for good"))
            .child(Button::new("disabled").primary().label("Disabled").disabled(true))
            .child(Button::new("busy").outline().label("Busy").loading(true))
            .child(icon_button("icon", IconName::FolderOpen, "Open folder"))
    }

    fn controls(cx: &Context<Self>) -> Div {
        h_flex()
            .flex_wrap()
            .gap_4()
            .child(segments("segments", "A choice", ["One", "Two", "Three"], 0, false, |_, _, _| {}, cx))
            .child(segments("locked", "A locked choice", ["One", "Two"], 0, true, |_, _, _| {}, cx))
            .child(Switch::new("switch").checked(true).accessibility_label("Switch"))
            .child(Checkbox::new("checkbox").checked(true).label("Checkbox"))
            .child(mono("mono", "C:\\Paths and names.nsp", cx))
    }

    fn states(cx: &Context<Self>) -> Div {
        let row = |tone: Tone| h_flex().child(note(tone, format!("{tone:?}: a sentence with its sign"), cx));
        rows([Tone::Good, Tone::Warning, Tone::Bad, Tone::Neutral].map(row), cx)
    }

    fn waiting(cx: &Context<Self>) -> Div {
        let skeleton = v_flex().gap_2().child(bar(280., 14.)).child(bar(180., 14.));
        let floating = div().px_4().py_3().rounded(ROUND_FLOATING).border_1().border_color(cx.theme().border).bg(cx.theme().popover);
        let floating = floating.shadow_lg().text_size(SMALL).child("What floats has a shadow");
        v_flex()
            .gap_4()
            .child(Progress::new("bar").value(64.).accessibility_label("Progress"))
            .child(h_flex().gap_6().child(skeleton).child(floating).child(card(cx).w_auto().p_4().child("A card")))
    }

    fn files(cx: &Context<Self>) -> Div {
        let texts = Language::English.texts();
        let output = Output {
            folder: Path::new("C:\\Users\\Me\\Documents\\Cartlift\\Extracted"),
            space: Space { needed: Some(5 << 30), free: Some(3 << 30) },
            obstacle: None,
            is_locked: false,
        };
        let zone = drop_zone(texts.drop_files, texts.drop_hint_extract, [choose_files(texts).outline()], cx);
        let start = start_button("Main button", false, Some("Why it can't be pressed"));
        v_flex().gap_4().child(zone).child(foot(None, output, start, |_, _, _| {}, texts, cx))
    }
}

impl Render for GalleryPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let part = |name: &'static str, body: Div| v_flex().gap_3().child(heading(name)).child(body);
        let content = v_flex()
            .gap_6()
            .child(part("Colors", Self::colors(cx)))
            .child(part("Buttons", Self::buttons()))
            .child(part("Controls", Self::controls(cx)))
            .child(part("States", Self::states(cx)))
            .child(part("Waiting and floating", Self::waiting(cx)))
            .child(part("Files", Self::files(cx)));
        page(page_head("Parts", "only in debug builds", div(), cx)).child(scrolled("gallery", &self.scroll, content))
    }
}
