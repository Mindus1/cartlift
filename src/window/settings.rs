//! The page with the settings. Every change counts at once.

use super::parts::{READABLE, Tone, heading, icon_button, key_trouble, mono, muted, note, page, page_head, rows, scrolled, segments, size};
use super::pick::{Wanted, pick};
use super::session::{Keys, Session};
use super::updater::Updater;
use crate::settings::{Appearance, Motion, Settings};
use crate::texts::{Language, Texts};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::component::{IndexPath, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Entity, ScrollHandle, SharedString, Window, div};
use std::path::PathBuf;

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

    fn choose_keys(&mut self, set: fn(&mut Settings, PathBuf), window: &mut Window, cx: &mut Context<Self>) {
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

    /// `title.keys` isn't needed, so it can be let go. Finding it again would be work, so there is a way back.
    fn forget_title_keys(&mut self, cx: &mut Context<Self>) {
        self.session.update(cx, |session, cx| {
            let Some(file) = session.settings.title_keys.clone() else { return };
            session.change(|settings| settings.title_keys = None, cx);
            let this = cx.weak_entity();
            let undo = move |cx: &mut App| {
                let _ = this.update(cx, |session, cx| session.change(|settings| settings.title_keys = Some(file.clone()), cx));
            };
            session.say((session.texts().file_forgotten)("title.keys"), None, undo, cx);
        });
    }

    fn key_row(&self, name: &'static str, path: Option<&PathBuf>, state: Div, cx: &Context<Self>) -> Div {
        let texts = self.session.read(cx).texts();
        let is_title = name == "title.keys";
        let choose = Button::new(SharedString::from(format!("choose-{name}")))
            .outline()
            .small()
            .flex_none()
            .label(if path.is_some() { texts.change } else { texts.choose })
            .accessibility_label((texts.choose_file)(name))
            .on_click(cx.listener(move |this, _, window, cx| {
                let set: fn(&mut Settings, PathBuf) =
                    if is_title { |s, file| s.title_keys = Some(file) } else { |s, file| s.prod_keys = Some(file) };
                this.choose_keys(set, window, cx);
            }));
        let forget = (is_title && path.is_some()).then(|| {
            let button = icon_button("forget", IconName::X, (texts.forget_file)(name));
            button.on_click(cx.listener(|this, _, _, cx| this.forget_title_keys(cx)))
        });
        let place = match path {
            Some(path) => mono(SharedString::from(format!("path-{name}")), path.display().to_string(), cx).into_any_element(),
            None => muted(texts.keys_not_chosen, cx).into_any_element(),
        };
        let about = v_flex().flex_1().min_w_0().gap_1().child(div().font_medium().child(name)).child(place).child(state);
        h_flex().gap_4().child(about).child(h_flex().flex_none().gap_2().children(forget).child(choose))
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
        let files = [
            self.key_row("prod.keys", settings.prod_keys.as_ref(), prod_state, cx),
            self.key_row("title.keys", settings.title_keys.as_ref(), title_state, cx),
        ];
        let words = v_flex().gap_1().child(heading(texts.keys)).child(muted(texts.keys_hint, cx));
        v_flex().gap_2().child(words).child(rows(files, cx))
    }

    fn choice<T: Copy + PartialEq + 'static, const N: usize>(
        &self,
        id: &'static str,
        label: &'static str,
        all: [(T, &'static str); N],
        chosen: T,
        set: fn(&mut Settings, T),
        cx: &App,
    ) -> Div {
        let session = self.session.clone();
        let index = all.iter().position(|(value, _)| *value == chosen).unwrap_or(0);
        let choose = move |index: usize, _: &mut Window, cx: &mut App| {
            session.update(cx, |session, cx| session.change(|settings| set(settings, all[index].0), cx));
        };
        let group = segments(id, label, all.map(|(_, name)| name), index, false, choose, cx);
        v_flex().gap_2().child(heading(label)).child(h_flex().child(group))
    }
}

impl Render for SettingsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = self.session.read(cx);
        let (texts, settings) = (session.texts(), &session.settings);
        let appearances = [(Appearance::System, texts.as_system), (Appearance::Light, texts.light), (Appearance::Dark, texts.dark)];
        let motions = [(Motion::System, texts.as_system), (Motion::On, texts.on), (Motion::Off, texts.off)];
        let language = Select::new(&self.language).w(size(200.)).accessibility_label(texts.language);
        let content = v_flex()
            .max_w(READABLE)
            .gap_6()
            .child(self.keys(texts, cx))
            .child(v_flex().gap_2().child(heading(texts.language)).child(language))
            .child(self.choice(
                "appearance",
                texts.appearance,
                appearances,
                settings.appearance,
                |settings, it| settings.appearance = it,
                cx,
            ))
            .child(self.choice("motion", texts.motion, motions, settings.motion, |settings, it| settings.motion = it, cx))
            .child(self.updater.update(cx, |updater, cx| updater.section(texts, cx)));
        page(page_head(texts.settings, "", div(), cx)).child(scrolled("settings", &self.scroll, content))
    }
}
