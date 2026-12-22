use super::*;
use crate::engine::error::Error;
use crate::engine::fixture::{self, DLC, Folder, GAME, UPDATE};
use crate::engine::monitor::Monitor;
use std::io::Read;

fn contents(folder: &Folder, kind: Kind, id: u64, files: &[(&str, &[u8])]) -> Contents {
    let files = files.iter().map(|(path, data)| {
        let source = folder.write(&format!("{id:x}/{path}"), data);
        FolderFile { path: path.to_string(), source, size: data.len() as u64 }
    });
    Contents { kind, id, version: 3, is_alone: false, files: files.collect() }
}

fn read_all(nup: &Nup, package: &NupPackage) -> Vec<(String, Vec<u8>)> {
    let read = |file: &NupFile| {
        let mut data = Vec::new();
        nup.reader(file).unwrap().read_to_end(&mut data).unwrap();
        assert_eq!(data.len() as u64, file.size);
        data
    };
    let mut files: Vec<_> = package.files.iter().map(|file| (file.path.clone(), read(file))).collect();
    files.sort();
    files
}

fn noise(size: usize) -> Vec<u8> {
    let mut state = 1u32;
    let next = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 24) as u8
    };
    std::iter::repeat_with(next).take(size).collect()
}

fn sample(folder: &Folder) -> Vec<Contents> {
    let nacp = fixture::nacp("Test Game", "1.0.0");
    // One that compresses well and one that doesn't, both too large for the memory.
    let (flat, noisy) = (vec![5; (17 << 20) + 3], noise((16 << 20) + 5));
    vec![
        contents(
            folder,
            Kind::Game,
            GAME,
            &[
                ("exefs/main", &fixture::nso(1)),
                ("exefs/main.npdm", &fixture::npdm(GAME)),
                ("romfs/a/deep/file.bin", &[7; 9000]),
                ("romfs/empty", b""),
                ("romfs/flat.bin", &flat),
                ("romfs/noise.bin", &noisy),
                ("control/control.nacp", &nacp),
                ("control/icon_German.dat", fixture::ICON),
            ],
        ),
        contents(folder, Kind::Update, UPDATE, &[("romfs/a/deep/file.bin", &[7; 9000]), ("romfs/flat.bin", &flat)]),
        contents(folder, Kind::Dlc, DLC, &[("romfs/dlc", b"x")]),
    ]
}

#[test]
fn everything_comes_back() {
    let folder = fixture::folder("nup");
    let packages = sample(&folder);
    let size: u64 = packages.iter().flat_map(|package| &package.files).map(|file| file.size).sum();
    for compress in [false, true] {
        let target = folder.join("a.nup");
        let monitor = Monitor::default();
        monitor.plan(1);
        let _stage = monitor.stage(1, size);
        NupWriter::write(&target, &packages, compress, &monitor).unwrap();
        assert_eq!(monitor.progress(), 1.0);
        let nup = Nup::open(&target).unwrap();
        let summary: Vec<_> = nup.packages.iter().map(|p| (p.kind, p.id, p.game, p.version)).collect();
        assert_eq!(summary, [(Kind::Game, GAME, GAME, 3), (Kind::Update, UPDATE, GAME, 3), (Kind::Dlc, DLC, GAME, 3)]);
        for (package, expected) in nup.packages.iter().zip(&packages) {
            let mut files: Vec<_> = expected.files.iter().map(|f| (f.path.clone(), std::fs::read(&f.source).unwrap())).collect();
            files.sort();
            assert!(read_all(&nup, package) == files);
        }
        assert_eq!(nup.packages[0].nacp.as_ref().unwrap().len(), 0x4000);
        assert_eq!(nup.packages[0].icons, [("icon_German.dat".to_owned(), fixture::ICON.to_vec())]);
        // What is in the update, too, is stored once.
        let length = std::fs::metadata(&target).unwrap().len();
        let limit = if compress { 17 << 20 } else { 34 << 20 };
        assert!(length < limit, "{length}");
    }
}

#[test]
fn nxformat_reads_it() {
    let folder = fixture::folder("nup-nxformat");
    let target = folder.join("a.nup");
    NupWriter::write(&target, &sample(&folder), true, &Monitor::default()).unwrap();
    let limits = nxformat_packer::import::ImportLimits::for_nup();
    let info = nxformat_packer::import::inspect_nup(&target, &limits, &Default::default()).unwrap();
    assert_eq!((info.application_id, info.title.as_deref()), (GAME, Some("Test Game")));
    assert_eq!(info.packages.len(), 3);
}

#[test]
fn crafted_files_are_errors() {
    let folder = fixture::folder("nup-crafted");
    let target = folder.join("a.nup");
    let small = contents(&folder, Kind::Game, GAME, &[("exefs/main", b"abc"), ("romfs/a/b", &[1; 900])]);
    NupWriter::write(&target, &[small], true, &Monitor::default()).unwrap();
    let good = std::fs::read(&target).unwrap();
    let toc_size = u64::from_le_bytes(good[0x10..0x18].try_into().unwrap()) as usize;
    for at in 0..HEADER_SIZE + toc_size {
        for value in [0, 0x7F, 0xFF] {
            let mut crafted = good.clone();
            crafted[at] = value;
            // With the right hash, so that more than the hash is tested.
            let hash = sha2::Sha256::digest(&crafted[HEADER_SIZE..HEADER_SIZE + toc_size]);
            crafted[0x18..0x38].copy_from_slice(&hash);
            let Ok(nup) = Nup::open(&folder.write("crafted.nup", crafted)) else { continue };
            for file in nup.packages.iter().flat_map(|package| &package.files) {
                let mut data = Vec::new();
                let _ = nup.reader(file).map(|reader| reader.take(1 << 16).read_to_end(&mut data));
            }
        }
    }
    assert!(matches!(Nup::open(&folder.write("other", [0; 0x100])), Err(Error::UnknownFile)));
}

use sha2::Digest;
