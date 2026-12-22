//! Extracted games in folders, as Cartlift and nxformat write them.

use super::super::error::{Error, Result};
use super::super::monitor::Monitor;
use super::super::npdm;
use super::super::nup::{Contents, FolderFile};
use super::super::titles::Kind;
use std::path::{Path, PathBuf};

/// Folders of a title that belong into a package.
const TITLE_FOLDERS: [&str; 4] = ["exefs", "romfs", "control", "data"];
/// One of these has to be there.
const CONTENT_FOLDERS: [&str; 2] = ["exefs", "romfs"];

fn has_content(folder: &Path) -> bool {
    CONTENT_FOLDERS.iter().any(|name| folder.join(name).is_dir())
}

/// Either the folder is a game, or it has one in `base` or updates beside that.
fn game_folder(root: &Path) -> PathBuf {
    let base = root.join("base");
    if has_content(&base) { base } else { root.to_path_buf() }
}

/// A quick look, without listing all files.
pub fn is_extracted_game(root: &Path) -> bool {
    has_content(&game_folder(root)) || subfolders(&root.join("updates")).iter().any(|(_, folder)| has_content(folder))
}

/// Folders with a program or data below `folder`, which have to be named by their version. Leaving one
/// out would give a result that only looks complete.
fn versions(folder: &Path) -> Result<Vec<(u32, PathBuf)>> {
    let titles = subfolders(folder).into_iter().filter(|(_, path)| has_content(path));
    titles.map(|(name, path)| Ok((name.parse().map_err(|_| Error::NoVersion(name))?, path))).collect()
}

fn subfolders(folder: &Path) -> Vec<(String, PathBuf)> {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let folders = entries.filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()));
    let mut found: Vec<_> = folders.map(|entry| (entry.file_name().to_string_lossy().into_owned(), entry.path())).collect();
    found.sort();
    found
}

/// Everything in the folder as packages for a NUP.
pub fn read_folder(root: &Path, monitor: &Monitor) -> Result<Vec<Contents>> {
    let game = game_folder(root);
    let updates = versions(&root.join("updates"))?;
    let has_game = has_content(&game);
    if !has_game && updates.is_empty() {
        return Err(Error::WrongInput);
    }
    let mut packages = Vec::new();
    // The newest program knows it as well as the game's.
    let programs = std::iter::once(&game).chain(updates.iter().map(|(_, folder)| folder));
    let id = programs.filter_map(|folder| title_id(folder)).next().ok_or(Error::TitleIdMissing)?;
    if has_game {
        packages.push(contents(Kind::Game, id, 0, title_files(&game, monitor)?));
    }
    for (version, folder) in updates {
        let files = title_files(&folder, monitor)?;
        packages.push(Contents { is_alone: !has_game, ..contents(Kind::Update, id & !0xFFF | 0x800, version, files) });
    }
    for (name, folder) in subfolders(&root.join("dlc")) {
        let id = Some(&name).filter(|name| name.len() == 16).and_then(|name| u64::from_str_radix(name, 16).ok());
        let Some(id) = id else {
            monitor.problem(&name, Error::WrongInput);
            continue;
        };
        for (version, files) in dlc_versions(&folder, monitor)? {
            packages.push(contents(Kind::Dlc, id, version, files));
        }
    }
    Ok(packages)
}

fn contents(kind: Kind, id: u64, version: u32, files: Vec<FolderFile>) -> Contents {
    Contents { kind, id, version, is_alone: false, files }
}

fn title_id(folder: &Path) -> Option<u64> {
    npdm::title_id(&std::fs::read(folder.join("exefs").join("main.npdm")).ok()?)
}

fn title_files(folder: &Path, monitor: &Monitor) -> Result<Vec<FolderFile>> {
    let mut files = Vec::new();
    for name in TITLE_FOLDERS {
        let part = folder.join(name);
        if part.is_dir() {
            add_files(&part, name, &mut files, monitor)?;
        }
    }
    Ok(files)
}

/// Either `<version>/romfs/`, or the files themselves as Cartlift extracts them.
fn dlc_versions(folder: &Path, monitor: &Monitor) -> Result<Vec<(u32, Vec<FolderFile>)>> {
    let versions = versions(folder)?;
    if versions.is_empty() {
        let mut files = Vec::new();
        add_files(folder, "romfs", &mut files, monitor)?;
        return Ok(vec![(0, files)]);
    }
    versions.into_iter().map(|(version, folder)| Ok((version, title_files(&folder, monitor)?))).collect()
}

fn add_files(folder: &Path, name: &str, files: &mut Vec<FolderFile>, monitor: &Monitor) -> Result<()> {
    let mut open = vec![(folder.to_path_buf(), name.to_owned())];
    while let Some((folder, name)) = open.pop() {
        monitor.check()?;
        for entry in std::fs::read_dir(folder)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let own_name = entry.file_name().into_string().ok();
            let path = format!("{name}/{}", own_name.as_deref().unwrap_or("?"));
            if own_name.is_none() || kind.is_symlink() {
                // A link could lead anywhere, even back to where it is.
                monitor.problem(&path, Error::UnsafeName(path.clone()));
            } else if kind.is_dir() {
                open.push((entry.path(), path));
            } else {
                files.push(FolderFile { path, source: entry.path(), size: entry.metadata()?.len() });
            }
        }
    }
    Ok(())
}
