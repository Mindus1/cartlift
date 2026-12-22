//! Tiny packages with invented keys and content, for tests.

#[cfg(test)]
mod demo;
mod nca;
mod package;

pub use nca::{NcaSpec, SectionSpec, bucket_tree, romfs};
pub use package::*;

use super::crypto::Key;
use super::keys::{KeySet, to_hex};
use sha2::{Digest, Sha256};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

/// Keys of newer generations are missing.
pub const NEWEST_GENERATION: u8 = 12;

/// A folder that is gone after the test.
pub struct Folder(PathBuf);

pub fn folder(name: &str) -> Folder {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let number = COUNT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("cartlift-test-{}-{number}-{name}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    Folder(path)
}

impl Deref for Folder {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Folder {
    pub fn write(&self, name: &str, content: impl AsRef<[u8]>) -> PathBuf {
        let path = self.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, content).unwrap();
        path
    }

    /// Relative paths with `/` and contents of all files below, sorted.
    pub fn files(&self) -> Vec<(String, Vec<u8>)> {
        files_below(self)
    }

    pub fn names(&self) -> Vec<String> {
        self.files().into_iter().map(|(name, _)| name).collect()
    }
}

pub fn files_below(root: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let name = path.strip_prefix(root).unwrap().to_str().unwrap().replace('\\', "/");
                out.push((name, std::fs::read(&path).unwrap()));
            }
        }
    }
    out.sort();
    out
}

pub fn invented_key(name: &str) -> Key {
    *Sha256::digest(format!("invented {name}")).first_chunk().unwrap()
}

pub fn invented_header_key() -> [u8; 32] {
    Sha256::digest(b"invented header key").into()
}

pub fn prod_keys_text() -> String {
    let mut text = format!("header_key = {}\n", to_hex(&invented_header_key()));
    for revision in 0..NEWEST_GENERATION {
        for name in [format!("key_area_key_application_{revision:02x}"), format!("titlekek_{revision:02x}")] {
            text += &format!("{name} = {}\n", to_hex(&invented_key(&name)));
        }
    }
    text
}

pub fn keys() -> &'static KeySet {
    static KEYS: OnceLock<KeySet> = OnceLock::new();
    KEYS.get_or_init(|| {
        let folder = folder("keys");
        KeySet::load(&folder.write("prod.keys", prod_keys_text()), None).unwrap()
    })
}
