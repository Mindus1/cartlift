//! The page with the settings. Every change counts at once.

use super::parts::{Tone, card, heading, key_trouble, mono, muted, note, remove_button};
use super::pick::{Wanted, pick};
use super::session::{Keys, Session};
use super::updater::Updater;
use crate::settings::Appearance;
use crate::texts::{Language, Texts};
use gpui_kit::component::button::{Button, Toggle, ToggleGroup, ToggleVariants as _};
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::component::{ActiveTheme as _, IndexPath, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Entity, ScrollHandle, SharedString, Window, div, px};
use std::path::PathBuf;

const APPEARANCES: [Appearance; 3] = [Appearance::System, Appearance::Light, Appearance::Dark];

pub struct SettingsPage {
    session: Entity<Session>,
    language: Entity<SelectState<Vec<SharedString>>>,
    updater: Entity<Updater>,
    scroll: ScrollHandle,
}

impl SettingsPage {
    pub fn new(session: Entity<Session>, updater: Entity<Updater>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let chosen = session.read(cx).settings.language;
        let names: Vec<SharedString> = Language::ALL.iter().map(|language| language.name().into()).collect();
        let index = Language::ALL.iter().position(|language| *language == chosen).map(IndexPath::new);
        let language = cx.new(|cx| SelectState::new(names, index, window, cx));
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.observe(&updater, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&language, |this, _, event: &SelectEvent<Vec<SharedString>>, cx| {
            let SelectEvent::Confirm(name) = event;
            let chosen = Language::ALL.into_iter().find(|language| name.as_deref() == Some(language.name()));
            if let Some(language) = chosen {
                this.session.update(cx, |session, cx| session.change(|settings| settings.language = language, cx));
            }
        })
        .detach();
        Self { session, language, updater, scroll: ScrollHandle::new() }
    }

    fn choose_keys(&mut self, set: fn(&mut crate::settings::Settings, PathBuf), window: &mut Window, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        let filter = session.texts().filter_keys;
        let start = session.settings.prod_keys.as_ref().and_then(|file| Some(file.parent()?.to_path_buf()));
        pick(Wanted::File { filter, endings: &["keys"] }, start.as_deref(), window, cx, move |this, mut chosen, cx| {
            let file = chosen.remove(0);
            this.session.update(cx, |session, cx| {
                let is_same = session.settings.key_files();
                session.change(|settings| set(settings, file), cx);
                // The same path may have a new content.
                if is_same == session.settings.key_files() {
                    session.read_keys(cx);
                }
            });
        });
    }

    fn key_row(&self, name: &'static str, path: Option<&PathBuf>, state: Div, forget: bool, cx: &Context<Self>) -> Div {
        let texts = self.session.read(cx).texts();
        let is_title = name == "title.keys";
        let choose = Button::new(SharedString::from(format!("choose-{name}")))
            .outline()
            .small()
            .flex_none()
            .label(if path.is_some() { texts.change } else { texts.choose })
            .accessibility_label((texts.choose_file)(name))
            .on_click(cx.listener(move |this, _, window, cx| {
                let set: fn(&mut crate::settings::Settings, PathBuf) =
                    if is_title { |s, file| s.title_keys = Some(file) } else { |s, file| s.prod_keys = Some(file) };
                this.choose_keys(set, window, cx);
            }));
        let drop = cx.listener(|this, _, _, cx| {
            this.session.update(cx, |session, cx| session.change(|settings| settings.title_keys = None, cx));
        });
        let place = match path {
            Some(path) => mono(SharedString::from(format!("path-{name}")), path.display().to_string(), cx).into_any_element(),
            None => muted(texts.keys_not_chosen, cx).into_any_element(),
        };
        h_flex()
            .p_4()
            .gap_4()
            .child(v_flex().flex_1().min_w_0().gap_1().child(div().text_sm().font_medium().child(name)).child(place).child(state))
            .when(forget, |this| this.child(remove_button("forget", (texts.forget_file)(name), false, drop)))
            .child(choose)
    }

    fn keys(&self, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let session = self.session.read(cx);
        let settings = &session.settings;
        let prod_state = match &session.keys {
            Keys::None => muted(texts.no_keys_text, cx),
            Keys::Reading => muted(texts.checking, cx),
            Keys::Failed(error) => note(Tone::Bad, key_trouble(error, texts), cx),
            Keys::Ready(keys) => match keys.newest_firmware() {
                Some(firmware) => note(Tone::Good, (texts.keys_up_to)(&firmware.to_string()), cx),
                None => note(Tone::Bad, texts.keys_useless, cx),
            },
        };
        let count = session.key_set().map_or(0, |keys| keys.title_key_count());
        let title_state = match (&settings.title_keys, count) {
            (None, _) => muted(texts.title_keys_optional, cx),
            (Some(_), 0) if session.key_set().is_some_and(|keys| keys.is_title_file_gone) => note(Tone::Warning, texts.file_gone, cx),
            // As good as none, but the user may wonder.
            (Some(_), 0) if session.key_set().is_some() => note(Tone::Warning, texts.keys_useless, cx),
            (Some(_), 0) => muted(texts.title_keys_optional, cx),
            (Some(_), count) => note(Tone::Good, (texts.title_key_count)(count), cx),
        };
        let border = cx.theme().border;
        v_flex().gap_2().child(heading(texts.keys)).child(muted(texts.keys_hint, cx)).child(
            card(cx).child(self.key_row("prod.keys", settings.prod_keys.as_ref(), prod_state, false, cx)).child(
                self.key_row("title.keys", settings.title_keys.as_ref(), title_state, settings.title_keys.is_some(), cx)
                    .border_t_1()
                    .border_color(border),
            ),
        )
    }

    fn appearance(&self, texts: &'static Texts, cx: &Context<Self>) -> Div {
        let current = self.session.read(cx).settings.appearance;
        let current = APPEARANCES.iter().position(|appearance| *appearance == current).unwrap_or(0);
        let labels = [texts.as_system, texts.light, texts.dark];
        let toggles =
            labels.into_iter().enumerate().map(|(index, label)| Toggle::new(("appearance", index)).label(label).checked(index == current));
        let group =
            ToggleGroup::new("appearance").segmented().single().outline().accessibility_label(texts.appearance).children(toggles).on_click(
                cx.listener(move |this, states: &Vec<bool>, _, cx| {
                    let chosen = APPEARANCES[states.iter().position(|on| *on).unwrap_or(current)];
                    this.session.update(cx, |session, cx| session.change(|settings| settings.appearance = chosen, cx));
                    super::session::apply_appearance(chosen, cx);
                    cx.notify();
                }),
            );
        v_flex().gap_2().child(heading(texts.appearance)).child(h_flex().child(group))
    }
}

impl Render for SettingsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let texts = self.session.read(cx).texts();
        let language = v_flex()
            .gap_2()
            .child(heading(texts.language))
            .child(Select::new(&self.language).w(px(200.)).accessibility_label(texts.language));
        let updates = self.updater.update(cx, |updater, cx| updater.section(texts, cx));
        let content = v_flex()
            .id("settings-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .p_6()
            .gap_6()
            .child(self.keys(texts, cx))
            .child(language)
            .child(self.appearance(texts, cx))
            .child(updates);
        super::scrolled(content, &self.scroll)
    }
}
