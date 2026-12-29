use super::super::parts::{
    BODY, Output, SMALL, Tone, bar, card, choose_files, drop_zone, file_tools, file_trouble, foot, heading, hint, icon_button, is_low,
    missing_keys, mono, muted, note, page, page_head, scrolled, size, start_button, whole_on_hover,
};
use super::{ExtractPage, State};
use crate::cards::{Card, Row, What};
use crate::engine::extract::Parts;
use crate::engine::scan::{Obstacle, Scan};
use crate::texts::Texts;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Image, Role, SharedString, Window, div, img};
use std::sync::Arc;

impl Render for ExtractPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = self.session.read(cx);
        let (texts, keys) = (session.texts(), missing_keys(session, cx));
        if self.is_empty() {
            let zone = drop_zone(texts.drop_files, texts.drop_hint_extract, [choose_files(texts).primary()], cx);
            let content = v_flex().flex_1().min_h_0().px_6().pb_6().gap_4().children(keys).child(zone);
            return page(page_head(texts.extract, "", div(), cx)).child(content);
        }
        let is_locked = self.is_locked(cx);
        let clear = cx.listener(|this, _, _, cx| this.take_off(|_| true, cx));
        let tools = file_tools(texts, is_locked, clear, [choose_files(texts)], window);
        let list = v_flex()
            .gap_4()
            .children(keys)
            .children(self.cards.iter().map(|(card, image)| self.game_card(card, image.as_ref(), is_locked, texts, cx)))
            .children(self.other_files(is_locked, texts, cx))
            .children(self.parts(texts, cx).filter(|_| self.is_tight(window, cx)));
        page(page_head(texts.extract, (texts.file_count)(self.files.len()), tools, cx)).child(scrolled("files", &self.scroll, list))
    }
}

impl ExtractPage {
    fn is_empty(&self) -> bool {
        self.files.is_empty() && !(self.is_adding && self.is_slow)
    }

    /// Then the choices would leave no room for the files if they stood below them, so they scroll along.
    fn is_tight(&self, window: &Window, cx: &Context<Self>) -> bool {
        is_low(window) || self.session.read(cx).shows_log()
    }

    /// What stands below the page and doesn't scroll. An empty page needs nothing.
    pub fn foot(&self, window: &Window, cx: &Context<Self>) -> Option<Div> {
        if self.is_empty() {
            return None;
        }
        let session = self.session.read(cx);
        let (texts, obstacle) = (session.texts(), self.obstacle(cx));
        let start = start_button(texts.start_extract, self.can_start(cx), obstacle);
        let start = start.on_click(cx.listener(|this, _, _, cx| this.start(cx)));
        let change = cx.listener(|this, _, window, cx| this.choose_folder(window, cx));
        let output = Output { folder: &session.settings.folders.extracted, space: self.space, obstacle, is_locked: self.is_locked(cx) };
        let parts = self.parts(texts, cx).filter(|_| !self.is_tight(window, cx));
        Some(foot(parts, output, start, change, texts, cx))
    }

    fn game_card(&self, game: &Card, image: Option<&Arc<Image>>, is_locked: bool, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let id = format!("{:016X}", game.id);
        let round = cx.theme().radius_lg;
        let icon = match image {
            Some(image) => img(image.clone()).size(size(56.)).flex_none().rounded(round).into_any_element(),
            None => h_flex()
                .size(size(56.))
                .flex_none()
                .justify_center()
                .rounded(round)
                .bg(cx.theme().muted)
                .child(Icon::new(IconName::Gamepad2).size(size(24.)).text_color(cx.theme().muted_foreground))
                .into_any_element(),
        };
        let name = game.name.clone().map(|name| {
            let line = div().id(SharedString::from(format!("game-{id}"))).role(Role::Heading).aria_level(2).aria_label(name.clone());
            whole_on_hover(line.text_size(BODY).font_semibold(), name)
        });
        let facts = h_flex()
            .gap_4()
            .child(mono(SharedString::from(format!("id-{id}")), id.clone(), cx))
            .children(game.version.as_deref().map(|version| muted((texts.version)(version), cx)));
        let title = v_flex().flex_1().min_w_0().gap_1().children(name).child(facts);
        let line = cx.theme().border;
        let below = |row: Div| row.px_4().border_t_1().border_color(line);
        let rows = game.rows.iter().enumerate().map(|(number, row)| below(self.row(&format!("{id}-{number}"), row, is_locked, texts, cx)));
        let trouble = game.trouble.as_ref().map(|trouble| texts.obstacle(trouble));
        // What else is in the same file can't be read.
        let unreadable = game.rows.iter().filter(|row| !row.is_same_file).filter_map(|row| match &self.files[row.file].state {
            State::Read(Scan::Titles(_, Some(error))) => Some(texts.error(error)),
            _ => None,
        });
        let notes = trouble.into_iter().chain(unreadable).map(|text| below(note(Tone::Warning, text, cx)).py_3());
        card(cx).child(h_flex().p_4().gap_4().child(icon).child(title)).children(rows).children(notes)
    }

    /// What of a game is in which file.
    fn row(&self, key: &str, row: &Row, is_locked: bool, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let label = match &row.what {
            What::Game => texts.game.to_owned(),
            What::Update(version) => (texts.update)(version),
            What::Dlc(count) => (texts.dlc)(*count),
        };
        let name = &self.files[row.file].name;
        let place = if row.is_same_file {
            muted(texts.same_file, cx).into_any_element()
        } else {
            mono(SharedString::from(format!("name-{key}")), name.clone(), cx).into_any_element()
        };
        h_flex()
            // All of them, whether they have a button or not.
            .h(size(44.))
            .gap_4()
            .child(div().w(size(160.)).flex_none().truncate().text_size(SMALL).child(label))
            .child(div().flex_1().min_w_0().child(place))
            .when(row.is_unused, |this| this.child(muted(texts.not_used, cx).flex_none()))
            .when(!row.is_same_file, |this| this.child(self.remove(format!("remove-{key}"), row.file, is_locked, texts, cx)))
    }

    fn remove(&self, id: String, index: usize, is_locked: bool, texts: &'static Texts, cx: &Context<Self>) -> Button {
        icon_button(SharedString::from(id), IconName::X, (texts.remove_file)(&self.files[index].name))
            .disabled(is_locked)
            .on_click(cx.listener(move |this, _, _, cx| this.take_off(|other| other == index, cx)))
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
            let about = v_flex().flex_1().min_w_0().gap_1().child(mono(("other-name", index), file.name.clone(), cx)).child(state);
            let remove = self.remove(format!("remove-other-{index}"), index, is_locked, texts, cx);
            out.push(card(cx).child(h_flex().items_start().px_4().py_3().gap_4().child(about).child(remove)).into_any_element());
        }
        if self.is_adding && self.is_slow {
            out.push(skeleton(self.files.len(), texts, cx));
        }
        out
    }

    /// What can be extracted. Without a game there is nothing to choose from.
    fn parts(&self, texts: &'static Texts, cx: &Context<Self>) -> Option<Div> {
        if self.cards.is_empty() {
            return None;
        }
        type Set = fn(&mut Parts, bool);
        let is_locked = self.is_locked(cx);
        let part = |id: usize, label: &'static str, is_chosen: bool, offer: &Result<u64, Obstacle>, set: Set| {
            let about = match offer {
                Ok(size) => texts.size(*size),
                Err(obstacle) => texts.obstacle(obstacle),
            };
            Checkbox::new(("part", id))
                .label(label)
                .accessibility_label(format!("{label}. {about}"))
                .checked(is_chosen && offer.is_ok())
                .disabled(is_locked || offer.is_err())
                .on_click(cx.listener(move |this, on: &bool, _, cx| this.set_parts(|parts| set(parts, *on), cx)))
                .child(hint(about, cx))
        };
        let (chosen, offer) = (self.parts, &self.offer);
        let parts = div()
            .grid()
            .grid_cols(2)
            .gap_x_4()
            .gap_y_3()
            .child(part(0, texts.part_exefs, chosen.exefs, &offer.exefs, |parts, on| parts.exefs = on))
            .child(part(1, texts.part_romfs, chosen.romfs, &offer.romfs, |parts, on| parts.romfs = on))
            .child(part(2, texts.part_control, chosen.control, &offer.control, |parts, on| parts.control = on))
            .child(part(3, texts.part_dlc, chosen.dlc, &offer.dlc, |parts, on| parts.dlc = on));
        Some(v_flex().gap_2().child(heading(texts.what_to_extract)).child(parts))
    }
}

/// The shape of a card that is still being read.
fn skeleton(index: usize, texts: &'static Texts, cx: &Context<ExtractPage>) -> AnyElement {
    let lines = v_flex().gap_2().flex_1().child(bar(240., 16.)).child(bar(160., 16.));
    let picture = Skeleton::new().size(size(56.)).flex_none().rounded(cx.theme().radius_lg);
    let shape = h_flex().p_4().gap_4().child(picture).child(lines);
    card(cx).id(("reading", index)).aria_label(texts.reading_files).child(shape).into_any_element()
}
