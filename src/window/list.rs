//! A list of files that each become one result, for converting and for lowering the firmware.

use super::parts::{Tone, card, mono, muted, note, remove_button};
use super::session::{Origin, Session, SessionEvent};
use crate::engine::convert::Preview;
use crate::engine::paths::{display_name, without_repetition};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, EventEmitter, ScrollHandle, Task, Window, div};
use std::collections::HashMap;
use std::path::PathBuf;

/// The files are others than before, so everything has to be looked at again.
pub struct ListChanged;

enum Ending {
    Done,
    Failed(String),
}

pub struct FileList {
    session: Entity<Session>,
    origin: Origin,
    pub paths: Vec<PathBuf>,
    previews: HashMap<PathBuf, Preview>,
    /// How the last job ended for each file, until something changes.
    endings: HashMap<PathBuf, Ending>,
    is_checking: bool,
    checking: Task<()>,
    adding: Task<()>,
    scroll: ScrollHandle,
}

impl EventEmitter<ListChanged> for FileList {}

impl FileList {
    pub fn new(session: Entity<Session>, origin: Origin, cx: &mut Context<Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&session, |this, _, event: &SessionEvent, cx| {
            if matches!(event, SessionEvent::JobEnded(origin) if *origin == this.origin) {
                this.note_endings(cx);
            }
        })
        .detach();
        Self {
            session,
            origin,
            paths: Vec::new(),
            previews: HashMap::new(),
            endings: HashMap::new(),
            is_checking: false,
            checking: Task::ready(()),
            adding: Task::ready(()),
            scroll: ScrollHandle::new(),
        }
    }

    fn is_locked(&self, cx: &Context<Self>) -> bool {
        self.session.read(cx).is_working_for(self.origin)
    }

    pub fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }

    pub fn add(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        // What was dropped before may still be coming.
        let before = std::mem::replace(&mut self.adding, Task::ready(()));
        self.adding = cx.spawn(async move |this, cx| {
            before.await;
            let known = this.update(cx, |this, _| this.paths.clone()).unwrap_or_default();
            let all = cx.background_spawn(async move { without_repetition(&[known, paths].concat()) }).await;
            let _ = this.update(cx, |this, cx| {
                if !this.is_locked(cx) {
                    this.set(all, cx);
                }
            });
        });
    }

    fn set(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.paths = paths;
        cx.emit(ListChanged);
        cx.notify();
    }

    fn remove(&mut self, path: &PathBuf, cx: &mut Context<Self>) {
        if !self.is_locked(cx) {
            let paths = self.paths.iter().filter(|other| *other != path).cloned().collect();
            self.set(paths, cx);
        }
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        if !self.is_locked(cx) {
            self.set(Vec::new(), cx);
        }
    }

    /// Looks at all files again. `preview` runs beside the window.
    pub fn check(&mut self, preview: impl FnOnce() -> Vec<Preview> + Send + 'static, cx: &mut Context<Self>) {
        self.endings.clear();
        self.is_checking = !self.paths.is_empty();
        let previews = cx.background_spawn(async move { preview() });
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
        if self.is_checking {
            return Vec::new();
        }
        let fits = |path: &&PathBuf| self.previews.get(*path).is_some_and(|preview| preview.trouble.is_none());
        self.paths.iter().filter(fits).cloned().collect()
    }

    fn note_endings(&mut self, cx: &mut Context<Self>) {
        let session = self.session.read(cx);
        let Some(run) = &session.run else { return };
        let texts = session.texts();
        let report = run.monitor.report();
        self.endings = self
            .paths
            .iter()
            .filter_map(|path| {
                let result = &self.previews.get(path)?.result;
                let name = display_name(path);
                let problem = report.first_problems().find(|problem| problem.file == name);
                let ending = match problem {
                    _ if report.results.contains(result) => Ending::Done,
                    Some(problem) => Ending::Failed(texts.error(&problem.error)),
                    None => return None,
                };
                Some((path.clone(), ending))
            })
            .collect();
        drop(report);
        cx.notify();
    }

    fn row(&self, index: usize, path: &PathBuf, cx: &Context<Self>) -> gpui_kit::Div {
        let texts = self.session.read(cx).texts();
        let name = display_name(path);
        let preview = self.previews.get(path);
        let state = match (self.endings.get(path), preview) {
            (Some(Ending::Done), _) => note(Tone::Good, texts.done, cx),
            (Some(Ending::Failed(reason)), _) => note(Tone::Bad, reason.clone(), cx),
            (None, Some(preview)) if !self.is_checking => match &preview.trouble {
                Some(error) => note(Tone::Bad, texts.error(error), cx),
                None if preview.replaces => note(Tone::Warning, (texts.replaces)(&display_name(&preview.result)), cx),
                None => muted((texts.becomes)(&display_name(&preview.result)), cx),
            },
            _ => muted(texts.checking, cx),
        };
        let remove = cx.listener({
            let path = path.clone();
            move |this, _, _, cx| this.remove(&path, cx)
        });
        let label = (texts.remove_file)(&name);
        h_flex()
            .items_start()
            .px_4()
            .py_3()
            .gap_4()
            .child(v_flex().flex_1().min_w_0().gap_1().child(mono(("file", index), name, cx)).child(state))
            .child(remove_button(("remove", index), label, self.is_locked(cx), remove))
    }
}

impl Render for FileList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use gpui_kit::component::ActiveTheme as _;
        let border = cx.theme().border;
        let rows = self
            .paths
            .iter()
            .enumerate()
            .map(|(index, path)| div().when(index > 0, |this| this.border_t_1().border_color(border)).child(self.row(index, path, cx)));
        let list =
            v_flex().id("list").size_full().overflow_y_scroll().track_scroll(&self.scroll).px_6().py_4().child(card(cx).children(rows));
        super::scrolled(list, &self.scroll)
    }
}
