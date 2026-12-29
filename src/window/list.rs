//! A list of files that each become one result, for converting and for lowering the firmware.

use super::parts::{Tone, file_trouble, icon_button, mono, muted, note, rows};
use super::session::{Origin, Session, SessionEvent};
use crate::engine::convert::Preview;
use crate::engine::monitor::{Entry, Monitor};
use crate::engine::paths::{display_name, without_repetition};
use crate::texts::Texts;
use gpui_kit::assets::IconName;
use gpui_kit::component::{Disableable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Div, Entity, EventEmitter, Task, Window, div};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

/// The files are others than before, so everything has to be looked at again.
pub struct ListChanged;

enum Ending {
    Done,
    /// The problem, as a position in the log. The sentence depends on the language.
    Failed(Arc<Monitor>, usize),
}

type Look = Arc<dyn Fn() -> Vec<Preview> + Send + Sync>;

pub struct FileList {
    session: Entity<Session>,
    origin: Origin,
    pub paths: Vec<PathBuf>,
    /// Then not everything on it is a file.
    pub takes_folders: bool,
    previews: HashMap<PathBuf, Preview>,
    /// How the last job ended for each file, until something changes.
    endings: HashMap<PathBuf, Ending>,
    is_checking: bool,
    checking: Task<()>,
    /// Tells what will become of the files.
    look: Look,
    adding: Task<()>,
    /// Files that were dropped and aren't on the list yet.
    is_adding: bool,
}

impl EventEmitter<ListChanged> for FileList {}

impl FileList {
    pub fn new(session: Entity<Session>, origin: Origin, cx: &mut Context<Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&session, |this, _, event: &SessionEvent, cx| {
            if matches!(event, SessionEvent::JobEnded(origin) if *origin == this.origin) {
                this.note_endings(cx);
                // The results are there now, so another start would replace them.
                this.refresh(cx);
            }
        })
        .detach();
        Self {
            session,
            origin,
            paths: Vec::new(),
            takes_folders: false,
            previews: HashMap::new(),
            endings: HashMap::new(),
            is_checking: false,
            checking: Task::ready(()),
            look: Arc::new(Vec::new),
            adding: Task::ready(()),
            is_adding: false,
        }
    }

    /// What a row says, without its sentence.
    #[cfg(test)]
    pub fn state(&self, index: usize) -> &'static str {
        let path = &self.paths[index];
        let preview = self.previews.get(path);
        match (self.endings.get(path), preview) {
            (Some(Ending::Failed(..)), _) => "failed",
            (Some(Ending::Done), Some(preview)) if preview.replaces => "done, replaces",
            (Some(Ending::Done), _) => "done",
            (None, Some(preview)) if preview.replaces => "replaces",
            (None, Some(_)) => "becomes",
            (None, None) => "unknown",
        }
    }

    fn is_locked(&self, cx: &Context<Self>) -> bool {
        self.session.read(cx).is_working_for(self.origin)
    }

    /// How much is on it.
    pub fn count(&self, texts: &Texts) -> String {
        (if self.takes_folders { texts.item_count } else { texts.file_count })(self.paths.len())
    }

    pub fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }

    pub fn add(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        // What was dropped before may still be coming.
        let before = std::mem::replace(&mut self.adding, Task::ready(()));
        self.is_adding = true;
        self.adding = cx.spawn(async move |this, cx| {
            before.await;
            let known = this.update(cx, |this, _| this.paths.clone()).unwrap_or_default();
            let count = known.len();
            let all = async move { without_repetition(&[known, paths].concat()).split_off(count) };
            let fresh = cx.background_spawn(all).await;
            let _ = this.update(cx, |this, cx| {
                this.is_adding = false;
                if !this.is_locked(cx) {
                    // The list may be shorter by now, and what was removed stays removed.
                    this.set([this.paths.clone(), fresh].concat(), cx);
                }
                cx.notify();
            });
        });
    }

    fn set(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.paths = paths;
        cx.emit(ListChanged);
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.take_off(|_| true, cx);
    }

    /// Takes files off the list at once and offers the way back, instead of asking first.
    fn take_off(&mut self, goes: impl Fn(&PathBuf) -> bool, cx: &mut Context<Self>) {
        if self.is_locked(cx) {
            return;
        }
        let gone: Vec<_> = self.paths.iter().cloned().enumerate().filter(|(_, path)| goes(path)).collect();
        self.set(self.paths.iter().filter(|path| !goes(path)).cloned().collect(), cx);
        let this = cx.weak_entity();
        self.session.update(cx, |session, cx| {
            let texts = session.texts();
            let text = (if self.takes_folders { texts.items_removed } else { texts.files_removed })(gone.len());
            let undo = move |cx: &mut App| {
                let _ = this.update(cx, |this, cx| {
                    let mut paths = this.paths.clone();
                    put_back(&mut paths, gone.iter().cloned(), |one, other| one == other);
                    this.set(paths, cx);
                });
            };
            session.say(text, Some(self.origin), undo, cx);
        });
    }

    /// Looks at all files again. `preview` runs beside the window.
    pub fn check(&mut self, look: impl Fn() -> Vec<Preview> + Send + Sync + 'static, cx: &mut Context<Self>) {
        self.look = Arc::new(look);
        self.forget_endings(cx);
        self.refresh(cx);
    }

    /// How the last job ended says nothing about the next one.
    pub fn forget_endings(&mut self, cx: &mut Context<Self>) {
        self.endings.clear();
        cx.notify();
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.is_checking = !self.paths.is_empty();
        let look = self.look.clone();
        let previews = cx.background_spawn(async move { look() });
        // A check that isn't finished is given up here.
        self.checking = cx.spawn(async move |this, cx| {
            let previews = previews.await;
            let _ = this.update(cx, |this, cx| {
                this.previews = previews.into_iter().map(|preview| (preview.input.clone(), preview)).collect();
                this.is_checking = false;
                cx.notify();
            });
        });
        cx.notify();
    }

    /// Files that something can be made of. None while that isn't known.
    pub fn ready(&self) -> Vec<PathBuf> {
        if self.is_checking || self.is_adding {
            return Vec::new();
        }
        let fits = |path: &&PathBuf| self.previews.get(*path).is_some_and(|preview| preview.trouble.is_none());
        self.paths.iter().filter(fits).cloned().collect()
    }

    /// Why no job can start, if the page doesn't say it anyway.
    pub fn obstacle(&self, session: &Session) -> Option<&'static str> {
        if !session.may_start() {
            return Some(session.texts().busy);
        }
        let is_known = !self.is_checking && !self.is_adding;
        (is_known && self.ready().is_empty()).then_some(session.texts().nothing_usable)
    }

    fn note_endings(&mut self, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        let Some(run) = &session.run else { return };
        let report = run.monitor.report();
        let problem = |path: &PathBuf| {
            let is_it = |entry: &Entry| matches!(entry, Entry::Problem(problem) if problem.input.as_ref() == Some(path));
            report.log.iter().position(is_it)
        };
        self.endings = self
            .paths
            .iter()
            .filter_map(|path| {
                let result = &self.previews.get(path)?.result;
                let ending =
                    if report.results.contains(result) { Ending::Done } else { Ending::Failed(run.monitor.clone(), problem(path)?) };
                Some((path.clone(), ending))
            })
            .collect();
        drop(report);
        cx.notify();
    }

    fn row(&self, index: usize, path: &PathBuf, cx: &Context<Self>) -> Div {
        let texts = self.session.read(cx).texts();
        let name = display_name(path);
        let preview = self.previews.get(path);
        let state = match (self.endings.get(path), preview) {
            (Some(Ending::Done), Some(preview)) if preview.replaces && !self.is_locked(cx) => {
                v_flex().child(note(Tone::Good, texts.done, cx)).child(muted((texts.replaces_again)(&display_name(&preview.result)), cx))
            }
            (Some(Ending::Done), _) => note(Tone::Good, texts.done, cx),
            (Some(Ending::Failed(monitor, index)), _) => match monitor.report().log.get(*index) {
                Some(Entry::Problem(problem)) => note(Tone::Bad, texts.error(&problem.error), cx),
                _ => div(),
            },
            (None, Some(preview)) if !self.is_checking => match &preview.trouble {
                Some(error) => file_trouble(error, texts, cx),
                None if preview.replaces => note(Tone::Warning, (texts.replaces)(&display_name(&preview.result)), cx),
                None => muted((texts.becomes)(&display_name(&preview.result)), cx),
            },
            _ => muted(texts.checking, cx),
        };
        let path = path.clone();
        let remove = icon_button(("remove", index), IconName::X, (texts.remove_file)(&name))
            .disabled(self.is_locked(cx))
            .on_click(cx.listener(move |this, _, _, cx| this.take_off(|other| *other == path, cx)));
        h_flex()
            .items_start()
            .gap_4()
            .child(v_flex().flex_1().min_w_0().gap_1().child(mono(("file", index), name, cx)).child(state))
            .child(remove)
    }
}

impl Render for FileList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        rows(self.paths.iter().enumerate().map(|(index, path)| self.row(index, path, cx)), cx)
    }
}

/// Puts what was taken off a list back to where it was. What came onto it meanwhile stays, and nothing is there twice.
pub fn put_back<T>(list: &mut Vec<T>, gone: impl IntoIterator<Item = (usize, T)>, is_same: impl Fn(&T, &T) -> bool) {
    for (index, item) in gone {
        if !list.iter().any(|other| is_same(other, &item)) {
            list.insert(index.min(list.len()), item);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::put_back;

    #[test]
    fn what_was_taken_off_goes_back_to_where_it_was() {
        let after = |list: &str, gone: &[(usize, char)]| {
            let mut list: Vec<char> = list.chars().collect();
            put_back(&mut list, gone.iter().copied(), |one, other| one == other);
            list.into_iter().collect::<String>()
        };
        assert_eq!(after("bd", &[(0, 'a'), (2, 'c')]), "abcd");
        assert_eq!(after("", &[(0, 'a'), (1, 'b')]), "ab");
        assert_eq!(after("xy", &[(0, 'a'), (1, 'b')]), "abxy", "what came meanwhile stays");
        assert_eq!(after("ba", &[(1, 'b')]), "ba", "somebody has added it again");
        assert_eq!(after("a", &[(5, 'f')]), "af");
    }
}
