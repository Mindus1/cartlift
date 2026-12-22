//! Checks with real games. They only run when they are asked for, and `CLAUDE.md` says how.

use cartlift::engine::extract::{Extract, Parts};
use cartlift::engine::job::{Job, KeyFiles, Outcome, Work};
use cartlift::engine::monitor::Monitor;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

fn setting(name: &str) -> PathBuf {
    std::env::var_os(name).unwrap_or_else(|| panic!("{name} has to be set")).into()
}

fn keys() -> Option<KeyFiles> {
    let folder = setting("CARTLIFT_KEYS");
    Some(KeyFiles { prod: folder.join("prod.keys"), title: Some(folder.join("title.keys")) })
}

/// An empty folder for results, gone after a test that succeeded.
struct Results(PathBuf);

impl Results {
    fn new(name: &str) -> Self {
        let folder = setting("CARTLIFT_OUT").join(name);
        assert!(!folder.exists(), "{} is left from an earlier run", folder.display());
        std::fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }
}

impl Drop for Results {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }
}

fn games() -> Vec<PathBuf> {
    std::fs::read_dir(setting("CARTLIFT_GAMES")).unwrap().map(|entry| entry.unwrap().path()).collect()
}

fn run(what: &str, work: Work) {
    let monitor = Monitor::default();
    let start = Instant::now();
    let outcome = Job { keys: keys(), work }.run(&monitor);
    println!("{what}: {:.1} s", start.elapsed().as_secs_f32());
    let report = monitor.report();
    for problem in report.first_problems().take(20) {
        println!("  {}: {:?}", problem.file, problem.error);
    }
    assert!(matches!(outcome, Outcome::Done), "{what}: {outcome:?}");
    assert!(monitor.progress() > 0.999, "{what} ended at {}", monitor.progress());
}

fn extract(files: Vec<PathBuf>, folder: PathBuf) -> Extract {
    let labels = ["Name", "Publisher", "Version", "Title ID"];
    Extract { files, folder, parts: Parts::ALL, labels, languages: &["AmericanEnglish"] }
}

/// Size and SHA-256 of every file below a folder.
fn hashes(folder: &Path) -> BTreeMap<String, (u64, String)> {
    let mut files = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let entry = entry.unwrap();
            let list = if entry.file_type().unwrap().is_dir() { &mut folders } else { &mut files };
            list.push(entry.path());
        }
    }
    let next = AtomicUsize::new(0);
    let found = Mutex::new(BTreeMap::new());
    std::thread::scope(|scope| {
        for _ in 0..16 {
            scope.spawn(|| {
                while let Some(path) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let name = path.strip_prefix(folder).unwrap().to_str().unwrap().replace('\\', "/");
                    let value = hash(path);
                    found.lock().unwrap().insert(name, value);
                }
            });
        }
    });
    found.into_inner().unwrap()
}

fn hash(path: &Path) -> (u64, String) {
    let mut file = std::fs::File::open(path).unwrap();
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 1 << 20];
    let mut size = 0;
    loop {
        let length = file.read(&mut buffer).unwrap();
        if length == 0 {
            break;
        }
        hasher.update(&buffer[..length]);
        size += length as u64;
    }
    (size, hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Lines of `<sha256> <size> <path>`.
fn expected() -> BTreeMap<String, (u64, String)> {
    let text = std::fs::read_to_string(setting("CARTLIFT_LIST")).unwrap();
    let line = |line: &str| {
        let mut parts = line.splitn(3, ' ');
        let hash = parts.next().unwrap().to_owned();
        let size = parts.next().unwrap().parse().unwrap();
        (parts.next().unwrap().to_owned(), (size, hash))
    };
    text.lines().filter(|text| !text.is_empty()).map(line).collect()
}

fn assert_same(what: &str, found: BTreeMap<String, (u64, String)>, expected: &BTreeMap<String, (u64, String)>) {
    let missing: Vec<_> = expected.keys().filter(|name| !found.contains_key(*name)).collect();
    let extra: Vec<_> = found.keys().filter(|name| !expected.contains_key(*name)).collect();
    let different: Vec<_> = expected.iter().filter(|(name, value)| found.get(*name).is_some_and(|f| f != *value)).collect();
    for (kind, names) in [("missing", &missing), ("not expected", &extra)] {
        println!("{what}: {} {kind} {:?}", names.len(), &names[..names.len().min(10)]);
    }
    println!("{what}: {} different {:?}, {} the same", different.len(), &different[..different.len().min(10)], found.len());
    assert!(missing.is_empty() && extra.is_empty() && different.is_empty(), "{what}");
}

fn assert_as_listed(what: &str, folder: &Path) {
    let mut found = hashes(folder);
    found.retain(|name, _| !name.ends_with("/info.txt"));
    assert_same(what, found, &expected());
}

#[test]
#[ignore = "needs real games"]
fn extracting_gives_the_listed_files() {
    let results = Results::new("extracted");
    run("extracting", Work::Extract(extract(games(), results.0.clone())));
    assert_as_listed("extracted", &results.0);
}
