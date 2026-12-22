use super::*;
use crate::engine::fixture::{self, DLC, File, GAME, REQUIRED_VERSION, TitleSpec, nca_file};
use crate::engine::nca::ContentType;
use crate::engine::titles::read_titles;
use crate::engine::{ncz, stream::RangeReader};
use libhac::ReadAt;
use std::io::Read;
use std::sync::Arc;

fn lower(files: Vec<PathBuf>, folder: &Path, generation: u8, lower_required_version: bool) -> (Result<()>, Monitor) {
    let firmware = Firmware::of_generation(generation).unwrap();
    let job = Lower { files, folder: folder.to_path_buf(), firmware, lower_required_version };
    let monitor = Monitor::default();
    (job.run(Some(fixture::keys()), &monitor), monitor)
}

struct Lowered {
    package: Package,
    folder: fixture::Folder,
}

fn lowered(files: &[File], generation: u8, lower_required_version: bool) -> Lowered {
    let folder = fixture::folder("lower");
    let input = folder.write("Game.nsp", fixture::pfs0(files));
    let (result, monitor) = lower(vec![input], &folder.join("out"), generation, lower_required_version);
    result.unwrap();
    assert_eq!(monitor.report().problems, 0, "{:?}", monitor.report().log);
    assert_eq!(monitor.progress(), 1.0);
    Lowered { package: Package::open(&folder.join("out/Game.nsp")).unwrap(), folder }
}

impl Lowered {
    fn read(&self, entry: &Entry) -> Vec<u8> {
        self.package.read(entry).unwrap().read_vec(0, entry.size as usize).unwrap()
    }

    fn headers(&self) -> Vec<(ContentType, u8, bool)> {
        let ncas = self.package.entries.iter().filter(|entry| entry.is_nca());
        ncas.map(|entry| {
            let header = self.package.header(entry, fixture::keys()).unwrap();
            (header.content_type(), header.key_generation(), header.rights_id().is_zero())
        })
        .collect()
    }

    fn cnmt(&self) -> libhac::cnmt::Cnmt {
        let entry = self.package.entries.iter().find(|entry| entry.has_ending(".cnmt.nca")).unwrap();
        let nca = self.package.small_nca(entry, fixture::keys(), &TitleKeys::new()).unwrap();
        // Only readable if all hashes fit.
        let content = nca.content(&nca.section(0).unwrap().unwrap(), None).unwrap();
        let mut bytes = Vec::new();
        RangeReader::whole(content).unwrap().read_to_end(&mut bytes).unwrap();
        let files = libhac::partition::PartitionFs::parse_pfs0(&bytes).unwrap();
        let file = &files.entries()[0];
        libhac::cnmt::Cnmt::parse(&bytes[file.offset as usize..][..file.size as usize]).unwrap()
    }

    /// Names, hashes in the cnmt and the hash above the hash table all say the same as the content.
    fn assert_consistent(&self) {
        let cnmt = self.cnmt();
        for entry in self.package.entries.iter().filter(|entry| entry.is_nca()) {
            let hash: [u8; 32] = Sha256::digest(self.read(entry)).into();
            assert_eq!(entry.id(), to_hex(&hash[..16]));
            if !entry.has_ending(".cnmt.nca") {
                let listed = cnmt.content_entries.iter().find(|content| content.hash == hash).unwrap();
                assert_eq!((to_hex(&listed.nca_id.0).as_str(), listed.size), (entry.id(), entry.size));
            }
        }
        let meta = self.package.entries.iter().find(|entry| entry.has_ending(".cnmt.nca")).unwrap();
        let header = self.package.header(meta, fixture::keys()).unwrap();
        let nca = self.package.small_nca(meta, fixture::keys(), &TitleKeys::new()).unwrap();
        let data = nca.data(&nca.section(0).unwrap().unwrap(), None).unwrap();
        let table = data.read_vec(0, header.section(0)[0x38] as usize).unwrap();
        assert_eq!(header.section(0)[0x08..0x28], Sha256::digest(table)[..]);
    }
}

fn required(cnmt: &libhac::cnmt::Cnmt) -> u32 {
    match cnmt.extended_header {
        libhac::cnmt::ExtendedHeader::Application { required_system_version, .. } => required_system_version,
        libhac::cnmt::ExtendedHeader::Patch { required_system_version, .. } => required_system_version,
        _ => panic!("no required version"),
    }
}

#[test]
fn a_game_with_a_ticket_gets_along_without_it() {
    let mut files = TitleSpec::game().encrypted_for(10, true).files();
    files.push(("x.cert".into(), vec![1]));
    files.push(("y.cnmt.xml".into(), vec![2]));
    files.push(("icon.jpg".into(), vec![3]));
    let result = lowered(&files, 5, true);
    assert_eq!(result.headers(), [(ContentType::Program, 5, true), (ContentType::Control, 5, true), (ContentType::Meta, 5, true)]);
    let others: Vec<_> = result.package.entries.iter().filter(|e| !e.is_nca()).map(|e| e.name.as_str()).collect();
    assert_eq!(others, ["icon.jpg"]);
    result.assert_consistent();
    assert_eq!(required(&result.cnmt()), 5 << 26);
}

#[test]
fn the_content_stays_the_same() {
    let files = TitleSpec::game().encrypted_for(10, true).files();
    let result = lowered(&files, 4, false);
    assert_eq!(required(&result.cnmt()), REQUIRED_VERSION);
    for (entry, (_, before)) in result.package.entries.iter().zip([&files[0], &files[1]]) {
        assert!(result.read(entry)[0xC00..] == before[0xC00..]);
    }
    // It can be extracted without any ticket.
    let (titles, _) = read_titles(&result.package, fixture::keys(), &TitleKeys::new()).unwrap();
    assert_eq!((titles[0].id, titles[0].missing.len()), (GAME, 0));
    let program = &result.package.entries[titles[0].program.unwrap()];
    let nca = result.package.small_nca(program, fixture::keys(), &TitleKeys::new()).unwrap();
    let romfs = nca.content(&nca.section(1).unwrap().unwrap(), None).unwrap();
    romfs.read_vec(0, romfs.size().unwrap() as usize).unwrap();
}

#[test]
fn what_is_old_enough_is_copied_and_the_version_is_never_raised() {
    let files = TitleSpec::game().encrypted_for(3, false).files();
    let result = lowered(&files, 12, false);
    let found: Vec<File> = result.package.entries.iter().map(|e| (e.name.clone(), result.read(e))).collect();
    assert!(found == files);
    // 0x4000_0000 is 16.0.0. Generation 12 asks for 12.1.0.
    let result = lowered(&files, 12, true);
    assert_eq!(required(&result.cnmt()), Firmware::of_generation(12).unwrap().system_version());
    result.assert_consistent();
    // Once more, with a firmware between: nothing is raised.
    let again: Vec<File> = result.package.entries.iter().map(|e| (e.name.clone(), result.read(e))).collect();
    let raised = Firmware { generation: 12, version: (13, 0, 0) };
    let folder = fixture::folder("raise");
    let input = folder.write("a.nsp", fixture::pfs0(&again));
    let out = folder.join("out");
    let job = Lower { files: vec![input], folder: out.clone(), firmware: raised, lower_required_version: true };
    job.run(Some(fixture::keys()), &Monitor::default()).unwrap();
    assert!(std::fs::read(out.join("a.nsp")).unwrap() == std::fs::read(result.folder.join("out/Game.nsp")).unwrap());
}

#[test]
fn a_compressed_dlc_becomes_a_plain_one() {
    let mut files = TitleSpec::dlc(DLC, 0, &[("/dlc.bin", &[1; 20_000])]).encrypted_for(9, true).files();
    let expected = lowered(&files, 8, true);
    let titles = TitleSpec::dlc(DLC, 0, &[("/dlc.bin", &[1; 20_000])]).encrypted_for(9, true);
    let rights = TitleKeys::from([(titles.ncas[0].rights_id(), titles.ncas[0].sealed_title_key())]);
    let nca = Nca::open(Arc::new(files[0].1.clone()), fixture::keys(), &rights).unwrap();
    let mut packed = Vec::new();
    ncz::pack(&nca, 3, &mut packed, &Monitor::default()).unwrap();
    files[0] = (files[0].0.replace(".nca", ".ncz"), packed);
    let result = lowered(&files, 8, true);
    let all =
        |result: &Lowered| -> Vec<File> { result.package.entries.iter().map(|entry| (entry.name.clone(), result.read(entry))).collect() };
    assert!(all(&result) == all(&expected));
    result.assert_consistent();
}

#[test]
fn several_titles_in_a_card_image() {
    let folder = fixture::folder("lower-xci");
    let game = TitleSpec::game().encrypted_for(6, false);
    let update = TitleSpec::update(&TitleSpec::game(), 0x10000, &[("/hello.txt", b"new")]).encrypted_for(12, true);
    let input = folder.write("Both.xci", fixture::xci(&fixture::joined(&[&game, &update])));
    let (result, monitor) = lower(vec![input], &folder, 5, true);
    result.unwrap();
    assert_eq!(monitor.report().problems, 0);
    let package = Package::open(&folder.join("Both.nsp")).unwrap();
    let (titles, _) = read_titles(&package, fixture::keys(), &TitleKeys::new()).unwrap();
    assert!(titles.len() == 2 && titles.iter().all(|title| title.missing.is_empty()));
}

#[test]
fn missing_keys_stop_it_before_anything_is_written() {
    let folder = fixture::folder("lower-keys");
    let input = folder.write("a.nsp", fixture::pfs0(&TitleSpec::game().files()));
    let (result, _) = lower(vec![input], &folder.join("out"), 13, true);
    assert!(matches!(result, Err(Error::MissingKey(name)) if name == "key_area_key_application_0c"));
    assert!(!folder.join("out").exists());
    // Newer than the keys: this one fails, and nothing is left of it.
    let mut files = TitleSpec::game().files();
    files[0] = nca_file(fixture::NcaSpec { generation: 30, ..fixture::NcaSpec::program(GAME) }.build(), ".nca");
    let newer = folder.write("b.nsp", fixture::pfs0(&files));
    let (result, monitor) = lower(vec![newer], &folder.join("out"), 5, true);
    result.unwrap();
    assert!(matches!(monitor.report().first_problems().next().unwrap().error, Error::MissingKey(_)));
    assert_eq!(std::fs::read_dir(folder.join("out")).unwrap().count(), 0);
}

#[test]
fn a_crafted_meta_is_an_error() {
    let folder = fixture::folder("lower-crafted");
    let good = TitleSpec::game().encrypted_for(6, false).files();
    // The content of the meta NCA begins behind one block with hashes.
    let content = 0xE00..0xF00;
    for at in (0xC00..good[2].1.len()).step_by(8) {
        let mut files = good.clone();
        files[2].1[at] ^= 0xFF;
        let input = folder.write("a.nsp", fixture::pfs0(&files));
        let (result, monitor) = lower(vec![input], &folder.join("out"), 4, true);
        result.unwrap();
        assert!(monitor.report().problems > 0 || !content.contains(&at), "{at:#x}");
    }
}

#[test]
fn damage_is_not_hidden_behind_a_new_hash() {
    let folder = fixture::folder("lower-damage");
    let mut files = TitleSpec::game().encrypted_for(6, false).files();
    let last = files[0].1.len() - 1;
    files[0].1[last] ^= 1;
    let input = folder.write("a.nsp", fixture::pfs0(&files));
    let (result, monitor) = lower(vec![input], &folder.join("out"), 4, true);
    result.unwrap();
    assert!(matches!(monitor.report().first_problems().next().unwrap().error, Error::Damaged(_)));
    assert_eq!(std::fs::read_dir(folder.join("out")).unwrap().count(), 0);
}

#[test]
fn a_changed_nca_has_to_be_listed() {
    let folder = fixture::folder("lower-unlisted");
    let mut files = TitleSpec::game().encrypted_for(6, false).files();
    files[0].0 = "program.nca".into();
    let renamed = folder.write("a.nsp", fixture::pfs0(&files));
    let without_meta = folder.write("b.nsp", fixture::pfs0(&TitleSpec::game().encrypted_for(6, false).bare()));
    let (result, monitor) = lower(vec![renamed, without_meta], &folder.join("out"), 4, true);
    result.unwrap();
    let report = monitor.report();
    assert_eq!((report.problems, report.results.len()), (2, 0));
}
