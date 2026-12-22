//! The keys of the user's console. Values never leave this module except into a cipher.

use super::crypto::{self, Key};
use super::error::{Error, Result};
use super::firmware::{FIRMWARES, Firmware};
use libhac::nca::KeyAreaKeyIndex;
use libhac::{KeyGeneration, RightsId};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Title keys as tickets and `title.keys` have them: still encrypted.
pub type TitleKeys = HashMap<RightsId, Key>;

/// No key file comes close to this. It keeps a wrongly chosen game out of memory.
const LARGEST_KEY_FILE: u64 = 64 << 20;

/// Begins the name of a missing title key. The rights ID follows.
pub const TITLE_KEY: &str = "title key ";

pub struct KeySet {
    pub(super) console: libhac::Keys,
    titles: TitleKeys,
    /// The chosen `title.keys` isn't there any more.
    pub is_title_file_gone: bool,
}

impl KeySet {
    /// A `title.keys` that isn't there is as good as none.
    pub fn load(prod_keys: &Path, title_keys: Option<&Path>) -> Result<Self> {
        if std::fs::metadata(prod_keys)?.len() > LARGEST_KEY_FILE {
            return Err(Error::BadKeyFile);
        }
        let console = libhac::Keys::load(prod_keys).map_err(|error| match error {
            libhac::Error::ReadKeys { source, .. } if source.kind() != std::io::ErrorKind::InvalidData => source.into(),
            _ => Error::BadKeyFile,
        })?;
        let titles = title_keys.map(read_title_keys).unwrap_or_default();
        Ok(Self { console, titles, is_title_file_gone: title_keys.is_some_and(|path| !path.exists()) })
    }

    pub fn title_key_count(&self) -> usize {
        self.titles.len()
    }

    /// The newest firmware whose games these keys can open.
    pub fn newest_firmware(&self) -> Option<Firmware> {
        FIRMWARES.into_iter().rev().find(|f| self.has_generation(f.generation))
    }

    pub fn has_generation(&self, generation: u8) -> bool {
        self.key_area_key(generation, 0).is_ok()
    }

    pub fn key_area_key(&self, generation: u8, index: u8) -> Result<&Key> {
        let revision = KeyGeneration(generation).master_key_revision();
        self.console.key_area_key(revision, KeyAreaKeyIndex(index)).ok_or_else(|| {
            let kind = ["application", "ocean", "system"].get(usize::from(index)).unwrap_or(&"unknown");
            Error::MissingKey(format!("key_area_key_{kind}_{revision:02x}"))
        })
    }

    /// Decrypts the title key for `rights`. Keys that came with the package go first.
    pub fn title_key(&self, rights: &RightsId, generation: u8, of_package: &TitleKeys) -> Result<Key> {
        let sealed =
            of_package.get(rights).or_else(|| self.titles.get(rights)).ok_or_else(|| Error::MissingKey(format!("{TITLE_KEY}{rights}")))?;
        let revision = KeyGeneration(generation).master_key_revision();
        let kek = self.console.titlekek(revision).ok_or_else(|| Error::MissingKey(format!("titlekek_{revision:02x}")))?;
        Ok(crypto::decrypt_block(kek, sealed))
    }
}

fn read_title_keys(path: &Path) -> TitleKeys {
    let small = std::fs::metadata(path).is_ok_and(|meta| meta.len() <= LARGEST_KEY_FILE);
    let text = small.then(|| std::fs::read(path).ok()).flatten().unwrap_or_default();
    String::from_utf8_lossy(&text)
        .trim_start_matches('\u{feff}')
        .lines()
        .filter_map(|line| {
            let (rights, key) = line.split_once('=')?;
            Some((RightsId(from_hex(rights.trim())?), from_hex(key.trim())?))
        })
        .collect()
}

pub fn from_hex<const N: usize>(text: &str) -> Option<[u8; N]> {
    let digits = text.as_bytes();
    if digits.len() != N * 2 || !digits.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let mut out = [0; N];
    for (byte, pair) in out.iter_mut().zip(text.as_bytes().chunks(2)) {
        *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(out)
}

pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Looks for `prod.keys` where it usually is and takes the `title.keys` beside it.
pub fn find_key_files() -> Option<(PathBuf, Option<PathBuf>)> {
    let beside_exe = std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.to_path_buf()));
    let in_profile = std::env::var_os("USERPROFILE").map(|home| Path::new(&home).join(".switch"));
    let in_app_data = std::env::var_os("APPDATA").map(|data| Path::new(&data).join("eden").join("keys"));
    [beside_exe, in_profile, in_app_data].into_iter().flatten().find_map(|folder| key_files_in(&folder))
}

fn key_files_in(folder: &Path) -> Option<(PathBuf, Option<PathBuf>)> {
    let existing = |name: &str| Some(folder.join(name)).filter(|path| path.is_file());
    Some((existing("prod.keys")?, existing("title.keys")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fixture;

    #[test]
    fn missing_keys_are_named() {
        let keys = fixture::keys();
        let named = |result: Result<Key>| match result {
            Err(Error::MissingKey(name)) => name,
            _ => panic!("the key should be missing"),
        };
        assert_eq!(named(keys.key_area_key(0x20, 0).copied()), "key_area_key_application_1f");
        assert_eq!(named(keys.title_key(&RightsId([0xAB; 16]), 5, &TitleKeys::new())), "title key ABABABABABABABABABABABABABABABAB");
        let titles = TitleKeys::from([(RightsId([1; 16]), [2; 16])]);
        assert_eq!(named(keys.title_key(&RightsId([1; 16]), 0x20, &titles)), "titlekek_1f");
    }

    #[test]
    fn title_keys_skip_what_they_cannot_read() {
        let folder = fixture::folder("title-keys");
        let path = folder.join("title.keys");
        let good = format!("{} = {}\r\n", "0a".repeat(16), "0b".repeat(16));
        std::fs::write(&path, format!("\u{feff}{good}nonsense\n12 = 34\n{} = é\n", "0c".repeat(16))).unwrap();
        assert_eq!(read_title_keys(&path), TitleKeys::from([(RightsId([0x0A; 16]), [0x0B; 16])]));
        assert!(read_title_keys(&folder.join("gone.keys")).is_empty());
    }

    #[test]
    fn the_newest_firmware_is_the_one_with_keys() {
        assert_eq!(fixture::keys().newest_firmware().unwrap().generation, fixture::NEWEST_GENERATION);
    }

    #[test]
    fn a_folder_counts_only_with_prod_keys() {
        let folder = fixture::folder("find-keys");
        std::fs::write(folder.join("title.keys"), "").unwrap();
        assert_eq!(key_files_in(&folder), None);
        std::fs::write(folder.join("prod.keys"), "").unwrap();
        assert_eq!(key_files_in(&folder), Some((folder.join("prod.keys"), Some(folder.join("title.keys")))));
    }
}
