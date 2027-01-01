//! Newer versions of Cartlift: a note in the sidebar and a section in the settings.

use super::parts::{BODY, Tone, heading, muted, note, rows};
use super::session::Session;
use crate::settings::Updates;
use crate::texts::Texts;
use crate::update::{self, Package, Source, Trouble, Version};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{Disableable as _, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Entity, Task, div};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DAY: u64 = 24 * 60 * 60;
const REFRESH: Duration = Duration::from_millis(100);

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
    /// Set to stop a download.
    cancelled: Arc<AtomicBool>,
}

impl Updater {
    pub fn new(session: Entity<Session>, source: Source, program: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        Self { session, source, program, state: State::Idle, working: Task::ready(()), cancelled: Arc::default() }
    }

    /// The newer version that is known.
    pub fn available(&self, cx: &Context<Self>) -> Option<Version> {
        let (newest, own) = (Version::parse(self.session.read(cx).settings.updates.newest.as_deref()?)?, Version::own());
        // Somebody who went back from a beta to a release doesn't want the next beta.
        (newest > own && (own.is_beta() || !newest.is_beta())).then_some(newest)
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
                        this.remember(package.as_ref(), cx);
                        if this.available(cx).is_some() { State::Idle } else { State::UpToDate }
                    }
                    Err(trouble) if is_asked => State::Failed(trouble),
                    Err(_) => State::Idle,
                };
                cx.notify();
            });
        });
    }

    fn remember(&self, package: Option<&Package>, cx: &mut Context<Self>) {
        let newest = package.map(|package| package.version.to_string());
        let remember = |settings: &mut crate::settings::Settings| {
            settings.updates.newest = newest;
            settings.updates.checked = now();
        };
        self.session.update(cx, |session, cx| session.change(remember, cx));
    }

    /// Stops a download. If the program is being replaced already, that goes on to its end.
    pub fn cancel(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    pub fn install(&mut self, cx: &mut Context<Self>) {
        let Some(program) = self.program.clone().filter(|_| self.session.read(cx).may_start()) else { return };
        self.state = State::Installing(0.0);
        self.session.update(cx, |session, cx| {
            session.is_updating = true;
            cx.notify();
        });
        self.cancelled = Arc::default();
        let progress = Arc::new(AtomicU32::new(0));
        let install = cx.background_spawn({
            let (source, program) = (self.source.clone(), program.clone());
            let (progress, cancelled) = (progress.clone(), self.cancelled.clone());
            async move {
                // What is known may be a day old, and then there may be nothing newer any more.
                let newest = source.newest()?;
                let Some(package) = newest.clone().filter(|package| package.version > Version::own()) else { return Ok(Err(newest)) };
                let on_progress = |part: f32| {
                    progress.store(part.to_bits(), Ordering::Relaxed);
                    !cancelled.load(Ordering::Relaxed)
                };
                update::install(&source, &package, &program, &on_progress).map(Ok)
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
            let result: Result<Result<(), Option<Package>>, Trouble> = install.await;
            drop(watch);
            let _ = this.update(cx, |this, cx| {
                this.state = match result {
                    // The window is only waiting for this. The new version is there at the next start.
                    Ok(Ok(())) if this.session.read(cx).is_quitting => State::Idle,
                    Ok(Ok(())) => {
                        // It waits until this one has ended and written the settings.
                        cx.set_restart_path(program);
                        cx.restart();
                        return;
                    }
                    Ok(Err(newest)) => {
                        this.remember(newest.as_ref(), cx);
                        State::UpToDate
                    }
                    Err(Trouble::Cancelled) => State::Idle,
                    Err(trouble) => State::Failed(trouble),
                };
                this.session.update(cx, |session, cx| {
                    session.is_updating = false;
                    cx.notify();
                });
                cx.notify();
            });
        });
        cx.notify();
    }

    /// The section in the settings.
    pub fn section(&self, texts: &'static Texts, cx: &mut Context<Self>) -> Div {
        let is_busy = matches!(self.state, State::Checking | State::Installing(_));
        let (tone, state) = match (&self.state, self.available(cx)) {
            (State::Checking, _) => (Tone::Neutral, texts.checking.to_owned()),
            (State::Installing(_), _) => (Tone::Neutral, texts.updates_installing.to_owned()),
            (State::Failed(trouble), _) => (Tone::Warning, trouble_text(trouble, texts)),
            (_, Some(version)) => (Tone::Neutral, (texts.updates_available)(&version.to_string())),
            (State::UpToDate, None) => (Tone::Good, texts.updates_none.to_owned()),
            (State::Idle, None) => (Tone::Neutral, String::new()),
        };
        let state = (!state.is_empty()).then(|| note(tone, LiveRegion::new("update-state", state), cx));
        let check = Button::new("check-updates")
            .outline()
            .small()
            .flex_none()
            .label(texts.updates_check)
            .disabled(is_busy)
            .on_click(cx.listener(|this, _, _, cx| this.check(true, cx)));
        let version = div().font_medium().child(format!("Cartlift {}", Version::own()));
        let automatic = Switch::new("automatic-updates")
            .accessibility_label(texts.updates_automatic)
            .checked(self.session.read(cx).settings.updates.automatic)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.session.update(cx, |session, cx| session.change(|settings| settings.updates.automatic = *on, cx));
            }));
        let daily = div().font_medium().child(texts.updates_automatic);
        let row = |name: Div, about: Option<Div>| h_flex().gap_4().child(v_flex().flex_1().min_w_0().gap_1().child(name).children(about));
        let hint = muted(texts.updates_automatic_hint, cx);
        let parts = [row(version, state).child(check), row(daily, Some(hint)).child(automatic)];
        v_flex().gap_2().child(heading(texts.updates)).child(rows(parts, cx))
    }
}

/// The note in the sidebar. Without a newer version there is nothing to see.
impl Render for Updater {
    fn render(&mut self, _: &mut gpui_kit::Window, cx: &mut Context<Self>) -> impl IntoElement {
        let texts = self.session.read(cx).texts();
        let Some(version) = self.available(cx) else { return div().into_any_element() };
        let version = version.to_string();
        let page = format!("https://github.com/ferrichrome/cartlift/releases/tag/v{version}");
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
                .child(h_flex().child(
                    Button::new("cancel-update").outline().small().label(texts.cancel).on_click(cx.listener(|this, _, _, _| this.cancel())),
                ))
                .into_any_element(),
            // Without a network it is worth trying again.
            (state, Some(_)) if !matches!(state, State::Failed(Trouble::Offline)) => Button::new("open-downloads")
                .outline()
                .small()
                .icon(IconName::ExternalLink)
                .label(texts.updates_page)
                .on_click({
                    let page = page.clone();
                    move |_, _, cx| cx.open_url(&page)
                })
                .into_any_element(),
            // The accent belongs to the main button of the page beside it.
            _ => Button::new("install-update")
                .outline()
                .small()
                .label(texts.updates_install)
                .disabled(is_working)
                .when(is_working, |this| this.tooltip(texts.busy))
                .on_click(cx.listener(|this, _, _, cx| this.install(cx)))
                .into_any_element(),
        };
        let news = Button::new("update-news").link().small().px_0().icon(IconName::ExternalLink).label(texts.updates_news);
        let news = news.on_click(move |_, _, cx| cx.open_url(&page));
        v_flex()
            .id("update-note")
            .p_2()
            .gap_2()
            .text_size(BODY)
            .child(LiveRegion::new("update-available", (texts.updates_available)(&version)).font_medium())
            .child(muted(trouble.unwrap_or_else(|| texts.updates_restarts.into()), cx))
            .child(action)
            .when(!matches!(self.state, State::Installing(_)), |this| this.child(h_flex().child(news)))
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
        Trouble::Cancelled => texts.cancelled.into(),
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
