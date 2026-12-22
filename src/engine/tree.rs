//! Writing the files of an extracted file system, several at a time.

use super::Source;
use super::error::{Error, Result};
use super::monitor::Monitor;
use super::nup::{Nup, NupFile};
use super::output::NewFile;
use super::paths::{folded, safe_path};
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
pub fn overlay(layers: impl IntoIterator<Item = Vec<Item>>) -> Vec<Item> {
    let mut files: HashMap<String, Item> = HashMap::new();
    for item in layers.into_iter().flatten() {
        files.insert(folded(&item.name), item);
    }
    files.into_values().collect()
}

/// Writes all files below `root` and gives their number. Files that fail are noted.
pub fn write(root: &Path, items: Vec<Item>, monitor: &Monitor) -> Result<u64> {
    let mut files = possible_files(items, monitor);
    files.sort_by_key(|(_, item)| item.position());
    create_folders(root, &files, monitor)?;
    let next = AtomicUsize::new(0);
    let written = AtomicU64::new(0);
    let stopped = std::sync::Mutex::new(None);
    let work = || {
        let mut buffer = vec![0; stream::STEP];
        while let Some((path, item)) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
            let result = item.write(&root.join(path), monitor, &mut buffer);
            match monitor.attempt(&item.name, result) {
                Ok(Some(())) => _ = written.fetch_add(1, Ordering::Relaxed),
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
        (write(root, items, &monitor), monitor)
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
        assert!(matches!(write(&folder, vec![item("a", "x")], &monitor), Err(Error::Cancelled)));
        assert!(folder.names().is_empty());
    }

    #[test]
    fn upper_layers_replace_lower_ones() {
        let merged = overlay([vec![item("a/B", "old"), item("c", "stays")], vec![item("A/b", "new")]]);
        let mut names: Vec<_> = merged.into_iter().map(|item| (item.name, item.size)).collect();
        names.sort();
        assert_eq!(names, [("A/b".into(), 3), ("c".into(), 5)]);
    }
}
