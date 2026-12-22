//! Newer versions of Cartlift: a note in the sidebar and a section in the settings.

use super::parts::{Tone, card, heading, muted, note};
use super::session::Session;
use crate::settings::Updates;
use crate::texts::Texts;
use crate::update::{self, Source, Trouble, Version};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Entity, Task, div};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DAY: u64 = 24 * 60 * 60;
const REFRESH: Duration = Duration::from_millis(100);
const DOWNLOADS: &str = "https://github.com/Mindus1/cartlift/releases/latest";

#[derive(Debug)]
pub enum State {
    Idle,
    Checking,
    UpToDate,
    /// From 0 to 1.
    Installing(f32),
    Failed(Trouble),
}

pub struct Updater {
    session: Entity<Session>,
    source: Source,
    /// What would be replaced. Nothing if that isn't possible.
    program: Option<PathBuf>,
    pub state: State,
    working: Task<()>,
}

impl Updater {
    pub fn new(session: Entity<Session>, source: Source, program: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        Self { session, source, program, state: State::Idle, working: Task::ready(()) }
    }

    /// The newer version that is known.
    pub fn available(&self, cx: &Context<Self>) -> Option<Version> {
        let newest = Version::parse(self.session.read(cx).settings.updates.newest.as_deref()?)?;
        Some(newest).filter(|version| *version > Version::own())
    }

    /// Once a day, unless the user doesn't want that.
    pub fn check_if_due(&mut self, cx: &mut Context<Self>) {
        if is_due(&self.session.read(cx).settings.updates, now()) {
            self.check(false, cx);
        }
    }

    /// Only somebody who asked is told that it didn't work.
    pub fn check(&mut self, is_asked: bool, cx: &mut Context<Self>) {
        if matches!(self.state, State::Checking | State::Installing(_)) {
            return;
        }
        self.state = State::Checking;
        cx.notify();
        let source = self.source.clone();
        let newest = cx.background_spawn(async move { source.newest() });
        self.working = cx.spawn(async move |this, cx| {
            let newest = newest.await;
            let _ = this.update(cx, |this, cx| {
                this.state = match newest {
                    Ok(package) => {
                        let newest = package.map(|package| package.version.to_string());
                        let remember = |settings: &mut crate::settings::Settings| {
                            settings.updates.newest = newest;
                            settings.updates.checked = now();
                        };
                        this.session.update(cx, |session, cx| session.change(remember, cx));
                        if this.available(cx).is_some() { State::Idle } else { State::UpToDate }
                    }
                    Err(trouble) if is_asked => State::Failed(trouble),
                    Err(_) => State::Idle,
                };
                cx.notify();
            });
        });
    }

    pub fn install(&mut self, cx: &mut Context<Self>) {
        let Some(program) = self.program.clone().filter(|_| self.session.read(cx).may_start()) else { return };
        self.state = State::Installing(0.0);
        self.session.update(cx, |session, cx| {
            session.is_updating = true;
            cx.notify();
        });
        let progress = Arc::new(AtomicU32::new(0));
        let install = cx.background_spawn({
            let (source, program, progress) = (self.source.clone(), program.clone(), progress.clone());
            async move {
                // What is known may be a day old.
                let package = source.newest()?.filter(|package| package.version > Version::own()).ok_or(Trouble::Untrusted)?;
                update::install(&source, &package, &program, &|part| progress.store(part.to_bits(), Ordering::Relaxed))
            }
        });
        let watch = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(REFRESH).await;
                let part = f32::from_bits(progress.load(Ordering::Relaxed));
                let updated = this.update(cx, |this: &mut Self, cx| {
                    this.state = State::Installing(part);
                    cx.notify();
                });
                if updated.is_err() {
                    break;
                }
            }
        });
        self.working = cx.spawn(async move |this, cx| {
            let result = install.await;
            drop(watch);
            let _ = this.update(cx, |this, cx| match result {
                Ok(()) => {
                    // It waits until this one has ended and written the settings.
                    cx.set_restart_path(program);
                    cx.restart();
                }
                Err(trouble) => {
                    this.state = State::Failed(trouble);
                    this.session.update(cx, |session, cx| {
                        session.is_updating = false;
                        cx.notify();
                    });
                    cx.notify();
                }
            });
        });
        cx.notify();
    }

    /// The section in the settings.
    pub fn section(&self, texts: &'static Texts, cx: &mut Context<Self>) -> Div {
        let is_busy = matches!(self.state, State::Checking | State::Installing(_));
        let state = match (&self.state, self.available(cx)) {
            (State::Checking, _) => muted(texts.checking, cx),
            (State::Installing(_), _) => muted(texts.updates_installing, cx),
            (State::Failed(trouble), _) => note(Tone::Warning, trouble_text(trouble, texts), cx),
            (_, Some(version)) => note(Tone::Good, (texts.updates_available)(&version.to_string()), cx),
            (State::UpToDate, None) => note(Tone::Good, texts.updates_none, cx),
            (State::Idle, None) => muted("\u{A0}", cx),
        };
        let check = Button::new("check-updates")
            .outline()
            .small()
            .flex_none()
            .label(texts.updates_check)
            .disabled(is_busy)
            .on_click(cx.listener(|this, _, _, cx| this.check(true, cx)));
        let version = div().text_sm().font_medium().child(format!("Cartlift {}", Version::own()));
        let automatic = Checkbox::new("automatic-updates")
            .label(texts.updates_automatic)
            .checked(self.session.read(cx).settings.updates.automatic)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.session.update(cx, |session, cx| session.change(|settings| settings.updates.automatic = *on, cx));
            }))
            .child(muted(texts.updates_automatic_hint, cx).pb_1());
        let border = cx.theme().border;
        v_flex().gap_2().child(heading(texts.updates)).child(
            card(cx)
                .child(h_flex().p_4().gap_4().child(v_flex().flex_1().min_w_0().gap_1().child(version).child(state)).child(check))
                .child(div().p_4().border_t_1().border_color(border).child(automatic)),
        )
    }
}

/// The note in the sidebar. Without a newer version there is nothing to see.
impl Render for Updater {
    fn render(&mut self, _: &mut gpui_kit::Window, cx: &mut Context<Self>) -> impl IntoElement {
        let texts = self.session.read(cx).texts();
        let Some(version) = self.available(cx) else { return div().into_any_element() };
        let version = version.to_string();
        let page = format!("https://github.com/Mindus1/cartlift/releases/tag/v{version}");
        let trouble = match &self.state {
            State::Failed(trouble) => Some(trouble_text(trouble, texts)),
            _ => self.program.is_none().then(|| texts.updates_no_access.to_owned()),
        };
        let is_working = self.session.read(cx).is_working();
        let action = match (&self.state, &trouble) {
            (State::Installing(part), _) => v_flex()
                .gap_2()
                .child(muted(texts.updates_installing, cx))
                .child(Progress::new("update-progress").small().value(part * 100.0).accessibility_label(texts.updates_installing))
                .into_any_element(),
            // Without a network it is worth trying again.
            (state, Some(_)) if !matches!(state, State::Failed(Trouble::Offline)) => Button::new("open-downloads")
                .outline()
                .small()
                .label(texts.updates_page)
                .on_click(|_, _, cx| cx.open_url(DOWNLOADS))
                .into_any_element(),
            _ => Button::new("install-update")
                .primary()
                .small()
                .label(texts.updates_install)
                .disabled(is_working)
                .when(is_working, |this| this.tooltip(texts.busy))
                .on_click(cx.listener(|this, _, _, cx| this.install(cx)))
                .into_any_element(),
        };
        let news = Button::new("update-news").ghost().small().label(texts.updates_news).on_click(move |_, _, cx| cx.open_url(&page));
        v_flex()
            .id("update-note")
            .p_2()
            .gap_2()
            .child(div().text_sm().font_medium().child((texts.updates_available)(&version)))
            .children(trouble.map(|trouble| muted(trouble, cx)))
            .child(action)
            .when(!matches!(self.state, State::Installing(_)), |this| this.child(news))
            .into_any_element()
    }
}

fn is_due(updates: &Updates, now: u64) -> bool {
    // A check in the future was made with a wrong clock.
    updates.automatic && !(updates.checked..updates.checked.saturating_add(DAY)).contains(&now)
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_secs())
}

fn trouble_text(trouble: &Trouble, texts: &Texts) -> String {
    match trouble {
        Trouble::Offline => texts.updates_offline.into(),
        Trouble::Untrusted => texts.updates_untrusted.into(),
        Trouble::NoAccess => texts.updates_no_access.into(),
        Trouble::DoesNotStart => texts.updates_no_start.into(),
        Trouble::Failed(error) => texts.error(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_is_due_once_a_day() {
        let updates = |automatic, checked| Updates { automatic, checked, newest: None };
        assert!(is_due(&updates(true, 0), 100 * DAY));
        assert!(!is_due(&updates(true, 99 * DAY + 1), 100 * DAY));
        assert!(is_due(&updates(true, 99 * DAY), 100 * DAY));
        assert!(is_due(&updates(true, 200 * DAY), 100 * DAY), "the clock was wrong");
        assert!(!is_due(&updates(false, 0), 100 * DAY));
    }
}
