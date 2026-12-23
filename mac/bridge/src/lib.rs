//! The engine, the settings and the texts of Cartlift as the Mac app needs them. Wherever there is data in a
//! text, it hands over the finished sentence.

mod games;
mod jobs;
mod labels;
#[cfg(test)]
mod tests;

pub use games::{GameCard, GameRow, Games, OtherFile, PartOffer, Parts, ScannedFile};
pub use jobs::{FileEnd, JobEnd, JobProgress, RunningJob};
pub use labels::Labels;

use cartlift::engine::convert::{Convert, Preview, Target as EngineTarget};
use cartlift::engine::error::Error;
use cartlift::engine::extract::Extract;
use cartlift::engine::firmware::{FIRMWARES, Firmware};
use cartlift::engine::job::{Job, Work};
use cartlift::engine::keys::KeySet;
use cartlift::engine::lower::Lower;
use cartlift::engine::output::free_space;
use cartlift::engine::paths::{display_name, without_repetition};
use cartlift::settings::{Settings, Store};
use cartlift::texts::{Language, Texts};
use std::io::ErrorKind;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

uniffi::setup_scaffolding!();

#[derive(uniffi::Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Extract,
    Convert,
    Firmware,
}

/// What a sentence means, for its color and sign.
#[derive(uniffi::Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Neutral,
    Good,
    Warning,
    Bad,
}

#[derive(uniffi::Record, Clone, PartialEq, Eq, Debug)]
pub struct Note {
    pub tone: Tone,
    pub text: String,
}

impl Note {
    fn new(tone: Tone, text: impl Into<String>) -> Self {
        Self { tone, text: text.into() }
    }

    /// Why a file can't be used. Missing keys are already explained above the files.
    fn about_file(error: &Error, texts: &Texts) -> Self {
        Self::new(if matches!(error, Error::NoKeys) { Tone::Neutral } else { Tone::Bad }, texts.error(error))
    }
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct KeyFile {
    pub path: Option<String>,
    pub note: Note,
}

#[derive(uniffi::Record, Clone, PartialEq, Eq, Debug)]
pub struct FirmwareChoice {
    pub generation: u8,
    pub name: String,
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct KeyState {
    pub prod: KeyFile,
    pub title: KeyFile,
    /// Why packages can't be opened, if they can't.
    pub trouble: Option<String>,
    /// Those whose keys are there, newest first.
    pub firmwares: Vec<FirmwareChoice>,
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct Space {
    pub note: Option<Note>,
    pub is_too_small: bool,
}

#[derive(uniffi::Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Nsp,
    Nsz,
    Nup,
    Nx,
}

/// Files that each become one result.
#[derive(uniffi::Enum, Clone, Debug)]
pub enum FileWork {
    Convert { files: Vec<String>, target: Target, level: u8 },
    Firmware { files: Vec<String>, generation: u8, lowers_required_version: bool },
}

/// What will become of a file.
#[derive(uniffi::Record, Clone, Debug)]
pub struct FileState {
    pub path: String,
    pub name: String,
    pub note: Note,
    /// After a job: that the next start replaces its result.
    pub again: Option<String>,
    pub fits: bool,
}

/// Everything behind the window. Each method may wait for a disk, except `labels`.
#[derive(uniffi::Object)]
pub struct Core {
    store: Store,
    settings: Mutex<Settings>,
    keys: Mutex<Option<Arc<KeySet>>>,
    language: Language,
}

#[uniffi::export]
impl Core {
    /// `settings_file` is only for tests. `language` is a tag, as macOS chose it for the app.
    #[uniffi::constructor]
    pub fn new(settings_file: Option<String>, language: String) -> Arc<Self> {
        let store = settings_file.map_or_else(Store::in_app_data, |file| Store::at(file.into()));
        let settings = store.load();
        Arc::new(Self { store, settings: Mutex::new(settings), keys: Mutex::default(), language: Language::from_tag(&language) })
    }

    pub fn labels(&self) -> Labels {
        self.texts().into()
    }

    /// Reads the key files again.
    pub fn read_keys(&self) -> KeyState {
        let settings = self.settings().clone();
        let loaded = settings.key_files().map(|files| KeySet::load(&files.prod, files.title.as_deref()).map(Arc::new));
        // A slow drive may have answered after the user has chosen another file.
        if self.settings().key_files() == settings.key_files() {
            *lock(&self.keys) = loaded.as_ref().and_then(|keys| keys.as_ref().ok().cloned());
        }
        let texts = self.texts();
        let path = |path: &Option<PathBuf>| path.as_ref().map(|path| path.display().to_string());
        let trouble = match &loaded {
            None => Some(texts.no_keys_text.to_owned()),
            Some(Err(error)) => Some(key_trouble(error, texts)),
            Some(Ok(_)) => None,
        };
        let keys = loaded.and_then(Result::ok);
        let prod = match (&trouble, keys.as_ref().and_then(|keys| keys.newest_firmware())) {
            (Some(trouble), _) if settings.prod_keys.is_none() => Note::new(Tone::Neutral, trouble),
            (Some(trouble), _) => Note::new(Tone::Bad, trouble),
            (None, Some(firmware)) => Note::new(Tone::Good, (texts.keys_up_to)(&firmware.to_string())),
            (None, None) => Note::new(Tone::Bad, texts.keys_useless),
        };
        let title = match (&settings.title_keys, &keys) {
            (Some(_), Some(keys)) if keys.is_title_file_gone => Note::new(Tone::Warning, texts.file_gone),
            (Some(_), Some(keys)) if keys.title_key_count() == 0 => Note::new(Tone::Warning, texts.keys_useless),
            (Some(_), Some(keys)) => Note::new(Tone::Good, (texts.title_key_count)(keys.title_key_count())),
            _ => Note::new(Tone::Neutral, texts.title_keys_optional),
        };
        let has_keys = |firmware: &Firmware| keys.as_ref().is_some_and(|keys| keys.has_generation(firmware.generation));
        let firmwares = FIRMWARES.into_iter().rev().filter(has_keys);
        KeyState {
            prod: KeyFile { path: path(&settings.prod_keys), note: prod },
            title: KeyFile { path: path(&settings.title_keys), note: title },
            trouble,
            firmwares: firmwares.map(|firmware| FirmwareChoice { generation: firmware.generation, name: firmware.to_string() }).collect(),
        }
    }

    pub fn set_keys(&self, prod: Option<String>, title: Option<String>) -> KeyState {
        self.change(|settings| (settings.prod_keys, settings.title_keys) = (prod.map(Into::into), title.map(Into::into)));
        self.read_keys()
    }

    /// Where results of a page go.
    pub fn folder(&self, page: Page) -> String {
        folder_of(&mut self.settings(), page).display().to_string()
    }

    pub fn set_folder(&self, page: Page, folder: String) {
        self.change(|settings| *folder_of(settings, page) = folder.into());
    }

    pub fn space(&self, page: Page, needed: Option<u64>) -> Space {
        let folder = folder_of(&mut self.settings(), page).clone();
        let free = free_space(&folder);
        let is_too_small = matches!((needed, free), (Some(needed), Some(free)) if needed > free);
        let tone = if is_too_small { Tone::Warning } else { Tone::Neutral };
        Space { note: self.texts().space_line(needed, free).map(|text| Note::new(tone, text)), is_too_small }
    }

    /// Those of `added` that aren't known yet. With `opens_folders` a folder stands for the game files in it.
    pub fn new_files(&self, known: Vec<String>, added: Vec<String>, opens_folders: bool) -> Vec<String> {
        let (known, added) = (paths(known), paths(added));
        let added = if opens_folders { cartlift::engine::input::files_of(added) } else { added };
        let count = known.len();
        // Two that were known may be the same file by now, so what is known is counted by what is left of it.
        let left = without_repetition(&known).len().min(count);
        without_repetition(&[known, added].concat()).split_off(left).into_iter().map(|path| path.display().to_string()).collect()
    }

    /// Reads what is in a file. Takes a while for large ones.
    pub fn scan(&self, path: String) -> Arc<ScannedFile> {
        let keys = lock(&self.keys).clone();
        Arc::new(ScannedFile::read(path.into(), keys.as_deref(), self.language))
    }

    /// What there is in all files together.
    pub fn games(&self, files: Vec<Arc<ScannedFile>>, parts: Parts) -> Games {
        Games::of(&files, parts, self.texts())
    }

    pub fn preview(&self, work: FileWork) -> Vec<FileState> {
        let texts = self.texts();
        let work = self.work(work);
        let look = || match &work {
            Work::Convert(convert) => convert.preview(),
            Work::Lower(lower) => lower.preview(),
            Work::Extract(_) => Vec::new(),
        };
        // A bug in reading a broken file must not end the app. Without an answer nothing can be started.
        let previews = catch_unwind(AssertUnwindSafe(look)).unwrap_or_default();
        previews.iter().map(|preview| state_of(preview, texts)).collect()
    }

    pub fn start_extract(&self, files: Vec<Arc<ScannedFile>>, parts: Parts) -> Arc<RunningJob> {
        let texts = self.texts();
        let parts = Games::possible_parts(&files, parts);
        let folder = self.settings().folders.extracted.clone();
        let files = files.iter().filter(|file| file.is_readable()).map(|file| file.path.clone()).collect();
        let work = Extract { files, folder: folder.clone(), parts, labels: texts.info_labels, languages: self.language.of_games() };
        self.start(Work::Extract(work), folder, Vec::new())
    }

    pub fn start_files(&self, work: FileWork) -> Arc<RunningJob> {
        let work = self.work(work);
        let (folder, results) = match &work {
            Work::Convert(convert) => (convert.folder.clone(), convert.results()),
            Work::Lower(lower) => (lower.folder.clone(), lower.results()),
            Work::Extract(extract) => (extract.folder.clone(), Vec::new()),
        };
        self.start(work, folder, results)
    }
}

impl Core {
    fn texts(&self) -> &'static Texts {
        self.language.texts()
    }

    fn settings(&self) -> MutexGuard<'_, Settings> {
        lock(&self.settings)
    }

    fn change(&self, change: impl FnOnce(&mut Settings)) {
        let mut settings = self.settings();
        change(&mut settings);
        self.store.keep(settings.clone());
        drop(settings);
        self.store.write();
    }

    fn work(&self, work: FileWork) -> Work {
        let folders = self.settings().folders.clone();
        match work {
            FileWork::Convert { files, target, level } => {
                let target = match target {
                    Target::Nsp => EngineTarget::Nsp,
                    Target::Nsz => EngineTarget::Nsz { level: i32::from(level.clamp(1, 22)) },
                    Target::Nup => EngineTarget::Nup,
                    Target::Nx => EngineTarget::Nx,
                };
                Work::Convert(Convert { inputs: paths(files), folder: folders.converted, target })
            }
            FileWork::Firmware { files, generation, lowers_required_version } => Work::Lower(Lower {
                files: paths(files),
                folder: folders.patched,
                firmware: Firmware::of_generation(generation).unwrap_or(FIRMWARES[0]),
                lower_required_version: lowers_required_version,
            }),
        }
    }

    fn start(&self, work: Work, folder: PathBuf, results: Vec<(PathBuf, PathBuf)>) -> Arc<RunningJob> {
        let is_extracting = matches!(work, Work::Extract(_));
        let job = Job { keys: self.settings().key_files(), work };
        RunningJob::start(job, folder, results, is_extracting, self.texts())
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn paths(texts: Vec<String>) -> Vec<PathBuf> {
    texts.into_iter().map(PathBuf::from).collect()
}

fn folder_of(settings: &mut Settings, page: Page) -> &mut PathBuf {
    match page {
        Page::Extract => &mut settings.folders.extracted,
        Page::Convert => &mut settings.folders.converted,
        Page::Firmware => &mut settings.folders.patched,
    }
}

fn state_of(preview: &Preview, texts: &Texts) -> FileState {
    let result = display_name(&preview.result);
    let note = match &preview.trouble {
        Some(error) => Note::about_file(error, texts),
        None if preview.replaces => Note::new(Tone::Warning, (texts.replaces)(&result)),
        None => Note::new(Tone::Neutral, (texts.becomes)(&result)),
    };
    FileState {
        path: preview.input.display().to_string(),
        name: display_name(&preview.input),
        again: preview.replaces.then(|| (texts.replaces_again)(&result)),
        note,
        fits: preview.trouble.is_none(),
    }
}

/// About a key file, so it doesn't have to be named.
fn key_trouble(error: &Error, texts: &Texts) -> String {
    match error {
        Error::Io(error) if error.kind() == ErrorKind::NotFound => texts.file_gone.into(),
        error => texts.error(error),
    }
}
