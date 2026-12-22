//! Checks with real games. They only run when they are asked for:
//!
//! ```powershell
//! cargo test --release --test real_games -- --ignored --nocapture --test-threads=1 extracting
//! ```
//!
//! They only read games and keys, never print a key, and remove their results after a success. A run
//! needs up to 50 GB. These variables have to be set:
//!
//! - `CARTLIFT_KEYS`: folder with `prod.keys` and `title.keys`
//! - `CARTLIFT_GAMES`: folder with the packages of one game
//! - `CARTLIFT_LIST`: list of all extracted files, `<sha256> <size> <path>` per line
//! - `CARTLIFT_FIRMWARE`: list for lowering, `<title ID> <firmware> <size> <file>` per line
//! - `CARTLIFT_OUT`: folder for results, on a disk with enough space
//! - `CARTLIFT_LEVEL`: optional level for the NSZ, 18 unless it is set; 3 is enough to check the content

use cartlift::engine::convert::{Convert, Target};
use cartlift::engine::extract::{Extract, Parts};
use cartlift::engine::firmware::FIRMWARES;
use cartlift::engine::job::{Job, KeyFiles, Outcome, Work};
use cartlift::engine::lower::Lower;
use cartlift::engine::monitor::Monitor;
use cartlift::engine::package::Package;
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

fn only_file(folder: &Path) -> PathBuf {
    let files: Vec<_> = std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()).collect();
    assert_eq!(files.len(), 1, "{files:?}");
    files.into_iter().next().unwrap()
}

/// Names, sizes and SHA-256 of what is inside a package.
fn package_hashes(path: &Path) -> BTreeMap<String, (u64, String)> {
    let package = Package::open(path).unwrap();
    std::thread::scope(|scope| {
        let hash = |entry: &cartlift::engine::package::Entry| {
            let mut hasher = Sha256::new();
            std::io::copy(&mut std::io::BufReader::with_capacity(1 << 20, package.reader(entry).unwrap()), &mut hasher).unwrap();
            (entry.name.clone(), (entry.size, hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect()))
        };
        let threads: Vec<_> = package.entries.iter().map(|entry| scope.spawn(move || hash(entry))).collect();
        threads.into_iter().map(|thread| thread.join().unwrap()).collect()
    })
}

fn convert(what: &str, inputs: Vec<PathBuf>, folder: &Path, target: Target) {
    run(what, Work::Convert(Convert { inputs, folder: folder.to_path_buf(), target }));
}

/// `CARTLIFT_LEVEL` is the level of compression, 18 unless it is set.
#[test]
#[ignore = "needs real games"]
fn an_nsz_holds_the_same_as_the_nsp() {
    let results = Results::new("nsz");
    let level = std::env::var("CARTLIFT_LEVEL").map_or(18, |level| level.parse().unwrap());
    let (nsz, nsp) = (results.0.join("nsz"), results.0.join("nsp"));
    convert("to NSZ", games(), &nsz, Target::Nsz { level });
    let packed: Vec<PathBuf> = std::fs::read_dir(&nsz).unwrap().map(|entry| entry.unwrap().path()).collect();
    let size = |files: &[PathBuf]| files.iter().map(|file| std::fs::metadata(file).unwrap().len()).sum::<u64>();
    println!("{} bytes became {}", size(&games()), size(&packed));

    convert("back to NSP", packed.clone(), &nsp, Target::Nsp);
    for game in games() {
        let name = game.file_name().unwrap();
        assert_same("NSP", package_hashes(&nsp.join(name)), &package_hashes(&game));
    }
    std::fs::remove_dir_all(&nsp).unwrap();

    let extracted = results.0.join("extracted");
    run("extracting the NSZ", Work::Extract(extract(packed, extracted.clone())));
    assert_as_listed("extracted from the NSZ", &extracted);
}

#[test]
#[ignore = "needs real games"]
fn nup_and_nx_give_the_same_game() {
    let results = Results::new("round");
    let [extracted, nup, nx, back, again] = ["extracted", "nup", "nx", "back", "again"].map(|name| results.0.join(name));
    run("extracting", Work::Extract(extract(games(), extracted.clone())));
    let game = only_file(&extracted);
    let listed = expected();
    convert("folder to NUP", vec![game.clone()], &nup, Target::Nup);
    std::fs::remove_dir_all(&extracted).unwrap();
    convert("NUP to NX", vec![only_file(&nup)], &nx, Target::Nx);
    std::fs::remove_dir_all(&nup).unwrap();
    convert("NX to NUP", vec![only_file(&nx)], &back, Target::Nup);
    std::fs::remove_dir_all(&nx).unwrap();
    run("extracting the NUP", Work::Extract(extract(vec![only_file(&back)], again.clone())));
    let mut found = hashes(&again);
    found.retain(|name, _| !name.ends_with("/info.txt"));
    assert_same("back from NX", found, &listed);
}

/// Lines of `<title ID> <firmware> <size> <file name>` in `CARTLIFT_FIRMWARE`.
#[test]
#[ignore = "needs real games"]
fn lowering_gives_the_listed_ncas() {
    let results = Results::new("lowered");
    let text = std::fs::read_to_string(setting("CARTLIFT_FIRMWARE")).unwrap();
    let mut wanted: BTreeMap<(&str, &str), BTreeMap<String, u64>> = BTreeMap::new();
    for line in text.lines().filter(|line| !line.starts_with('#') && !line.is_empty()) {
        let [title, firmware, size, name] = line.split(' ').collect::<Vec<_>>().try_into().unwrap();
        wanted.entry((title, firmware)).or_default().insert(name.to_owned(), size.parse().unwrap());
    }
    for ((title, version), files) in wanted {
        let input = games().into_iter().find(|game| game.to_str().unwrap().contains(title)).unwrap();
        let firmware = FIRMWARES.into_iter().find(|firmware| firmware.to_string() == version).unwrap();
        let folder = results.0.join(title);
        let job = Lower { files: vec![input], folder: folder.clone(), firmware, lower_required_version: true };
        run(&format!("{title} for {version}"), Work::Lower(job));
        let package = Package::open(&only_file(&folder)).unwrap();
        let found: BTreeMap<String, u64> = package.entries.iter().map(|entry| (entry.name.clone(), entry.size)).collect();
        assert_eq!(found, files);
    }
}
