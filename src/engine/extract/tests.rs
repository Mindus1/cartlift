use super::*;
use crate::engine::error::Error;
use crate::engine::fixture::{self, DLC, Folder, GAME, NcaSpec, SectionSpec, TitleSpec};
use crate::engine::keys::TitleKeys;
use crate::engine::nca::Nca;
use crate::engine::ncz;
use crate::engine::nup::{Contents, FolderFile, NupWriter};
use crate::engine::titles::Kind;
use std::sync::Arc;

const LABELS: [&str; 4] = ["Name", "Publisher", "Version", "Title ID"];

fn job(folder: &Folder, files: Vec<PathBuf>) -> Extract {
    Extract { files, folder: folder.join("out"), parts: Parts::ALL, labels: LABELS, languages: &[] }
}

fn run(job: &Extract) -> (Result<()>, Monitor) {
    let monitor = Monitor::default();
    let result = job.run(Some(fixture::keys()), &monitor);
    if result.is_ok() {
        assert_eq!(monitor.progress(), 1.0, "{:?}", monitor.report().log);
    }
    (result, monitor)
}

/// Runs a job that has to work without a problem and gives the files below the folder of the game.
fn extracted(folder: &Folder, files: Vec<PathBuf>) -> Vec<(String, Vec<u8>)> {
    let job = job(folder, files);
    let (result, monitor) = run(&job);
    result.unwrap();
    assert_eq!(monitor.report().problems, 0, "{:?}", monitor.report().log);
    of_game(folder)
}

fn of_game(folder: &Folder) -> Vec<(String, Vec<u8>)> {
    let prefix = format!("out/{GAME:016X}/");
    folder.files().into_iter().filter_map(|(name, data)| Some((name.strip_prefix(&prefix)?.to_owned(), data))).collect()
}

fn content<'a>(files: &'a [(String, Vec<u8>)], name: &str) -> &'a [u8] {
    &files.iter().find(|(path, _)| path == name).unwrap_or_else(|| panic!("{name} is missing")).1
}

fn errors(monitor: &Monitor) -> Vec<String> {
    monitor.report().first_problems().map(|problem| format!("{:?}", problem.error)).collect()
}

fn update(version: u32) -> TitleSpec {
    let text = format!("hello from {version:x}");
    TitleSpec::update(&TitleSpec::game(), version, &[("/hello.txt", text.as_bytes()), ("/sub/deep.bin", &[7; 5000])])
}

fn nsp(folder: &Folder, name: &str, titles: &[&TitleSpec]) -> PathBuf {
    folder.write(name, fixture::pfs0(&fixture::joined(titles)))
}

#[test]
fn a_game_with_updates_and_dlc_in_one_file() {
    let folder = fixture::folder("all-in-one");
    let (old, new) = (update(0x10000), update(0x20000));
    let dlc = [TitleSpec::dlc(DLC, 0x10000, &[("/dlc.bin", b"new")]), TitleSpec::dlc(DLC, 0, &[("/dlc.bin", b"old")])];
    let file = nsp(&folder, "a.nsp", &[&new, &TitleSpec::game(), &old, &dlc[0], &dlc[1]]);
    let files = extracted(&folder, vec![file.clone(), file]);
    assert_eq!(content(&files, "exefs/main"), b"the new program");
    assert_eq!(content(&files, "romfs/hello.txt"), b"hello from 20000");
    assert_eq!(content(&files, "romfs/sub/deep.bin"), [7; 5000]);
    assert_eq!(content(&files, &format!("dlc/{DLC:016X}/dlc.bin")), b"new");
    assert_eq!(content(&files, "control/icon_AmericanEnglish.dat"), fixture::ICON);
    let info = String::from_utf8(content(&files, "info.txt").to_vec()).unwrap();
    assert_eq!(info, format!("Name: Test Game\r\nPublisher: Publisher\r\nVersion: 1.2.0\r\nTitle ID: {GAME:016X}\r\n"));
    // Nothing else, above all no temporary files.
    assert_eq!(folder.names().iter().filter(|name| name.starts_with("out/")).count(), files.len());
    assert_eq!(files.len(), 8);
}

#[test]
fn several_files_in_any_order_and_xci() {
    let folder = fixture::folder("several");
    let game = folder.write("game.xci", fixture::xci(&TitleSpec::game().encrypted_for(4, false).files()));
    let update = nsp(&folder, "update.nsp", &[&update(0x10000).encrypted_for(12, true)]);
    let files = extracted(&folder, vec![update, game]);
    assert_eq!(content(&files, "romfs/hello.txt"), b"hello from 10000");
    assert_eq!(content(&files, "exefs/main"), b"the new program");
}

#[test]
fn an_update_without_its_game() {
    let folder = fixture::folder("update-alone");
    let (result, monitor) = run(&job(&folder, vec![nsp(&folder, "update.nsp", &[&update(0x10000)])]));
    result.unwrap();
    let names: Vec<_> = of_game(&folder).into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["control/control.nacp", "control/icon_AmericanEnglish.dat", "exefs/main", "exefs/main.npdm", "info.txt"]);
    assert_eq!(errors(&monitor), ["GameMissing"]);
}

#[test]
fn an_update_with_a_complete_romfs_or_none() {
    let folder = fixture::folder("complete");
    let mut complete = update(0x10000);
    complete.ncas[0].sections[1] = SectionSpec::romfs(&[("/only.txt", b"new")]);
    let game = nsp(&folder, "game.nsp", &[&TitleSpec::game()]);
    let files = extracted(&folder, vec![game.clone(), nsp(&folder, "update.nsp", &[&complete])]);
    assert_eq!(files.iter().filter(|(name, _)| name.starts_with("romfs/")).count(), 1);

    let folder = fixture::folder("none");
    let mut without = update(0x10000);
    without.ncas[0].sections.pop();
    let game = nsp(&folder, "game.nsp", &[&TitleSpec::game()]);
    let files = extracted(&folder, vec![game, nsp(&folder, "update.nsp", &[&without])]);
    assert_eq!(content(&files, "romfs/hello.txt"), b"hello");
    assert_eq!(content(&files, "exefs/main"), b"the new program");
}

#[test]
fn only_what_was_chosen() {
    let folder = fixture::folder("chosen");
    let mut job = job(&folder, vec![nsp(&folder, "a.nsp", &[&TitleSpec::game(), &TitleSpec::dlc(DLC, 0, &[("/x", b"x")])])]);
    job.parts = Parts { exefs: true, romfs: false, control: false, dlc: false };
    run(&job).0.unwrap();
    let names: Vec<_> = of_game(&folder).into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["exefs/main", "exefs/main.npdm", "info.txt"]);
}

/// The same package with every NCA packed that can be.
fn as_nsz(files: Vec<fixture::File>) -> Vec<u8> {
    let pack = |(name, data): fixture::File| {
        if !name.ends_with(".nca") {
            return (name, data);
        }
        let nca = Nca::open(Arc::new(data.clone()), fixture::keys(), &TitleKeys::new()).unwrap();
        if !ncz::is_packable(&nca, data.len() as u64) {
            return (name, data);
        }
        let mut out = Vec::new();
        ncz::pack(&nca, 3, &mut out, &Monitor::default()).unwrap();
        (name.replace(".nca", ".ncz"), out)
    };
    fixture::pfs0(&files.into_iter().map(pack).collect::<Vec<_>>())
}

#[test]
fn a_compressed_package_gives_the_same_files() {
    let plain = fixture::folder("plain");
    let titles = [TitleSpec::game(), update(0x10000), TitleSpec::dlc(DLC, 0, &[("/x", &[1; 3000])])];
    let titles: Vec<&TitleSpec> = titles.iter().collect();
    let expected = extracted(&plain, vec![nsp(&plain, "a.nsp", &titles)]);
    let packed = fixture::folder("packed");
    let nsz = as_nsz(fixture::joined(&titles));
    let found = extracted(&packed, vec![packed.write("a.nsz", nsz)]);
    assert!(found == expected);
    assert_eq!(std::fs::read_dir(packed.join("out")).unwrap().count(), 1, "temporary folders are gone");
}

#[test]
fn a_broken_part_does_not_stop_the_others() {
    let folder = fixture::folder("broken-part");
    let mut files = TitleSpec::game().files();
    // One byte in the middle of a file of the RomFS, which comes last.
    let at = files[0].1.len() - 0x800;
    files[0].1[at] ^= 1;
    let broken = folder.write("a.nsp", fixture::pfs0(&files));
    let nonsense = folder.write("nonsense.nsp", "nonsense");
    let (result, monitor) = run(&job(&folder, vec![nonsense, broken]));
    result.unwrap();
    let names: Vec<_> = of_game(&folder).into_iter().map(|(name, _)| name).collect();
    assert!(names.contains(&"exefs/main".into()) && names.contains(&"romfs/hello.txt".into()));
    let report = monitor.report();
    let files: Vec<_> = report.first_problems().map(|problem| problem.file.as_str()).collect();
    assert_eq!(files, ["nonsense.nsp", "sub/deep.bin"]);
}

#[test]
fn missing_keys_and_missing_ncas_are_told() {
    let folder = fixture::folder("missing");
    let mut files = TitleSpec::game().encrypted_for(3, true).files();
    files.pop();
    let without_ticket = folder.write("a.nsp", fixture::pfs0(&files));
    let mut files = TitleSpec::dlc(DLC, 0, &[("/x", b"x")]).files();
    files.remove(0);
    let without_data = folder.write("b.nsp", fixture::pfs0(&files));
    let (_, monitor) = run(&job(&folder, vec![without_ticket, without_data]));
    let errors = errors(&monitor);
    assert!(errors.iter().any(|error| error.starts_with("MissingKey(\"title key 0100ABCD")), "{errors:?}");
    assert!(errors.iter().any(|error| error.starts_with("PartMissing")), "{errors:?}");
}

/// Kind, ID, version and files.
type NupSpec<'a> = (Kind, u64, u32, &'a [(&'a str, &'a [u8])]);

fn nup(folder: &Folder, name: &str, packages: &[NupSpec]) -> PathBuf {
    let contents = |(index, (kind, id, version, files)): (usize, &NupSpec)| {
        let file = |(path, data): &(&str, &[u8])| {
            let source = folder.write(&format!("source/{name}/{index}/{path}"), data);
            FolderFile { path: path.to_string(), source, size: data.len() as u64 }
        };
        Contents { kind: *kind, id: *id, version: *version, is_alone: false, files: files.iter().map(file).collect() }
    };
    let packages: Vec<Contents> = packages.iter().enumerate().map(contents).collect();
    let target = folder.join(name);
    NupWriter::write(&target, &packages, true, &Monitor::default()).unwrap();
    target
}

#[test]
fn nups_are_merged_newest_first_and_regardless_of_case() {
    let folder = fixture::folder("nups");
    let nacp = fixture::nacp("From NUP", "3.0");
    let game: &[(&str, &[u8])] =
        &[("exefs/main", b"1"), ("exefs/gone", b"1"), ("romfs/A.txt", b"game"), ("romfs/keep", b"game"), ("control/control.nacp", &nacp)];
    let first = nup(&folder, "a.nup", &[(Kind::Game, GAME, 0, game), (Kind::Dlc, DLC, 0, &[("romfs/d", b"dlc")])]);
    let old = (Kind::Update, fixture::UPDATE, 1, &[("romfs/a.TXT", &b"old"[..]), ("romfs/old", b"old")][..]);
    let new = (Kind::Update, fixture::UPDATE, 2, &[("exefs/main", &b"2"[..]), ("romfs/a.txt", b"new")][..]);
    let second = nup(&folder, "b.nup", &[new, old]);
    let mut job = job(&folder, vec![second, first]);
    job.languages = &["German"];
    let monitor = Monitor::default();
    // No keys are needed.
    job.run(None, &monitor).unwrap();
    assert_eq!(monitor.report().problems, 0);
    let files = of_game(&folder);
    let names: Vec<_> = files.iter().map(|(name, _)| name.as_str()).collect();
    let dlc = format!("dlc/{DLC:016X}/d");
    assert_eq!(names, ["control/control.nacp", &dlc, "exefs/main", "info.txt", "romfs/a.txt", "romfs/keep", "romfs/old"]);
    assert_eq!((content(&files, "exefs/main"), content(&files, "romfs/a.txt")), (&b"2"[..], &b"new"[..]));
    assert!(content(&files, "info.txt").starts_with(b"Name: From NUP\r\n"));
}

#[test]
fn a_nup_can_lie_over_a_package() {
    let folder = fixture::folder("mixed");
    let game = nsp(&folder, "a.nsp", &[&TitleSpec::game()]);
    let update = nup(&folder, "b.nup", &[(Kind::Update, fixture::UPDATE, 1, &[("romfs/HELLO.txt", b"over it")])]);
    let files = extracted(&folder, vec![game, update]);
    assert_eq!(content(&files, "romfs/HELLO.txt"), b"over it");
    assert_eq!(content(&files, "romfs/sub/deep.bin"), [7; 5000]);
    assert_eq!(content(&files, "exefs/main"), b"the program");
}

#[test]
fn names_in_a_package_do_not_lead_outside() {
    let folder = fixture::folder("evil");
    let mut game = TitleSpec::game();
    let romfs = SectionSpec::romfs(&[("/ok", b"1"), ("/sub/..", b"2"), ("/C:evil", b"3"), ("/NUL", b"4")]);
    game.ncas[0] = NcaSpec { sections: vec![game.ncas[0].sections[0].clone(), romfs], ..NcaSpec::program(GAME) };
    let (result, monitor) = run(&job(&folder, vec![nsp(&folder, "a.nsp", &[&game])]));
    result.unwrap();
    assert_eq!(monitor.report().problems, 3);
    assert_eq!(of_game(&folder).iter().filter(|(name, _)| name.starts_with("romfs/")).count(), 1);
}

#[test]
fn a_cancelled_job_leaves_no_temporary_files() {
    let folder = fixture::folder("cancel");
    let job = job(&folder, vec![nsp(&folder, "a.nsp", &[&TitleSpec::game()])]);
    let monitor = Monitor::default();
    monitor.cancel();
    assert!(matches!(job.run(Some(fixture::keys()), &monitor), Err(Error::Cancelled)));
    assert!(!job.folder.exists());
}

#[test]
fn a_nup_with_only_an_update_needs_the_game() {
    let folder = fixture::folder("nup-update");
    let files: &[(&str, &[u8])] = &[("exefs/main", b"2"), ("romfs/a", b"new")];
    let update = nup(&folder, "a.nup", &[(Kind::Update, fixture::UPDATE, 1, files)]);
    let (result, monitor) = run(&job(&folder, vec![update]));
    result.unwrap();
    assert_eq!(errors(&monitor), ["GameMissing"]);
    let names: Vec<_> = of_game(&folder).into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["exefs/main"]);
}

#[test]
fn the_more_complete_of_two_copies_counts() {
    let folder = fixture::folder("copies");
    let mut files = TitleSpec::game().files();
    let good = folder.write("good.nsp", fixture::pfs0(&files));
    files.remove(0);
    let bad = folder.write("bad.nsp", fixture::pfs0(&files));
    let files = extracted(&folder, vec![bad, good]);
    assert_eq!(content(&files, "exefs/main"), b"the program");
}

#[test]
fn a_game_does_not_replace_its_own_package() {
    let folder = fixture::folder("own-package");
    let mut game = TitleSpec::game();
    let romfs = SectionSpec::romfs(&[("/Game.nsp", b"tiny"), ("/ok", b"1")]);
    game.ncas[0] = NcaSpec { sections: vec![game.ncas[0].sections[0].clone(), romfs], ..NcaSpec::program(GAME) };
    let package = fixture::pfs0(&game.files());
    let input = folder.write(&format!("out/{GAME:016X}/romfs/game.NSP"), &package);
    let (result, monitor) = run(&job(&folder, vec![input.clone()]));
    result.unwrap();
    assert_eq!(errors(&monitor), ["IsInput"]);
    assert!(std::fs::read(input).unwrap() == package);
}
