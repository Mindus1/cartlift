use super::*;
use crate::engine::fixture::{self, DLC, File, Folder, GAME, TitleSpec, UPDATE, files_below};
use crate::engine::nup::Nup;
use crate::engine::package::Package;
use crate::engine::titles::Kind;

fn run(inputs: &[PathBuf], folder: &Path, target: Target) -> (Result<()>, Monitor) {
    let monitor = Monitor::default();
    let job = Convert { inputs: inputs.to_vec(), folder: folder.to_path_buf(), target };
    (job.run(Some(fixture::keys()), &monitor), monitor)
}

/// Has to work without a problem.
fn convert(input: &Path, folder: &Path, target: Target) -> PathBuf {
    let (result, monitor) = run(&[input.to_path_buf()], folder, target);
    result.unwrap();
    let report = monitor.report();
    assert_eq!(report.problems, 0, "{:?}", report.log);
    drop(report);
    assert!(monitor.progress() > 0.99, "{}", monitor.progress());
    let results = monitor.report().results.clone();
    // Nothing temporary is left.
    assert!(!std::fs::read_dir(folder).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().starts_with('~')));
    results.into_iter().next().unwrap()
}

fn package_files() -> Vec<File> {
    let game = TitleSpec::game().encrypted_for(4, true);
    let update = TitleSpec::update(&TitleSpec::game(), 0x10000, &[("/hello.txt", b"new"), ("/x", &[1; 9000])]);
    let dlc = TitleSpec::dlc(DLC, 0, &[("/dlc.bin", &[2; 9000])]);
    let mut files = fixture::joined(&[&game, &update, &dlc]);
    files.push(("0100.cert".into(), vec![9; 50]));
    files.push(("notes.xml".into(), b"<x/>".to_vec()));
    files
}

fn read_package(path: &Path) -> Vec<File> {
    use libhac::ReadAt;
    let package = Package::open(path).unwrap();
    let read = |entry: &crate::engine::package::Entry| package.read(entry).unwrap().read_vec(0, entry.size as usize).unwrap();
    package.entries.iter().map(|entry| (entry.name.clone(), read(entry))).collect()
}

#[test]
fn nsp_to_nsz_and_back_gives_the_same_bytes() {
    let folder = fixture::folder("nsz");
    let mut files = package_files();
    for (name, content) in [("Game v1.0.nsp", fixture::pfs0(&files)), ("Card v1.0.xci", fixture::xci(&files))] {
        let input = folder.write(name, content);
        let nsz = convert(&input, &folder.join("nsz"), Target::Nsz { level: 5 });
        assert_eq!(nsz.file_name().unwrap().to_str().unwrap(), format!("{}.nsz", &name[..name.len() - 4]));
        let packed: Vec<_> = read_package(&nsz).into_iter().map(|(name, _)| name).filter(|n| n.ends_with("z")).collect();
        // Program and control of the game, control of the update and the DLC. Not the update itself.
        assert_eq!(packed.len(), 4);
        let again = convert(&nsz, &folder.join("nsz-again"), Target::Nsz { level: 1 });
        let back = convert(&again, &folder.join("nsp"), Target::Nsp);
        // The NCAs come first, then tickets, then certificates, then the rest.
        files.sort_by_key(|(name, _)| ["nca", "tik", "cert", "xml"].iter().position(|ending| name.ends_with(ending)));
        assert!(read_package(&back) == files);
    }
}

#[test]
fn a_damaged_nsz_gives_no_nsp() {
    let folder = fixture::folder("damaged");
    let input = folder.write("a.nsp", fixture::pfs0(&TitleSpec::game().files()));
    let nsz = convert(&input, &folder, Target::Nsz { level: 1 });
    let mut data = std::fs::read(&nsz).unwrap();
    // In the part of the first NCZ that is kept as it is.
    data[0x2000] ^= 1;
    let damaged = folder.write("damaged.nsz", data);
    let (result, monitor) = run(&[damaged], &folder.join("out"), Target::Nsp);
    result.unwrap();
    assert_eq!(monitor.report().first_problems().next().unwrap().file, "damaged.nsz");
    assert!(files_below(&folder.join("out")).is_empty());
}

#[test]
fn no_result_replaces_an_input() {
    let folder = fixture::folder("same-name");
    let files = fixture::pfs0(&TitleSpec::game().files());
    let nsp = folder.write("Game.nsp", &files);
    let xci = folder.write("Game.xci", fixture::xci(&TitleSpec::game().files()));
    let (result, _) = run(&[nsp.clone(), xci], &folder, Target::Nsp);
    result.unwrap();
    assert_eq!(folder.names(), ["Game (2).nsp", "Game (3).nsp", "Game.nsp", "Game.xci"]);
    assert!(std::fs::read(nsp).unwrap() == files);
}

#[test]
fn what_does_not_fit_is_told_and_the_rest_goes_on() {
    let folder = fixture::folder("fit");
    let nsp = folder.write("a.nsp", fixture::pfs0(&TitleSpec::game().files()));
    let other = folder.write("b.nsp", "something else");
    let plain = folder.join("plain");
    std::fs::create_dir(&plain).unwrap();
    let (result, monitor) = run(&[other.clone(), plain.clone(), nsp.clone()], &folder.join("out"), Target::Nsp);
    result.unwrap();
    let report = monitor.report();
    assert_eq!((report.problems, report.results.len()), (2, 1));
    assert!(matches!(Target::Nx.check(&nsp), Err(Error::WrongInput)));
    assert!(matches!(Target::Nup.check(&plain), Err(Error::WrongInput)));
    assert!(matches!(Target::Nsp.check(&other), Err(Error::UnknownFile)));
}

/// An extracted game as Cartlift writes it, with programs that nxformat accepts.
fn extracted(folder: &Folder, name: &str) -> PathBuf {
    let write = |path: &str, content: &[u8]| folder.write(&format!("{name}/{path}"), content);
    write("exefs/main", &fixture::nso(1));
    write("exefs/main.npdm", &fixture::npdm(GAME));
    write("romfs/a.txt", b"text");
    write("romfs/sub/b.bin", &[5; 100_000]);
    write("control/control.nacp", &fixture::nacp("Test Game", "1.0.0"));
    write("info.txt", b"not part of the game");
    write(&format!("dlc/{DLC:016X}/dlc.bin"), b"dlc");
    folder.join(name)
}

fn below(folder: &Path, start: &str) -> Vec<File> {
    let files = files_below(folder).into_iter();
    files.filter_map(|(name, data)| Some((name.strip_prefix(start)?.to_owned(), data))).collect()
}

#[test]
fn a_folder_to_nup_to_nx_and_back() {
    let folder = fixture::folder("round");
    let game = extracted(&folder, "My.Game");
    let nup = convert(&game, &folder.join("nup"), Target::Nup);
    assert_eq!(nup.file_name().unwrap(), "My.Game.nup");
    let ids: Vec<_> = Nup::open(&nup).unwrap().packages.iter().map(|p| (p.kind, p.id, p.version)).collect();
    assert_eq!(ids, [(Kind::Game, GAME, 0), (Kind::Dlc, DLC, 0)]);
    let nx = convert(&nup, &folder.join("nx"), Target::Nx);
    let direct = convert(&game, &folder.join("direct"), Target::Nx);
    for nx in [nx, direct] {
        let nup = convert(&nx, &folder.join("back"), Target::Nup);
        let monitor = Monitor::default();
        let out = folder.join("out");
        let labels = ["", "", "", ""];
        let parts = crate::engine::extract::Parts::ALL;
        let job = crate::engine::extract::Extract { files: vec![nup], folder: out.clone(), parts, labels, languages: &[] };
        job.run(None, &monitor).unwrap();
        let again = out.join(format!("{GAME:016X}"));
        for part in ["exefs/", "romfs/", "control/", "dlc/"] {
            assert!(below(&again, part) == below(&game, part), "{part}");
        }
        std::fs::remove_dir_all(&out).unwrap();
    }
}

#[test]
fn a_folder_with_base_updates_and_dlc_versions() {
    let folder = fixture::folder("layout");
    extracted(&folder, "all/base");
    std::fs::rename(folder.join("all/base/dlc"), folder.join("all/unused")).unwrap();
    folder.write("all/updates/65536/exefs/main.npdm", fixture::npdm(GAME));
    folder.write("all/updates/65536/exefs/main", fixture::nso(2));
    folder.write("all/updates/notes/readme.txt", "x");
    folder.write(&format!("all/dlc/{DLC:016x}/7/romfs/x"), "x");
    folder.write("all/dlc/other/x", "x");
    let packages = super::folder::read_folder(&folder.join("all"), &Monitor::default()).unwrap();
    let summary: Vec<_> = packages.iter().map(|p| (p.kind, p.id, p.version, p.is_alone)).collect();
    assert_eq!(summary, [(Kind::Game, GAME, 0, false), (Kind::Update, UPDATE, 65536, false), (Kind::Dlc, DLC, 7, false)]);
    std::fs::remove_dir_all(folder.join("all/base")).unwrap();
    let packages = super::folder::read_folder(&folder.join("all"), &Monitor::default()).unwrap();
    assert_eq!((packages[0].kind, packages[0].is_alone), (Kind::Update, true));
}

#[test]
fn a_game_without_npdm_and_an_output_inside_the_input() {
    let folder = fixture::folder("no-npdm");
    let game = extracted(&folder, "game");
    let (result, _) = run(std::slice::from_ref(&game), &game.join("OUT"), Target::Nup);
    assert!(matches!(result, Err(Error::OutputInsideInput)));
    assert!(!game.join("OUT").exists());
    std::fs::remove_file(game.join("exefs/main.npdm")).unwrap();
    let (result, monitor) = run(&[game], &folder.join("out"), Target::Nup);
    result.unwrap();
    assert!(matches!(monitor.report().first_problems().next().unwrap().error, Error::TitleIdMissing));
}

#[test]
fn a_refusal_of_nxformat_is_passed_on() {
    let folder = fixture::folder("refusal");
    let game = extracted(&folder, "game");
    std::fs::write(game.join("exefs/main"), "not a program").unwrap();
    let (result, monitor) = run(&[game], &folder.join("out"), Target::Nx);
    result.unwrap();
    assert!(matches!(monitor.report().first_problems().next().unwrap().error, Error::Nxformat(_)));
    assert!(files_below(&folder.join("out")).is_empty());
}

#[test]
fn a_cancelled_conversion_leaves_nothing() {
    let folder = fixture::folder("cancelled");
    let game = extracted(&folder, "game");
    let nsp = folder.write("a.nsp", fixture::pfs0(&TitleSpec::game().files()));
    let nup = convert(&game, &folder.join("nup"), Target::Nup);
    for (input, target) in [(&game, Target::Nx), (&nup, Target::Nx), (&game, Target::Nup), (&nsp, Target::Nsz { level: 1 })] {
        let monitor = Monitor::default();
        let job = Convert { inputs: vec![input.clone()], folder: folder.join("out"), target };
        monitor.cancel();
        assert!(matches!(job.run(Some(fixture::keys()), &monitor), Err(Error::Cancelled)), "{target:?}");
        assert_eq!(std::fs::read_dir(folder.join("out")).unwrap().count(), 0);
    }
}

#[test]
fn a_preview_tells_what_will_happen() {
    let folder = fixture::folder("preview");
    let nsp = folder.write("a.nsp", fixture::pfs0(&TitleSpec::game().files()));
    let other = folder.write("b.nsp", "something else");
    let old = folder.write("out/a.nsz", "old");
    let job = Convert { inputs: vec![nsp, other], folder: folder.join("out"), target: Target::Nsz { level: 1 } };
    let previews = job.preview();
    assert_eq!((&previews[0].result, previews[0].replaces, previews[0].trouble.is_none()), (&old, true, true));
    assert_eq!((previews[1].replaces, previews[1].trouble.is_some()), (false, true));

    let game = extracted(&folder, "game");
    let job = Convert { inputs: vec![game.clone()], folder: game.join("romfs"), target: Target::Nup };
    assert!(matches!(job.preview()[0].trouble, Some(Error::OutputInsideInput)));
}

#[test]
fn folders_without_a_version_in_their_name_are_refused() {
    let folder = fixture::folder("no-version");
    for name in ["updates/65536-0100abcd00002000", "updates/1.0.1", &format!("dlc/{DLC:016X}/v0")] {
        let game = extracted(&folder, "game");
        folder.write(&format!("game/{name}/romfs/x"), "x");
        let (result, monitor) = run(std::slice::from_ref(&game), &folder.join("out"), Target::Nup);
        result.unwrap();
        assert!(matches!(monitor.report().first_problems().next().unwrap().error, Error::NoVersion(_)), "{name}");
        assert!(files_below(&folder.join("out")).is_empty());
        std::fs::remove_dir_all(&game).unwrap();
    }
}

/// Other programs compress updates, too. Compressing them again with one counter would make them large.
#[test]
fn an_ncz_that_we_would_not_make_stays_as_it_is() {
    let folder = fixture::folder("foreign-ncz");
    let mut files = TitleSpec::game().files();
    let input = folder.write("a.nsp", fixture::pfs0(&files));
    let packed = read_package(&convert(&input, &folder.join("nsz"), Target::Nsz { level: 1 })).remove(0);
    // Its header now asks for a key that isn't there.
    let mut foreign = packed.1;
    let locked = fixture::NcaSpec { generation: 30, ..fixture::NcaSpec::program(GAME) }.build();
    foreign[..0xC00].copy_from_slice(&locked[..0xC00]);
    files[0] = (packed.0, foreign);
    let input = folder.write("b.nsz", fixture::pfs0(&files));
    let result = convert(&input, &folder.join("again"), Target::Nsz { level: 2 });
    assert!(read_package(&result)[0] == files[0]);
}
