//! Writing the files of an extracted file system, several at a time.

use super::Source;
use super::error::{Error, Result};
use super::monitor::Monitor;
use super::nup::{Nup, NupFile};
use super::output::NewFile;
use super::paths::{display_name, folded, resolved, safe_path};
use super::stream::{self, RangeReader};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// Where the content of a file comes from.
#[derive(Clone)]
pub enum Origin {
    Section { source: Source, offset: u64 },
    Nup { nup: Arc<Nup>, file: NupFile },
    Memory(Arc<[u8]>),
}

#[derive(Clone)]
pub struct Item {
    /// As it is in the package, with `/` between folders.
    pub name: String,
    pub size: u64,
    pub origin: Origin,
}

impl Item {
    fn reader(&self) -> Result<Box<dyn Read + '_>> {
        match &self.origin {
            Origin::Section { source, offset } => {
                let end = offset.checked_add(self.size).ok_or(Error::damaged("position of a file"))?;
                Ok(Box::new(RangeReader::new(source.clone(), *offset..end)))
            }
            Origin::Nup { nup, file } => nup.reader(file),
            Origin::Memory(bytes) => Ok(Box::new(&bytes[..])),
        }
    }

    fn position(&self) -> u64 {
        match &self.origin {
            Origin::Section { offset, .. } => *offset,
            Origin::Nup { file, .. } => file.offset,
            Origin::Memory(_) => 0,
        }
    }

    fn write(&self, target: &Path, monitor: &Monitor, buffer: &mut [u8]) -> Result<()> {
        monitor.check()?;
        let mut output = NewFile::create(target)?;
        let mut reader = self.reader()?;
        let mut hasher = matches!(self.origin, Origin::Nup { .. }).then(Sha256::new);
        let mut total = 0;
        loop {
            let length = stream::fill(&mut reader, buffer)?;
            if length == 0 {
                break;
            }
            total += length as u64;
            if let Some(hasher) = &mut hasher {
                hasher.update(&buffer[..length]);
            }
            std::io::Write::write_all(&mut output, &buffer[..length])?;
            monitor.advance(length as u64)?;
        }
        let expected = match &self.origin {
            Origin::Nup { file, .. } => Some(file.sha256),
            _ => None,
        };
        if total != self.size || hasher.map(|hasher| hasher.finalize().into()) != expected {
            return Err(Error::damaged("content of a file"));
        }
        output.finish()
    }
}

/// Lays files over others: a later one replaces an earlier one with the same name, regardless of case.
/// Within one layer that isn't meant to happen, so it is told.
pub fn overlay(layers: impl IntoIterator<Item = Vec<Item>>, monitor: &Monitor) -> Vec<Item> {
    let mut files: HashMap<String, (usize, Item)> = HashMap::new();
    for (layer, items) in layers.into_iter().enumerate() {
        for item in items {
            match files.insert(folded(&item.name), (layer, item)) {
                Some((earlier, item)) if earlier == layer => monitor.problem(&item.name, Error::SameName(item.name.clone())),
                _ => {}
            }
        }
    }
    files.into_values().map(|(_, item)| item).collect()
}

/// Files that are read during a job, so nothing may take their place.
#[derive(Default)]
pub struct Inputs(HashSet<String>);

impl Inputs {
    pub fn new<'a>(paths: impl IntoIterator<Item = &'a Path>) -> Self {
        Self(paths.into_iter().map(|path| folded(&resolved(path).to_string_lossy())).collect())
    }

    /// `path` is below `root`, which is resolved already.
    fn contain(&self, root: &Path, path: &Path) -> bool {
        !self.0.is_empty() && self.0.contains(&folded(&root.join(path).to_string_lossy()))
    }

    pub fn check(&self, target: &Path) -> Result<()> {
        if self.0.contains(&folded(&resolved(target).to_string_lossy())) { Err(Error::IsInput) } else { Ok(()) }
    }

    /// Those of the inputs that are below `root`. Usually there are none, which saves asking for each file.
    fn below(&self, root: &Path) -> Self {
        let root = folded(&root.to_string_lossy());
        Self(self.0.iter().filter(|input| Path::new(input).starts_with(&root)).cloned().collect())
    }
}

/// Writes all files below `root` and gives their number. Files that fail are noted.
pub fn write(root: &Path, items: Vec<Item>, inputs: &Inputs, monitor: &Monitor) -> Result<u64> {
    let mut files = possible_files(items, monitor);
    if files.is_empty() {
        return Ok(0);
    }
    files.sort_by_key(|(_, item)| item.position());
    if monitor.attempt(&display_name(root), create_folders(root, &files, monitor))?.is_none() {
        return Ok(0);
    }
    let real_root = resolved(root);
    let inputs = inputs.below(&real_root);
    let next = AtomicUsize::new(0);
    let written = AtomicU64::new(0);
    let stopped = std::sync::Mutex::new(None);
    let work = || {
        let mut buffer = vec![0; stream::STEP];
        while let Some((path, item)) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
            let result =
                if inputs.contain(&real_root, path) { Err(Error::IsInput) } else { item.write(&root.join(path), monitor, &mut buffer) };
            match monitor.attempt(&item.name, result) {
                Ok(Some(())) => {
                    written.fetch_add(1, Ordering::Relaxed);
                    monitor.left_files();
                }
                Ok(None) => {}
                Err(error) => {
                    next.store(files.len(), Ordering::Relaxed);
                    *stopped.lock().unwrap() = Some(error);
                }
            }
        }
    };
    std::thread::scope(|scope| {
        (0..threads()).for_each(|_| _ = scope.spawn(work));
    });
    match stopped.into_inner().unwrap() {
        Some(error) => Err(error),
        None => Ok(written.into_inner()),
    }
}

fn threads() -> usize {
    std::thread::available_parallelism().map_or(4, |count| count.get().min(16))
}

/// Leaves out names that Windows can't have, and all but the last of those that it can't tell apart.
fn possible_files(items: Vec<Item>, monitor: &Monitor) -> Vec<(PathBuf, Item)> {
    let mut files: HashMap<String, (PathBuf, Item)> = HashMap::with_capacity(items.len());
    for item in items {
        let Some(path) = safe_path(&item.name) else {
            monitor.problem(&item.name, Error::UnsafeName(item.name.clone()));
            continue;
        };
        if let Some((_, earlier)) = files.insert(folded(&item.name), (path, item)) {
            monitor.problem(&earlier.name, Error::SameName(earlier.name.clone()));
        }
    }
    files.into_values().collect()
}

fn create_folders(root: &Path, files: &[(PathBuf, Item)], monitor: &Monitor) -> Result<()> {
    std::fs::create_dir_all(root)?;
    let folders: HashSet<&Path> = files.iter().filter_map(|(path, _)| path.parent()).collect();
    for folder in folders {
        monitor.check()?;
        let created = std::fs::create_dir_all(root.join(folder)).map_err(Error::from);
        monitor.attempt(&folder.to_string_lossy(), created)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fixture;

    fn item(name: &str, content: &str) -> Item {
        Item { name: name.into(), size: content.len() as u64, origin: Origin::Memory(content.as_bytes().into()) }
    }

    fn write_items(root: &Path, items: Vec<Item>) -> (Result<u64>, Monitor) {
        let monitor = Monitor::default();
        (write(root, items, &Inputs::default(), &monitor), monitor)
    }

    #[test]
    fn dangerous_names_are_skipped_and_told() {
        let folder = fixture::folder("tree");
        let items = ["ok.txt", "../evil", "a:b", "CON", "dir/fine", "dot."].map(|name| item(name, "x"));
        let (written, monitor) = write_items(&folder.join("out"), items.to_vec());
        assert_eq!(written.unwrap(), 2);
        assert_eq!(folder.names(), ["out/dir/fine", "out/ok.txt"]);
        let report = monitor.report();
        let names: Vec<_> = report.first_problems().map(|problem| problem.file.as_str()).collect();
        assert_eq!(names, ["../evil", "a:b", "CON", "dot."]);
    }

    #[test]
    fn the_later_of_two_names_that_differ_in_case_counts() {
        let folder = fixture::folder("case");
        let (written, monitor) = write_items(&folder, vec![item("A.txt", "first"), item("a.TXT", "second")]);
        assert_eq!(written.unwrap(), 1);
        assert_eq!(folder.files(), [("a.TXT".into(), b"second".to_vec())]);
        assert!(matches!(monitor.report().first_problems().next().unwrap().error, Error::SameName(_)));
    }

    #[test]
    fn a_name_that_is_too_long_for_the_disk_is_told_and_the_others_go_on() {
        let folder = fixture::folder("long-name");
        // 200 characters are fine for Windows, but 600 bytes are too many for Linux.
        let (written, monitor) = write_items(&folder, vec![item(&"あ".repeat(200), "x"), item("hello.txt", "x")]);
        assert_eq!(written.unwrap() as usize + monitor.report().problems, 2);
        assert!(folder.names().contains(&"hello.txt".into()));
        assert_eq!(folder.names().len() + monitor.report().problems, 2);
    }

    #[test]
    fn a_short_file_leaves_nothing_behind_and_the_others_go_on() {
        let folder = fixture::folder("short");
        let source: Source = Arc::new(vec![1u8; 100]);
        let broken = Item { name: "broken".into(), size: 200, origin: Origin::Section { source, offset: 0 } };
        let (written, monitor) = write_items(&folder, vec![broken, item("good", "x")]);
        assert_eq!(written.unwrap(), 1);
        assert_eq!(folder.names(), ["good"]);
        assert_eq!(monitor.report().problems, 1);
    }

    #[test]
    fn a_cancelled_job_writes_nothing_more() {
        let folder = fixture::folder("cancelled");
        let monitor = Monitor::default();
        monitor.cancel();
        assert!(matches!(write(&folder, vec![item("a", "x")], &Inputs::default(), &monitor), Err(Error::Cancelled)));
        assert!(folder.names().is_empty());
    }

    #[test]
    fn an_input_is_never_replaced() {
        let folder = fixture::folder("tree-input");
        let game = folder.write("out/Sub/Game.nsp", "a whole game");
        let inputs = Inputs::new([game.as_path()]);
        let monitor = Monitor::default();
        let items = vec![item("sub/GAME.nsp", "x"), item("other", "y")];
        assert_eq!(write(&folder.join("out"), items, &inputs, &monitor).unwrap(), 1);
        assert_eq!(std::fs::read(&game).unwrap(), b"a whole game");
        assert!(matches!(monitor.report().first_problems().next().unwrap().error, Error::IsInput));
        assert!(inputs.check(&game).is_err() && inputs.check(&folder.join("out/other")).is_ok());
    }

    #[test]
    fn no_items_leave_no_folder_and_a_blocked_folder_is_told() {
        let folder = fixture::folder("tree-blocked");
        assert_eq!(write_items(&folder.join("empty"), Vec::new()).0.unwrap(), 0);
        assert!(!folder.join("empty").exists());
        let blocked = folder.write("control", "a file");
        let (written, monitor) = write_items(&blocked, vec![item("a", "x")]);
        assert_eq!((written.unwrap(), monitor.report().problems), (0, 1));
    }

    #[test]
    fn upper_layers_replace_lower_ones() {
        let monitor = Monitor::default();
        let merged = overlay([vec![item("a/B", "old"), item("c", "stays")], vec![item("A/b", "new")]], &monitor);
        assert_eq!(monitor.report().problems, 0);
        overlay([vec![item("a", "one"), item("A", "two")]], &monitor);
        assert_eq!(monitor.report().problems, 1);
        let mut names: Vec<_> = merged.into_iter().map(|item| (item.name, item.size)).collect();
        names.sort();
        assert_eq!(names, [("A/b".into(), 3), ("c".into(), 5)]);
    }
}
