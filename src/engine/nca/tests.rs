use super::*;
use crate::engine::fixture::{self, NcaSpec, SectionSpec};
use libhac::ReadAt;
use libhac::romfs::RomFs;

const LONG: &[u8] = &[0x5A; 3000];

fn open(sections: Vec<SectionSpec>) -> Nca {
    let nca = NcaSpec::new(0, 1, sections).build();
    Nca::open(shared(nca), fixture::keys(), &TitleKeys::new()).unwrap()
}

fn section(nca: &Nca, index: usize) -> Section {
    nca.section(index).unwrap().unwrap()
}

fn all(source: &Source) -> Vec<u8> {
    source.read_vec(0, source.size().unwrap() as usize).unwrap()
}

/// Every file with its content, read in small steps to cross all borders.
fn files(source: &Source) -> Vec<(String, Vec<u8>)> {
    let files = RomFs::open(source).unwrap().files().unwrap();
    let read = |offset: u64, size: u64| -> Vec<u8> {
        (0..size).step_by(7).flat_map(|at| source.read_vec(offset + at, (size - at).min(7) as usize).unwrap()).collect()
    };
    let mut out: Vec<_> = files.iter().map(|file| (file.path.clone(), read(file.offset, file.size))).collect();
    out.sort();
    out
}

fn expected(files: &[(&str, &[u8])]) -> Vec<(String, Vec<u8>)> {
    let mut out: Vec<_> = files.iter().map(|(name, data)| (name.to_string(), data.to_vec())).collect();
    out.sort();
    out
}

#[test]
fn plain_and_encrypted_sections_read_the_same() {
    let game: [(&str, &[u8]); 2] = [("/a.bin", b"content"), ("/sub/b.bin", LONG)];
    for kind in [1, 3] {
        let nca = open(vec![SectionSpec::romfs(&game).encryption(kind)]);
        let section = section(&nca, 0);
        assert_eq!(section.file_system, FileSystem::RomFs);
        assert_eq!(files(&nca.content(&section, None).unwrap()), expected(&game));
        assert!(nca.section(1).unwrap().is_none());
    }
}

#[test]
fn an_update_is_merged_with_the_game() {
    let game: [(&str, &[u8]); 2] = [("/a.bin", b"old content here"), ("/sub/b.bin", LONG)];
    let update: [(&str, &[u8]); 3] = [("/a.bin", b"new content here"), ("/new.bin", b"added"), ("/sub/b.bin", LONG)];
    let game = SectionSpec::romfs(&game);
    let patch = SectionSpec::romfs(&update).patching(&game);
    let (game, patch) = (open(vec![game]), open(vec![patch]));
    let section_of_patch = section(&patch, 0);
    assert!(section_of_patch.is_patch());
    let base = game.data(&section(&game, 0), None).unwrap();
    assert_eq!(files(&patch.content(&section_of_patch, Some(base)).unwrap()), expected(&update));
    assert!(matches!(patch.content(&section_of_patch, None), Err(Error::GameMissing)));
}

#[test]
fn a_sparse_section_has_zeros_where_something_is_missing() {
    let whole = SectionSpec::romfs(&[("/a.bin", b"content"), ("/b.bin", LONG)]);
    let full = whole.data.clone();
    let nca = open(vec![whole.sparse(vec![0..0x200, 0x400..0x600])]);
    let mut raw = vec![0; full.len()];
    section(&nca, 0).sparse.as_ref().unwrap();
    all(&nca.data(&section(&nca, 0), None).unwrap()).iter().enumerate().for_each(|(i, byte)| raw[i] = *byte);
    assert_eq!(raw[..0x200], full[..0x200]);
    assert_eq!(raw[0x400..0x600], full[0x400..0x600]);
    assert_ne!(raw[0x600..0x700], full[0x600..0x700]);
}

#[test]
fn a_compressed_file_system_is_unpacked() {
    let noise: Vec<u8> = (0..6000u32).map(|i| ((i * i) >> 3) as u8).collect();
    let game: [(&str, &[u8]); 3] = [("/a.bin", b"content"), ("/b.bin", LONG), ("/noise.bin", &noise)];
    let nca = open(vec![SectionSpec::compressed_romfs(&game)]);
    assert_eq!(files(&nca.content(&section(&nca, 0), None).unwrap()), expected(&game));
}

#[test]
fn a_missing_key_is_named_only_when_it_is_needed() {
    let spec = NcaSpec { generation: 30, ..NcaSpec::program(1) };
    let nca = Nca::open(shared(spec.build()), fixture::keys(), &TitleKeys::new()).unwrap();
    let Err(Error::MissingKey(name)) = nca.content(&section(&nca, 0), None) else { panic!("no key, no content") };
    assert_eq!(name, "key_area_key_application_1d");
}

#[test]
fn a_section_that_ends_behind_the_file_is_damage() {
    let mut nca = NcaSpec::program(1).build();
    nca.truncate(0x4400);
    let nca = Nca::open(shared(nca), fixture::keys(), &TitleKeys::new()).unwrap();
    assert!(matches!(nca.content(&section(&nca, 1), None), Err(Error::Damaged(_))));
}

/// Whatever a header says, the answer is an error and no panic.
#[test]
fn crafted_section_headers_are_survived() {
    let game = SectionSpec::romfs(&[("/a.bin", b"old content here"), ("/b.bin", LONG)]);
    let patch = SectionSpec::romfs(&[("/a.bin", b"new content here"), ("/b.bin", LONG)]).patching(&game);
    let compressed = SectionSpec::compressed_romfs(&[("/b.bin", LONG)]);
    let sparse = SectionSpec::romfs(&[("/b.bin", LONG)]).sparse(vec![0..0x200, 0x400..0x600]);
    for spec in [game, patch, compressed, sparse] {
        for at in (2..0x190).step_by(1) {
            for value in [0u8, 1, 0x7F, 0xFF] {
                let mut crafted = spec.clone();
                crafted.header[at] = value;
                let nca = open(vec![crafted]);
                let Ok(Some(section)) = nca.section(0) else { continue };
                let base = shared(vec![0u8; 0x4000]);
                let Ok(content) = nca.content(&section, Some(base)) else { continue };
                let _ = content.read_vec(0, 0x100);
                let _ = RomFs::open(&content).and_then(|romfs| romfs.files());
            }
        }
    }
}
