//! What the app remembers. It never stops the app when something is wrong with it.

use crate::engine::job::KeyFiles;
use crate::engine::keys::find_key_files;
use crate::engine::output::NewFile;
use crate::texts::Language;
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::io::Write;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::UI::Shell::{FOLDERID_Documents, SHGetKnownFolderPath};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Folders {
    pub extracted: PathBuf,
    pub converted: PathBuf,
    pub patched: PathBuf,
}

/// Fields that a file lacks get their default, so that older files stay useful.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub prod_keys: Option<PathBuf>,
    pub title_keys: Option<PathBuf>,
    pub language: Language,
    pub appearance: Appearance,
    pub folders: Folders,
}

impl Default for Settings {
    fn default() -> Self {
        Self::with_documents(&documents_folder(), None, windows_language())
    }
}

impl Settings {
    fn with_documents(documents: &Path, keys: Option<(PathBuf, Option<PathBuf>)>, language: Language) -> Self {
        let folder = |name| documents.join("Cartlift").join(name);
        let (prod_keys, title_keys) = keys.map_or((None, None), |(prod, title)| (Some(prod), title));
        Self {
            prod_keys,
            title_keys,
            language,
            appearance: Appearance::System,
            folders: Folders { extracted: folder("Extracted"), converted: folder("Converted"), patched: folder("Patched") },
        }
    }

    pub fn key_files(&self) -> Option<KeyFiles> {
        Some(KeyFiles { prod: self.prod_keys.clone()?, title: self.title_keys.clone() })
    }
}

/// Where Windows keeps documents, which the user may have moved.
fn documents_folder() -> PathBuf {
    let mut raw = std::ptr::null_mut();
    // SAFETY: Windows gives a string that ends in a zero, or nothing. It has to be freed in both cases.
    let found = unsafe {
        let result = SHGetKnownFolderPath(&FOLDERID_Documents, 0, std::ptr::null_mut(), &mut raw);
        let length = if result == 0 { (0..).take_while(|i| *raw.add(*i) != 0).count() } else { 0 };
        let path = (length > 0).then(|| OsString::from_wide(std::slice::from_raw_parts(raw, length)));
        CoTaskMemFree(raw.cast());
        path
    };
    found.map(PathBuf::from).unwrap_or_else(|| std::env::home_dir().unwrap_or_default().join("Documents"))
}

/// The language of Windows itself, not the one of its dates and numbers.
fn windows_language() -> Language {
    let mut names = [0u16; 512];
    let (mut count, mut length) = (0, names.len() as u32);
    // SAFETY: the buffer is as long as it says. Without success it stays zero.
    unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, names.as_mut_ptr(), &mut length) };
    let first = names.split(|unit| *unit == 0).next().unwrap_or_default();
    Language::from_tag(&String::from_utf16_lossy(first))
}

/// The settings on the disk. The newest ones win, however many threads are writing.
#[derive(Clone)]
pub struct Store {
    path: PathBuf,
    newest: Arc<Mutex<Settings>>,
    /// Whoever writes has it, so that the last one writes the newest.
    writing: Arc<Mutex<()>>,
}

impl Store {
    pub fn in_app_data() -> Self {
        let folder = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default();
        Self::at(folder.join("Cartlift").join("settings.json"))
    }

    pub fn at(path: PathBuf) -> Self {
        Self { path, newest: Arc::default(), writing: Arc::default() }
    }

    /// Without a file that can be read this is the first start, which looks for keys.
    pub fn load(&self) -> Settings {
        let read = std::fs::read(&self.path).ok().and_then(|text| serde_json::from_slice(&text).ok());
        let settings: Settings =
            read.unwrap_or_else(|| Settings::with_documents(&documents_folder(), find_key_files(), windows_language()));
        self.keep(settings.clone());
        settings
    }

    /// What the next `write` writes.
    pub fn keep(&self, settings: Settings) {
        *self.newest.lock().unwrap_or_else(PoisonError::into_inner) = settings;
    }

    /// Takes as long as the disk does. If it fails, the settings are simply not remembered.
    pub fn write(&self) {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        // The window changes this and must not wait for the disk.
        let newest = self.newest.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let write = || -> crate::engine::error::Result<()> {
            std::fs::create_dir_all(self.path.parent().unwrap_or(Path::new("")))?;
            let mut file = NewFile::create(&self.path)?;
            let text = serde_json::to_vec_pretty(&newest).map_err(std::io::Error::from)?;
            file.write_all(&text)?;
            file.finish()
        };
        let _ = write();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fixture;

    #[test]
    fn settings_come_back() {
        let folder = fixture::folder("settings");
        let store = Store::at(folder.join("Cartlift/settings.json"));
        let mut settings = store.load();
        assert!(settings.folders.patched.ends_with(r"Cartlift\Patched") && settings.folders.patched.is_absolute());
        settings.language = Language::Japanese;
        settings.appearance = Appearance::Dark;
        settings.prod_keys = Some("D:/keys/prod.keys".into());
        store.keep(settings.clone());
        store.write();
        assert_eq!(Store::at(folder.join("Cartlift/settings.json")).load(), settings);
        assert_eq!(folder.names(), ["Cartlift/settings.json"]);
    }

    #[test]
    fn broken_or_incomplete_files_mean_defaults() {
        let folder = fixture::folder("broken-settings");
        let path = folder.write("settings.json", "{ this is not json");
        assert_eq!(Store::at(path.clone()).load().appearance, Appearance::System);
        std::fs::write(&path, r#"{"appearance":"dark","unknown":1}"#).unwrap();
        let settings = Store::at(path).load();
        assert_eq!((settings.appearance, settings.prod_keys), (Appearance::Dark, None));
    }
}
