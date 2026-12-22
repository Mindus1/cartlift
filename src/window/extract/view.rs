use super::super::parts::{Tone, card, drop_area, file_trouble, heading, missing_keys, mono, muted, note, output_row, remove_button};
use super::super::session::Origin;
use super::{ExtractPage, State};
use crate::cards::{Card, What};
use crate::engine::extract::Parts;
use crate::engine::scan::{Obstacle, Scan};
use crate::texts::Texts;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Icon, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, ExternalPaths, Image, SharedString, Window, div, img, px};
use std::sync::Arc;

impl Render for ExtractPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let texts = self.session.read(cx).texts();
        let accent = cx.theme().accent;
        let is_empty = self.files.is_empty() && !(self.is_adding && self.is_slow);
        let is_small = window.viewport_size().height < px(640.);
        let content = if is_empty { self.empty(texts, cx) } else { self.filled(is_small, texts, cx) };
        content
            .id("extract-page")
            .size_full()
            .drag_over::<ExternalPaths>(move |style, _, _, _| style.bg(accent))
            .on_drop(cx.listener(|this, dropped: &ExternalPaths, _, cx| this.add(dropped.paths().to_vec(), cx)))
    }
}

impl ExtractPage {
    fn keys_banner(&self, cx: &Context<Self>) -> Option<Div> {
        let open = cx.listener(|_, _, _, cx| cx.emit(super::super::OpenSettings));
        missing_keys(&self.session, open, cx)
    }

    fn empty(&self, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let choose = Button::new("choose-files")
            .primary()
            .label(texts.choose_files)
            .on_click(cx.listener(|this, _, window, cx| this.choose_files(window, cx)));
        v_flex().p_6().gap_4().children(self.keys_banner(cx)).child(drop_area(
            texts.drop_files,
            texts.drop_hint_extract,
            vec![choose.into_any_element()],
            cx,
        ))
    }

    fn filled(&self, is_small: bool, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let is_locked = self.is_locked(cx);
        let toolbar = h_flex()
            .flex_none()
            .px_6()
            .pt_6()
            .gap_2()
            .child(
                Button::new("choose-files")
                    .outline()
                    .small()
                    .label(texts.choose_files)
                    .disabled(is_locked)
                    .on_click(cx.listener(|this, _, window, cx| this.choose_files(window, cx))),
            )
            .child(
                Button::new("remove-all")
                    .ghost()
                    .small()
                    .label(texts.remove_all)
                    .disabled(is_locked)
                    .on_click(cx.listener(|this, _, _, cx| this.remove_all(cx))),
            );
        let list = v_flex()
            .id("files")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .px_6()
            .py_4()
            .gap_4()
            .children(self.keys_banner(cx))
            .children(self.cards.iter().map(|(card, image)| self.game_card(card, image.as_ref(), is_locked, texts, cx)))
            .children(self.other_files(is_locked, texts, cx));
        let parts = (!self.cards.is_empty()).then(|| self.parts(is_locked, texts, cx).flex_none());
        // In a small window both together leave no room for the files.
        let (inside, below) = if is_small { (parts, None) } else { (None, parts) };
        let bottom = v_flex().flex_none().px_6().py_4().gap_3().border_t_1().border_color(cx.theme().border);
        v_flex()
            .child(toolbar)
            .child(super::super::scrolled(list.children(inside), &self.scroll))
            .child(bottom.children(below).child(self.output(is_locked, texts, cx)))
    }

    fn game_card(&self, game: &Card, image: Option<&Arc<Image>>, is_locked: bool, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let id = format!("{:016X}", game.id);
        let icon = div().size(px(56.)).flex_none().rounded(cx.theme().radius).overflow_hidden().bg(cx.theme().muted);
        let icon = match image {
            Some(image) => icon.child(img(image.clone()).size_full()),
            None => icon
                .flex()
                .items_center()
                .justify_center()
                .child(Icon::new(IconName::Gamepad2).size(px(24.)).text_color(cx.theme().muted_foreground)),
        };
        let facts = h_flex()
            .gap_4()
            .child(mono(SharedString::from(format!("id-{id}")), id.clone(), cx).into_any_element())
            .children(game.version.as_deref().map(|version| muted((texts.version)(version), cx)));
        let title =
            v_flex().min_w_0().gap_1().children(game.name.clone().map(|name| div().truncate().font_semibold().child(name))).child(facts);
        let rows = game.rows.iter().enumerate().map(|(number, row)| {
            let label = match &row.what {
                What::Game => texts.game.to_owned(),
                What::Update(version) => (texts.update)(version),
                What::Dlc(count) => (texts.dlc)(*count),
            };
            let name = &self.files[row.file].name;
            let key = SharedString::from(format!("{id}-{number}"));
            let index = row.file;
            h_flex()
                .h(px(32.))
                .px_4()
                .gap_4()
                .border_t_1()
                .border_color(cx.theme().border)
                .child(div().w(px(160.)).flex_none().truncate().text_sm().child(label))
                .child(if row.is_same_file {
                    div().flex_1().min_w_0().child(muted(texts.same_file, cx))
                } else {
                    div().flex_1().min_w_0().child(mono(SharedString::from(format!("name-{key}")), name.clone(), cx))
                })
                .when(row.is_unused, |this| this.child(muted(texts.not_used, cx).flex_none()))
                .when(!row.is_same_file, |this| {
                    let remove = cx.listener(move |this, _, _, cx| this.remove(index, cx));
                    this.child(remove_button(SharedString::from(format!("remove-{key}")), (texts.remove_file)(name), is_locked, remove))
                })
        });
        let trouble = game.trouble.as_ref().map(|trouble| {
            let trouble = note(Tone::Warning, texts.obstacle(trouble), cx);
            trouble.px_4().py_2().border_t_1().border_color(cx.theme().border)
        });
        // What else is in the same file can't be read.
        let unreadable = game.rows.iter().filter(|row| !row.is_same_file).filter_map(|row| match &self.files[row.file].state {
            State::Read(Scan::Titles(_, Some(error))) => Some(texts.error(error)),
            _ => None,
        });
        let unreadable = unreadable
            .map(|text| note(Tone::Warning, text, cx).px_4().py_2().border_t_1().border_color(cx.theme().border))
            .collect::<Vec<_>>();
        card(cx).flex_none().child(h_flex().p_4().gap_4().child(icon).child(title)).children(rows).children(trouble).children(unreadable)
    }

    /// Files that aren't on a card: those that are being read, that failed, and NX files.
    fn other_files(&self, is_locked: bool, texts: &'static Texts, cx: &Context<Self>) -> Vec<AnyElement> {
        let mut out = Vec::new();
        for (index, file) in self.files.iter().enumerate() {
            let state = match &file.state {
                State::Read(Scan::Titles(..)) => continue,
                State::Reading if !self.is_slow => continue,
                State::Reading => {
                    out.push(skeleton(index, texts, cx));
                    continue;
                }
                State::Read(Scan::Nx { .. }) => muted(texts.nx_as_a_whole, cx),
                State::Failed(error) => file_trouble(error, texts, cx),
            };
            let remove = cx.listener(move |this, _, _, cx| this.remove(index, cx));
            let row = h_flex()
                .items_start()
                .p_4()
                .gap_4()
                .child(v_flex().flex_1().min_w_0().gap_1().child(mono(("other-name", index), file.name.clone(), cx)).child(state))
                .child(remove_button(("remove-other", index), (texts.remove_file)(&file.name), is_locked, remove));
            out.push(card(cx).flex_none().child(row).into_any_element());
        }
        if self.is_adding && self.is_slow {
            out.push(skeleton(self.files.len(), texts, cx));
        }
        out
    }

    fn parts(&self, is_locked: bool, texts: &'static Texts, cx: &Context<Self>) -> Div {
        type Set = fn(&mut Parts, bool);
        let set: [Set; 4] =
            [|parts, on| parts.exefs = on, |parts, on| parts.romfs = on, |parts, on| parts.control = on, |parts, on| parts.dlc = on];
        let part = |index: usize, label: &'static str, is_chosen: bool, offer: &Result<u64, Obstacle>| {
            let set = set[index];
            let hint = match offer {
                Ok(size) => texts.size(*size),
                Err(obstacle) => texts.obstacle(obstacle),
            };
            div().flex_1().min_w(px(170.)).child(
                Checkbox::new(("part", index))
                    .label(label)
                    .accessibility_label(format!("{label}. {hint}"))
                    .checked(is_chosen && offer.is_ok())
                    .disabled(is_locked || offer.is_err())
                    .on_click(cx.listener(move |this, on: &bool, _, cx| this.set_parts(|parts| set(parts, *on), cx)))
                    .child(muted(hint, cx).pb_1()),
            )
        };
        let chosen = self.parts;
        let parts = h_flex()
            .items_start()
            .flex_wrap()
            .gap_4()
            .child(part(0, texts.part_exefs, chosen.exefs, &self.offer.exefs))
            .child(part(1, texts.part_romfs, chosen.romfs, &self.offer.romfs))
            .child(part(2, texts.part_control, chosen.control, &self.offer.control))
            .child(part(3, texts.part_dlc, chosen.dlc, &self.offer.dlc));
        v_flex().gap_2().child(heading(texts.what_to_extract)).child(parts)
    }

    fn output(&self, is_locked: bool, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let is_busy = self.session.read(cx).is_working() && !self.session.read(cx).is_working_for(Origin::Extract);
        let start = Button::new("start")
            .primary()
            .label(texts.start_extract)
            .disabled(!self.can_start(cx))
            .when(is_busy, |this| this.tooltip(texts.busy))
            .on_click(cx.listener(|this, _, _, cx| this.start(cx)));
        let change = cx.listener(|this, _, window, cx| this.choose_folder(window, cx));
        let folder = &self.session.read(cx).settings.folders.extracted;
        output_row(folder, self.space, texts, is_locked, change, start, cx)
    }
}

/// The shape of a card that is still being read.
fn skeleton(index: usize, texts: &'static Texts, cx: &Context<ExtractPage>) -> AnyElement {
    let lines = v_flex().gap_2().flex_1().child(Skeleton::new().h_4().w(px(240.))).child(Skeleton::new().h_4().w(px(160.)));
    let shape = h_flex().p_4().gap_4().child(Skeleton::new().size(px(56.)).flex_none()).child(lines);
    card(cx).flex_none().id(("reading", index)).aria_label(texts.reading_files).child(shape).into_any_element()
}

impl gpui_kit::EventEmitter<super::super::OpenSettings> for ExtractPage {}
