use super::nca::{NcaSpec, SectionSpec};
use crate::engine::keys::to_hex;
use nxformat_packer::import::structures::NpdmProfile;
use nxformat_packer::import::synthetic;
use sha2::{Digest, Sha256};

pub type File = (String, Vec<u8>);

pub const GAME: u64 = 0x0100_ABCD_0000_2000;
pub const UPDATE: u64 = GAME + 0x800;
pub const DLC: u64 = GAME + 0x1001;

pub fn pfs0(files: &[File]) -> Vec<u8> {
    let mut builder = libhac::pfs0::Pfs0Builder::new();
    files.iter().for_each(|(name, data)| {
        builder.add_file(name.as_str(), data.len() as u64);
    });
    files.iter().fold(builder.to_bytes(), |mut out, (_, data)| {
        out.extend_from_slice(data);
        out
    })
}

fn hfs0(files: &[File]) -> Vec<u8> {
    let names: Vec<u8> = files.iter().flat_map(|(name, _)| [name.as_bytes(), &[0]].concat()).collect();
    let mut out = [&b"HFS0"[..], &(files.len() as u32).to_le_bytes(), &(names.len() as u32).to_le_bytes(), &[0; 4]].concat();
    let (mut offset, mut name_at) = (0u64, 0u32);
    for (name, data) in files {
        out.extend(offset.to_le_bytes());
        out.extend((data.len() as u64).to_le_bytes());
        out.extend(name_at.to_le_bytes());
        out.extend([0; 0x2C]);
        offset += data.len() as u64;
        name_at += name.len() as u32 + 1;
    }
    out.extend(names);
    files.iter().for_each(|(_, data)| out.extend_from_slice(data));
    out
}

/// A game card image whose `secure` partition holds the files.
pub fn xci(files: &[File]) -> Vec<u8> {
    let root = hfs0(&[("update".into(), hfs0(&[])), ("secure".into(), hfs0(files))]);
    let mut out = vec![0; 0x200];
    out[0x100..0x104].copy_from_slice(b"HEAD");
    out[0x130..0x138].copy_from_slice(&0x200u64.to_le_bytes());
    out.extend(root);
    out
}

/// Valid enough for nxformat's checks.
pub fn npdm(program: u64) -> Vec<u8> {
    synthetic::npdm(program, NpdmProfile::MetaAcid2048V1)
}

pub fn nso(build: u8) -> Vec<u8> {
    synthetic::nso(build, true)
}

pub fn nacp(name: &str, version: &str) -> Vec<u8> {
    let mut nacp = vec![0; 0x4000];
    nacp[..name.len()].copy_from_slice(name.as_bytes());
    nacp[0x200..0x209].copy_from_slice(b"Publisher");
    nacp[0x3060..0x3060 + version.len()].copy_from_slice(version.as_bytes());
    nacp
}

/// Not a picture, but it begins like one.
pub const ICON: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 3];

pub fn control(title_id: u64, name: &str, version: &str) -> NcaSpec {
    let nacp = nacp(name, version);
    let files: [(&str, &[u8]); 2] = [("/control.nacp", &nacp), ("/icon_AmericanEnglish.dat", ICON)];
    NcaSpec::new(2, title_id, vec![SectionSpec::romfs(&files)])
}

pub fn data(title_id: u64, files: &[(&str, &[u8])]) -> NcaSpec {
    NcaSpec::new(5, title_id, vec![SectionSpec::romfs(files)])
}

/// The files of one title: its NCAs, the meta NCA that lists them and a ticket if one is needed.
pub struct TitleSpec {
    pub kind: u8,
    pub id: u64,
    pub version: u32,
    pub ncas: Vec<NcaSpec>,
}

pub const REQUIRED_VERSION: u32 = 0x4000_0000;

impl TitleSpec {
    pub fn game() -> Self {
        let ncas = vec![NcaSpec::program(GAME), control(GAME, "Test Game", "1.0.0")];
        Self { kind: 0x80, id: GAME, version: 0, ncas }
    }

    /// An update with a complete ExeFS and a RomFS that patches the one of `game`.
    pub fn update(game: &TitleSpec, version: u32, romfs: &[(&str, &[u8])]) -> Self {
        let exefs = SectionSpec::pfs0(&[("main", b"the new program"), ("main.npdm", &npdm(GAME))]);
        let romfs = SectionSpec::romfs(romfs).patching(&game.ncas[0].sections[1]);
        let program = NcaSpec { sdk_version: 0x0A00_0000, ..NcaSpec::new(0, GAME, vec![exefs, romfs]) };
        let control = control(GAME, "Test Game", &format!("1.{}.0", version >> 16));
        let control = NcaSpec { sdk_version: 0x0A00_0000, ..control };
        Self { kind: 0x81, id: UPDATE, version, ncas: vec![program, control] }
    }

    pub fn dlc(id: u64, version: u32, files: &[(&str, &[u8])]) -> Self {
        Self { kind: 0x82, id, version, ncas: vec![data(id, files)] }
    }

    pub fn encrypted_for(mut self, generation: u8, ticket: bool) -> Self {
        for nca in &mut self.ncas {
            nca.generation = generation;
            nca.ticket = ticket && nca.content_type == 0 || ticket && nca.content_type == 5;
        }
        self
    }

    /// Without the meta NCA.
    pub fn bare(&self) -> Vec<File> {
        let mut files: Vec<File> = self.ncas.iter().map(|spec| nca_file(spec.build(), ".nca")).collect();
        let tickets = self.ncas.iter().filter(|spec| spec.ticket).take(1);
        files.extend(tickets.map(|spec| (format!("{}.tik", to_hex(&spec.rights_id().0)), ticket(spec))));
        files
    }

    pub fn files(&self) -> Vec<File> {
        let mut files = self.bare();
        let meta = self.meta(&files);
        files.insert(self.ncas.len(), nca_file(meta.build(), ".cnmt.nca"));
        files
    }

    fn meta(&self, files: &[File]) -> NcaSpec {
        let contents: Vec<_> = self.ncas.iter().zip(files).map(|(spec, (_, data))| (spec.content_type, data)).collect();
        let cnmt = cnmt(self.kind, self.id, self.version, &contents);
        let generation = self.ncas.last().map_or(1, |spec| spec.generation);
        let section = SectionSpec::pfs0(&[("Title.cnmt", &cnmt)]);
        NcaSpec { generation, start: 0xC00, ..NcaSpec::new(1, self.id, vec![section]) }
    }
}

pub fn nca_file(data: Vec<u8>, ending: &str) -> File {
    (format!("{}{ending}", to_hex(&Sha256::digest(&data)[..16])), data)
}

fn cnmt(kind: u8, id: u64, version: u32, contents: &[(u8, &Vec<u8>)]) -> Vec<u8> {
    let mut out = [&id.to_le_bytes()[..], &version.to_le_bytes(), &[kind, 0, 0x10, 0]].concat();
    out.extend((contents.len() as u16).to_le_bytes());
    out.resize(0x20, 0);
    let related = if kind == 0x80 { id + 0x800 } else { GAME };
    out.extend(related.to_le_bytes());
    out.extend((if kind == 0x82 { 0 } else { REQUIRED_VERSION }).to_le_bytes());
    out.extend([0; 4]);
    for (content_type, data) in contents {
        let hash = Sha256::digest(data);
        out.extend(hash);
        out.extend(&hash[..16]);
        out.extend(&(data.len() as u64).to_le_bytes()[..6]);
        // Numbered in another way than in the header of an NCA.
        out.extend([[1u8, 0, 3, 4, 2, 2][usize::from(*content_type)], 0]);
    }
    out.extend([0xDD; 0x20]);
    out
}

fn ticket(spec: &NcaSpec) -> Vec<u8> {
    let revision = spec.generation.saturating_sub(1);
    let key = spec.sealed_title_key();
    libhac::ticket::Ticket::create(revision, spec.rights_id(), &key, vec![0xFF; 0x100]).to_bytes()
}

pub fn joined(titles: &[&TitleSpec]) -> Vec<File> {
    titles.iter().flat_map(|title| title.files()).collect()
}

/// A game that needs no keys.
pub fn small_nup(target: &std::path::Path) -> std::path::PathBuf {
    use crate::engine::nup::{Contents, FolderFile, NupWriter};
    let source = target.with_extension("content");
    std::fs::write(&source, "x").unwrap();
    let files = vec![FolderFile { path: "romfs/file".into(), source, size: 1 }];
    let game = Contents { kind: crate::engine::titles::Kind::Game, id: GAME + 0x10000, version: 0, is_alone: false, files };
    NupWriter::write(target, &[game], false, &Default::default()).unwrap();
    target.to_path_buf()
}
