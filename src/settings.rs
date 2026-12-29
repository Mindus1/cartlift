//! What the app remembers. It never stops the app when something is wrong with it.

use crate::engine::job::KeyFiles;
use crate::engine::keys::find_key_files;
use crate::engine::output::NewFile;
use crate::system;
use crate::texts::Language;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

/// Whether things move.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Motion {
    #[default]
    System,
    On,
    Off,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Folders {
    pub extracted: PathBuf,
    pub converted: PathBuf,
    pub patched: PathBuf,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Updates {
    /// Looks for them once a day without being asked.
    pub automatic: bool,
    /// When that was answered last, in seconds since 1970.
    pub checked: u64,
    /// The newest version that is known, which may be older than this one.
    pub newest: Option<String>,
}

impl Default for Updates {
    fn default() -> Self {
        Self { automatic: true, checked: 0, newest: None }
    }
}

/// Fields that a file lacks get their default, so that older files stay useful.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub prod_keys: Option<PathBuf>,
    pub title_keys: Option<PathBuf>,
    pub language: Language,
    pub appearance: Appearance,
    pub motion: Motion,
    pub folders: Folders,
    pub updates: Updates,
}

impl Default for Settings {
    fn default() -> Self {
        Self::first(None)
    }
}

impl Settings {
    /// Those of the first start.
    fn first(keys: Option<(PathBuf, Option<PathBuf>)>) -> Self {
        let results = system::results_folder().join("Cartlift");
        let folder = |name| results.join(name);
        let (prod_keys, title_keys) = keys.map_or((None, None), |(prod, title)| (Some(prod), title));
        Self {
            prod_keys,
            title_keys,
            language: Language::from_tag(&system::language()),
            appearance: Appearance::System,
            motion: Motion::System,
            folders: Folders { extracted: folder("Extracted"), converted: folder("Converted"), patched: folder("Patched") },
            updates: Updates::default(),
        }
    }

    pub fn key_files(&self) -> Option<KeyFiles> {
        Some(KeyFiles { prod: self.prod_keys.clone()?, title: self.title_keys.clone() })
    }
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
        Self::at(system::settings_folder().join("settings.json"))
    }

    pub fn at(path: PathBuf) -> Self {
        Self { path, newest: Arc::default(), writing: Arc::default() }
    }

    /// Without a file that can be read this is the first start, which looks for keys.
    pub fn load(&self) -> Settings {
        let read = std::fs::read(&self.path).ok().and_then(|text| serde_json::from_slice(&text).ok());
        let settings: Settings = read.unwrap_or_else(|| Settings::first(find_key_files()));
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
        assert!(settings.folders.patched.ends_with(Path::new("Cartlift").join("Patched")) && settings.folders.patched.is_absolute());
        settings.language = Language::Japanese;
        settings.appearance = Appearance::Dark;
        settings.motion = Motion::Off;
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
        assert!(settings.updates.automatic, "a file of 0.1.1 says nothing about updates");
        assert_eq!(settings.motion, Motion::System, "nor one of 0.1.3 about motion");
    }
}
