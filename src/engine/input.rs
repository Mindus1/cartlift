//! Opening whatever file the user gave.

use super::error::{Error, Result};
use super::keys::{KeySet, TitleKeys};
use super::nup::Nup;
use super::package::{Package, open_file};
use super::paths::has_ending;
use super::titles::{Title, read_titles};
use libhac::ReadAt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The endings of everything that can be extracted.
pub const ALL_FILES: [&str; 6] = ["nsp", "nsz", "xci", "xcz", "nup", "nx"];

pub enum Input {
    Package(Box<TitlePackage>),
    Nup(Arc<Nup>),
    /// Only nxformat looks inside.
    Nx,
}

/// A package with what is known about its titles.
pub struct TitlePackage {
    pub package: Package,
    pub title_keys: TitleKeys,
    pub titles: Vec<Title>,
    /// Why there may be more titles than these.
    pub troubles: Vec<Error>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileKind {
    /// NSP, NSZ, XCI or XCZ.
    Package,
    Nup,
    Nx,
}

/// The beginning of a file tells more than its name.
pub fn file_kind(path: &Path) -> Result<FileKind> {
    let magic = open_file(path)?.read_vec(0, 4).map_err(|_| Error::UnknownFile)?;
    Ok(match &magic[..] {
        b"NUP\x01" => FileKind::Nup,
        b"NXAR" => FileKind::Nx,
        _ => FileKind::Package,
    })
}

pub fn open(path: &Path, keys: Option<&KeySet>) -> Result<Input> {
    match file_kind(path)? {
        FileKind::Nup => Ok(Input::Nup(Arc::new(Nup::open(path)?))),
        FileKind::Nx => Ok(Input::Nx),
        FileKind::Package => {
            let package = Package::open(path)?;
            let keys = keys.ok_or(Error::NoKeys)?;
            let title_keys = package.title_keys(keys);
            let (titles, troubles) = read_titles(&package, keys, &title_keys)?;
            Ok(Input::Package(Box::new(TitlePackage { package, title_keys, titles, troubles })))
        }
    }
}

/// A folder stands for the game files directly in it.
pub fn files_of(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for path in paths {
        if !path.is_dir() {
            files.push(path);
            continue;
        }
        let entries = std::fs::read_dir(&path).into_iter().flatten().flatten().map(|entry| entry.path());
        let is_game = |file: &PathBuf| ALL_FILES.iter().any(|ending| has_ending(file, ending));
        let mut inside: Vec<PathBuf> = entries.filter(|file| is_game(file) && file.is_file()).collect();
        inside.sort();
        files.extend(inside);
    }
    files
}
