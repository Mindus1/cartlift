//! What all pages share: the settings, the keys, the job, and what is said to the user.

use super::note::Said;
use crate::engine::error::{Error, Result};
use crate::engine::firmware::Firmware;
use crate::engine::job::{Job, Outcome, Work};
use crate::engine::keys::KeySet;
use crate::engine::monitor::Monitor;
use crate::settings::{Settings, Store};
use crate::texts::Texts;
use gpui_kit::{App, AppContext as _, Context, EventEmitter, Task};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

/// Which page a job belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    Extract,
    Convert,
    Firmware,
}

/// The running or the last job.
pub struct Run {
    pub origin: Origin,
    pub monitor: Arc<Monitor>,
    /// Where the results go.
    pub folder: PathBuf,
    /// Nothing while it works.
    pub outcome: Option<Outcome>,
    _watch: Task<()>,
}

/// What the key files are good for.
#[derive(Default)]
pub enum Keys {
    /// No file is chosen.
    #[default]
    None,
    Reading,
    Ready(Arc<KeySet>),
    Failed(Error),
}

pub enum SessionEvent {
    /// Files have to be looked at again.
    KeysChanged,
    LanguageChanged,
    /// The window applies them.
    SettingsChanged,
    JobStarted(Origin),
    JobEnded(Origin),
    Say(Said),
}

pub struct Session {
    pub settings: Settings,
    pub keys: Keys,
    pub run: Option<Run>,
    /// The log takes room from the pages, so they have to know.
    pub wants_log: bool,
    /// Cartlift is about to be replaced, so nothing else may start.
    pub is_updating: bool,
    /// The window closes as soon as that can't hurt any more.
    pub is_quitting: bool,
    store: Store,
    reading_keys: Task<()>,
}

impl EventEmitter<SessionEvent> for Session {}

/// How often the window looks at a running job.
const REFRESH: Duration = Duration::from_millis(100);

impl Session {
    pub fn new(store: Store, settings: Settings, cx: &mut Context<Self>) -> Self {
        // Whoever changes something and quits at once expects it to be there next time.
        cx.on_app_quit(|this, cx| {
            let store = this.store.clone();
            cx.background_spawn(async move { store.write() })
        })
        .detach();
        let mut this = Self {
            settings,
            keys: Keys::None,
            run: None,
            wants_log: false,
            is_updating: false,
            is_quitting: false,
            store,
            reading_keys: Task::ready(()),
        };
        this.read_keys(cx);
        this
    }

    pub fn texts(&self) -> &'static Texts {
        self.settings.language.texts()
    }

    /// Changes count at once and are written behind the scenes.
    pub fn change(&mut self, change: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        let before = self.settings.clone();
        change(&mut self.settings);
        if self.settings == before {
            return;
        }
        self.store.keep(self.settings.clone());
        let store = self.store.clone();
        cx.background_spawn(async move { store.write() }).detach();
        if before.key_files() != self.settings.key_files() {
            self.read_keys(cx);
        }
        if before.language != self.settings.language {
            cx.emit(SessionEvent::LanguageChanged);
        }
        cx.emit(SessionEvent::SettingsChanged);
        cx.notify();
    }

    /// Says what was just done to a list or a setting, and offers the way back.
    pub fn say(&self, text: String, origin: Option<Origin>, undo: impl Fn(&mut App) + 'static, cx: &mut Context<Self>) {
        cx.emit(SessionEvent::Say(Said { text: text.into(), undo: Rc::new(undo), origin }));
    }

    pub fn read_keys(&mut self, cx: &mut Context<Self>) {
        let Some(files) = self.settings.key_files() else {
            self.reading_keys = Task::ready(());
            self.keys = Keys::None;
            cx.emit(SessionEvent::KeysChanged);
            return;
        };
        self.keys = Keys::Reading;
        self.reading_keys = cx.spawn(async move |this, cx| {
            let load = async move { KeySet::load(&files.prod, files.title.as_deref()) };
            let keys: Result<KeySet> = cx.background_spawn(load).await;
            let _ = this.update(cx, |this, cx| {
                this.keys = match keys {
                    Ok(keys) => Keys::Ready(Arc::new(keys)),
                    Err(error) => Keys::Failed(error),
                };
                cx.emit(SessionEvent::KeysChanged);
                cx.notify();
            });
        });
    }

    pub fn key_set(&self) -> Option<Arc<KeySet>> {
        match &self.keys {
            Keys::Ready(keys) => Some(keys.clone()),
            _ => None,
        }
    }

    pub fn are_keys_being_read(&self) -> bool {
        matches!(self.keys, Keys::Reading)
    }

    pub fn has_keys_for(&self, firmware: Firmware) -> bool {
        self.key_set().is_some_and(|keys| keys.has_generation(firmware.generation))
    }

    pub fn is_working(&self) -> bool {
        self.run.as_ref().is_some_and(|run| run.outcome.is_none())
    }

    pub fn shows_log(&self) -> bool {
        self.wants_log && self.run.is_some()
    }

    pub fn may_start(&self) -> bool {
        !self.is_working() && !self.is_updating
    }

    /// While a list is being worked through, its page can't change it.
    pub fn is_working_for(&self, origin: Origin) -> bool {
        self.is_working() && self.run.as_ref().is_some_and(|run| run.origin == origin)
    }

    pub fn start(&mut self, origin: Origin, folder: PathBuf, work: Work, cx: &mut Context<Self>) {
        if !self.may_start() {
            return;
        }
        let monitor = Arc::new(Monitor::default());
        let job = Job { keys: self.settings.key_files(), work };
        let thread = std::thread::spawn({
            let monitor = monitor.clone();
            move || job.run(&monitor)
        });
        let watch = cx.spawn(async move |this, cx| {
            let mut thread = Some(thread);
            loop {
                cx.background_executor().timer(REFRESH).await;
                let is_finished = thread.as_ref().is_none_or(JoinHandle::is_finished);
                let outcome = if is_finished { thread.take().map(outcome_of) } else { None };
                let updated = this.update(cx, |this, cx| {
                    if let (Some(run), Some(outcome)) = (&mut this.run, outcome) {
                        run.outcome = Some(outcome);
                        cx.emit(SessionEvent::JobEnded(origin));
                    }
                    cx.notify();
                });
                if is_finished || updated.is_err() {
                    break;
                }
            }
        });
        self.run = Some(Run { origin, monitor, folder, outcome: None, _watch: watch });
        cx.emit(SessionEvent::JobStarted(origin));
        cx.notify();
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        if let Some(run) = &self.run {
            run.monitor.cancel();
            cx.notify();
        }
    }

    /// Puts the result of the last job away.
    pub fn dismiss(&mut self, cx: &mut Context<Self>) {
        if !self.is_working() {
            self.run = None;
            cx.notify();
        }
    }
}

fn outcome_of(thread: JoinHandle<Outcome>) -> Outcome {
    // `Job::run` catches panics itself.
    thread.join().unwrap_or(Outcome::Failed(Error::Internal))
}
