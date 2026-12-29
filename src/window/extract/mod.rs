//! The page that extracts games.

mod view;

use super::list::put_back;
use super::parts::Space;
use super::pick::{self, Wanted, pick};
use super::session::{Origin, Session, SessionEvent};
use crate::cards::{Card, cards};
use crate::engine::error::{Error, Result};
use crate::engine::extract::{Extract, Parts};
use crate::engine::input::{ALL_FILES, files_of};
use crate::engine::job::Work;
use crate::engine::paths::{display_name, without_repetition};
use crate::engine::scan::{Found, Offer, Scan, scan};
use gpui_kit::{App, AppContext as _, Context, Entity, Image, ImageFormat, ScrollHandle, Task, Window};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

/// Shorter waits don't need a sign that something is going on.
const PATIENCE: Duration = Duration::from_millis(200);

struct File {
    path: PathBuf,
    name: String,
    state: State,
    _scan: Task<()>,
}

enum State {
    Reading,
    Read(Scan),
    Failed(Error),
}

pub struct ExtractPage {
    session: Entity<Session>,
    files: Vec<File>,
    cards: Vec<(Card, Option<Arc<Image>>)>,
    offer: Offer,
    parts: Parts,
    space: Space,
    /// Reading takes longer than one would wait without noticing.
    is_slow: bool,
    scroll: ScrollHandle,
    adding: Task<()>,
    /// Files that were dropped and aren't on the page yet.
    is_adding: bool,
    /// Keys or the language changed while the files were locked.
    has_to_scan: bool,
    patience: Option<Task<()>>,
    asking_disk: Task<()>,
}

impl ExtractPage {
    pub fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&session, |this, _, event: &SessionEvent, cx| match event {
            SessionEvent::KeysChanged | SessionEvent::LanguageChanged => this.scan_all(cx),
            SessionEvent::JobEnded(_) => {
                this.ask_disk(cx);
                if std::mem::take(&mut this.has_to_scan) {
                    this.scan_all(cx);
                }
            }
            _ => {}
        })
        .detach();
        let mut this = Self {
            session,
            files: Vec::new(),
            cards: Vec::new(),
            offer: Offer::of(&[]),
            parts: Parts::ALL,
            space: Space::default(),
            is_slow: false,
            scroll: ScrollHandle::new(),
            adding: Task::ready(()),
            is_adding: false,
            has_to_scan: false,
            patience: None,
            asking_disk: Task::ready(()),
        };
        this.ask_disk(cx);
        this
    }

    #[cfg(test)]
    pub fn paths(&self) -> Vec<PathBuf> {
        self.files.iter().map(|file| file.path.clone()).collect()
    }

    #[cfg(test)]
    pub fn failures(&self) -> usize {
        self.files.iter().filter(|file| matches!(file.state, State::Failed(_))).count()
    }

    fn is_locked(&self, cx: &Context<Self>) -> bool {
        self.session.read(cx).is_working_for(Origin::Extract)
    }

    pub fn add(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        if self.is_locked(cx) {
            return;
        }
        // Whether two paths are the same file, only the disk knows. What was dropped before is still coming.
        let before = std::mem::replace(&mut self.adding, Task::ready(()));
        self.is_adding = true;
        self.start_patience(cx);
        self.adding = cx.spawn(async move |this, cx| {
            before.await;
            let known = this.update(cx, |this, _| this.files.iter().map(|file| file.path.clone()).collect::<Vec<_>>());
            let known = known.unwrap_or_default();
            let sort_out = async move {
                let all = [known.clone(), files_of(paths)].concat();
                without_repetition(&all).split_off(known.len())
            };
            let fresh = cx.background_spawn(sort_out).await;
            let _ = this.update(cx, |this, cx| {
                this.is_adding = false;
                for path in fresh {
                    if !this.is_locked(cx) {
                        let file = this.file(path, cx);
                        this.files.push(file);
                    }
                }
                this.files_changed(cx);
            });
        });
    }

    /// A file that is being read from now on.
    fn file(&self, path: PathBuf, cx: &mut Context<Self>) -> File {
        let session = self.session.read(cx);
        if session.are_keys_being_read() {
            // `scan_all` comes back to it when they are there.
            return File { name: display_name(&path), path, state: State::Reading, _scan: Task::ready(()) };
        }
        let keys = session.key_set();
        let languages = session.settings.language.of_games();
        let scan = cx.background_spawn({
            let path = path.clone();
            async move { scan(&path, keys.as_ref().map(Arc::as_ref), languages) }
        });
        let task = cx.spawn({
            let path = path.clone();
            async move |this, cx| {
                let result: Result<Scan> = scan.await;
                let _ = this.update(cx, |this, cx| {
                    if let Some(file) = this.files.iter_mut().find(|file| file.path == path) {
                        file.state = result.map_or_else(State::Failed, State::Read);
                        this.files_changed(cx);
                    }
                });
            }
        });
        File { name: display_name(&path), path, state: State::Reading, _scan: task }
    }

    /// With other keys or another language, everything may look different.
    fn scan_all(&mut self, cx: &mut Context<Self>) {
        if self.is_locked(cx) {
            self.has_to_scan = true;
            return;
        }
        if self.session.read(cx).are_keys_being_read() {
            return;
        }
        let paths: Vec<PathBuf> = self.files.drain(..).map(|file| file.path).collect();
        self.files = paths.into_iter().map(|path| self.file(path, cx)).collect();
        self.files_changed(cx);
    }

    /// Takes files off the page at once and offers the way back, instead of asking first.
    fn take_off(&mut self, goes: impl Fn(usize) -> bool, cx: &mut Context<Self>) {
        if self.is_locked(cx) {
            return;
        }
        let (gone, left): (Vec<_>, Vec<_>) = self.files.drain(..).enumerate().partition(|(index, _)| goes(*index));
        self.files = left.into_iter().map(|(_, file)| file).collect();
        self.files_changed(cx);
        let gone: Vec<(usize, PathBuf)> = gone.into_iter().map(|(index, file)| (index, file.path)).collect();
        let this = cx.weak_entity();
        self.session.update(cx, |session, cx| {
            let text = (session.texts().files_removed)(gone.len());
            let undo = move |cx: &mut App| {
                let _ = this.update(cx, |this, cx| this.take_back(&gone, cx));
            };
            session.say(text, Some(Origin::Extract), undo, cx);
        });
    }

    /// They are read again, because the keys may be others by now.
    fn take_back(&mut self, gone: &[(usize, PathBuf)], cx: &mut Context<Self>) {
        let gone: Vec<_> = gone.iter().map(|(index, path)| (*index, self.file(path.clone(), cx))).collect();
        put_back(&mut self.files, gone, |one, other| one.path == other.path);
        self.files_changed(cx);
    }

    fn titles(&self) -> Vec<(usize, &Found)> {
        let titles = self.files.iter().enumerate().filter_map(|(index, file)| match &file.state {
            State::Read(Scan::Titles(titles, _)) => Some(titles.iter().map(move |title| (index, title))),
            _ => None,
        });
        titles.flatten().collect()
    }

    fn is_reading(&self) -> bool {
        self.is_adding || self.files.iter().any(|file| matches!(file.state, State::Reading))
    }

    fn nx_size(&self) -> u64 {
        let sizes = self.files.iter().map(|file| match file.state {
            State::Read(Scan::Nx { size }) => size,
            _ => 0,
        });
        sizes.sum()
    }

    fn has_nx(&self) -> bool {
        self.files.iter().any(|file| matches!(file.state, State::Read(Scan::Nx { .. })))
    }

    fn files_changed(&mut self, cx: &mut Context<Self>) {
        let titles = self.titles();
        let cards = cards(&titles).into_iter().map(|card| {
            let icon = card.icon.as_deref().map(image);
            (card, icon)
        });
        let (cards, offer) = (cards.collect(), Offer::of(&titles.iter().map(|(_, title)| *title).collect::<Vec<_>>()));
        (self.cards, self.offer) = (cards, offer);
        self.update_needed_space();
        if !self.is_reading() {
            self.is_slow = false;
            self.patience = None;
        } else {
            self.start_patience(cx);
        }
        cx.notify();
    }

    /// Counts from the first file. Others that come later or are finished don't start it anew.
    fn start_patience(&mut self, cx: &mut Context<Self>) {
        if self.is_slow || self.patience.is_some() {
            return;
        }
        self.patience = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PATIENCE).await;
            let _ = this.update(cx, |this, cx| {
                this.is_slow = this.is_reading();
                this.patience = None;
                cx.notify();
            });
        }));
    }

    fn update_needed_space(&mut self) {
        let needed = self.offer.size(self.parts) + self.nx_size();
        self.space.needed = Some(needed).filter(|needed| *needed > 0);
    }

    pub fn ask_disk(&mut self, cx: &mut Context<Self>) {
        let free = pick::free_space(self.session.read(cx).settings.folders.extracted.clone(), cx);
        self.asking_disk = cx.spawn(async move |this, cx| {
            let free = free.await;
            let _ = this.update(cx, |this, cx| {
                this.space.free = free;
                cx.notify();
            });
        });
    }

    fn set_parts(&mut self, change: impl FnOnce(&mut Parts), cx: &mut Context<Self>) {
        change(&mut self.parts);
        self.update_needed_space();
        cx.notify();
    }

    pub fn choose_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_locked(cx) {
            return;
        }
        let filter = self.session.read(cx).texts().filter_packages;
        pick(Wanted::Files { filter, endings: &ALL_FILES }, None, window, cx, Self::add);
    }

    fn choose_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let folder = self.session.read(cx).settings.folders.extracted.clone();
        pick(Wanted::Folder, Some(&folder), window, cx, |this, mut chosen, cx| {
            let folder = chosen.remove(0);
            this.session.update(cx, |session, cx| session.change(|settings| settings.folders.extracted = folder, cx));
            this.ask_disk(cx);
        });
    }

    /// The chosen parts, without those that can't be had.
    fn possible_parts(&self) -> Parts {
        Parts {
            exefs: self.parts.exefs && self.offer.exefs.is_ok(),
            romfs: self.parts.romfs && self.offer.romfs.is_ok(),
            control: self.parts.control && self.offer.control.is_ok(),
            dlc: self.parts.dlc && self.offer.dlc.is_ok(),
        }
    }

    fn has_work(&self) -> bool {
        let Parts { exefs, romfs, control, dlc } = self.possible_parts();
        exefs || romfs || control || dlc || self.has_nx()
    }

    fn can_start(&self, cx: &Context<Self>) -> bool {
        self.has_work() && !self.is_reading() && !self.space.is_too_small() && self.session.read(cx).may_start()
    }

    /// Why the start button can't be pressed, if the page doesn't say it anyway.
    fn obstacle(&self, cx: &Context<Self>) -> Option<&'static str> {
        let session = self.session.read(cx);
        let texts = session.texts();
        if !session.may_start() {
            Some(texts.busy)
        } else if self.is_reading() || self.has_work() {
            None
        } else {
            let Offer { exefs, romfs, control, dlc } = &self.offer;
            let has_choice = [exefs, romfs, control, dlc].iter().any(|offer| offer.is_ok());
            Some(if has_choice { texts.choose_a_part } else { texts.nothing_usable })
        }
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        if !self.can_start(cx) {
            return;
        }
        let readable = self.files.iter().filter(|file| matches!(file.state, State::Read(_)));
        let files = readable.map(|file| file.path.clone()).collect();
        let parts = self.possible_parts();
        self.session.update(cx, |session, cx| {
            let folder = session.settings.folders.extracted.clone();
            let labels = session.texts().info_labels;
            let languages = session.settings.language.of_games();
            let work = Extract { files, folder: folder.clone(), parts, labels, languages };
            session.start(Origin::Extract, folder, Work::Extract(work), cx);
        });
    }
}

/// The card has checked that it is one of these.
fn image(bytes: &[u8]) -> Arc<Image> {
    let format = if bytes.starts_with(b"\x89PNG") { ImageFormat::Png } else { ImageFormat::Jpeg };
    Arc::new(Image::from_bytes(format, bytes.to_vec()))
}
