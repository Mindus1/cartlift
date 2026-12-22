//! NSP, NSZ, XCI and XCZ: containers with NCAs, tickets and more.

use super::Source;
use super::error::{Error, Result};
use super::keys::{KeySet, TitleKeys};
use super::monitor::Monitor;
use super::nca::{Header, Nca};
use super::ncz::Ncz;
use super::output::{NewFile, TemporaryFolder};
use super::stream::RangeReader;
use libhac::partition::PartitionFs;
use libhac::pfs0::Pfs0Builder;
use libhac::ticket::Ticket;
use libhac::xci::XciRoot;
use libhac::{ReadAt, SubStorage};
use std::fs::File;
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Meta and control NCAs have a few megabytes at most.
const LARGEST_IN_MEMORY: u64 = 64 << 20;
const LARGEST_TICKET: u64 = 1 << 16;

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    offset: u64,
    pub size: u64,
}

impl Entry {
    pub fn has_ending(&self, ending: &str) -> bool {
        self.name.len() >= ending.len()
            && self.name.is_char_boundary(self.name.len() - ending.len())
            && self.name[self.name.len() - ending.len()..].eq_ignore_ascii_case(ending)
    }

    pub fn is_ncz(&self) -> bool {
        self.has_ending(".ncz")
    }

    pub fn is_nca(&self) -> bool {
        self.has_ending(".nca") || self.is_ncz()
    }

    /// The name without its endings, which is the ID of an NCA.
    pub fn id(&self) -> &str {
        self.name.split('.').next().unwrap_or_default()
    }
}

pub struct Package {
    pub path: PathBuf,
    pub entries: Vec<Entry>,
    source: Source,
}

pub fn open_file(path: &Path) -> Result<Source> {
    let file = File::open(path)?;
    let size = file.metadata()?.len();
    Ok(Arc::new(SubStorage::new(file, 0, size)?))
}

impl Package {
    pub fn open(path: &Path) -> Result<Self> {
        let source = open_file(path)?;
        let container = match source.read_vec(0, 4) {
            Ok(magic) if magic == b"PFS0" => PartitionFs::parse_pfs0(&source)?,
            _ => open_card(&source)?,
        };
        let entries = container.entries().iter();
        let entries = entries.map(|e| Entry { name: e.name.clone(), offset: e.offset, size: e.size }).collect();
        Ok(Self { path: path.to_path_buf(), entries, source })
    }

    pub fn read(&self, entry: &Entry) -> Result<Source> {
        Ok(Arc::new(SubStorage::new(self.source.clone(), entry.offset, entry.size)?))
    }

    pub fn reader(&self, entry: &Entry) -> Result<RangeReader> {
        RangeReader::whole(self.read(entry)?)
    }

    /// The title keys that came with the package. A ticket that can't be read is as good as none: the
    /// missing key will be named when it is needed.
    pub fn title_keys(&self, keys: &KeySet) -> TitleKeys {
        let tickets = self.entries.iter().filter(|e| e.has_ending(".tik") && e.size <= LARGEST_TICKET);
        tickets
            .filter_map(|entry| {
                let ticket = Ticket::parse(&self.read(entry).ok()?.read_vec(0, entry.size as usize).ok()?).ok()?;
                Some((ticket.rights_id, ticket.title_key(&keys.console)?))
            })
            .collect()
    }

    /// The header of an NCA is readable in an NCZ, too.
    pub fn header(&self, entry: &Entry, keys: &KeySet) -> Result<Header> {
        Header::read(&self.read(entry)?, keys)
    }

    /// Opens a small NCA. If it is compressed, it is unpacked into memory.
    pub fn small_nca(&self, entry: &Entry, keys: &KeySet, titles: &TitleKeys) -> Result<Nca> {
        let source = self.read(entry)?;
        if !entry.is_ncz() {
            return Nca::open(source, keys, titles);
        }
        let ncz = Ncz::open(source)?;
        if ncz.nca_size() > LARGEST_IN_MEMORY {
            return Err(Error::damaged("a small NCA is huge"));
        }
        let mut data = Vec::new();
        ncz.unpack(true, &mut data, &Monitor::default())?;
        Nca::open(Arc::new(data), keys, titles)
    }

    /// Opens any NCA. If it is compressed, it is unpacked into a file in `folder`.
    pub fn nca(&self, entry: &Entry, keys: &KeySet, titles: &TitleKeys, folder: &TemporaryFolder, monitor: &Monitor) -> Result<Nca> {
        let source = self.read(entry)?;
        if !entry.is_ncz() {
            return Nca::open(source, keys, titles);
        }
        let ncz = Ncz::open(source.clone())?;
        let stays_decrypted = ncz.can_stay_decrypted(&Header::read(&source, keys)?);
        let mut file = tempfile_in(folder)?;
        ncz.unpack(!stays_decrypted, &mut file, monitor)?;
        let size = file.stream_position()?;
        let unpacked: Source = Arc::new(SubStorage::new(file, 0, size)?);
        if stays_decrypted { Nca::open_decrypted(unpacked, keys) } else { Nca::open(unpacked, keys, titles) }
    }
}

/// The folder is only ours, so any free name will do.
fn tempfile_in(folder: &TemporaryFolder) -> Result<File> {
    let mut options = File::options();
    options.read(true).write(true).create_new(true);
    let number = std::fs::read_dir(folder.path())?.count();
    Ok(options.open(folder.path().join(number.to_string()))?)
}

/// The partition of a game card that holds the game.
fn open_card(source: &Source) -> Result<PartitionFs> {
    let card = match XciRoot::parse(source) {
        Err(libhac::Error::InvalidMagic(_) | libhac::Error::OutOfRange(_)) => return Err(Error::UnknownFile),
        card => card?,
    };
    let secure = card.root.find("secure").ok_or(Error::NothingInside)?;
    Ok(card.partition(source, secure)?)
}

/// Writes an NSP. The names may still change while it is written, their lengths may not.
pub struct PackageWriter {
    file: NewFile,
    data_at: u64,
    entries: Vec<(String, u64)>,
}

impl PackageWriter {
    pub fn create(target: &Path, names: &[String]) -> Result<Self> {
        let mut file = NewFile::create(target)?;
        let data_at = header(names.iter().map(|name| (name.as_str(), 0))).len() as u64;
        file.seek(SeekFrom::Start(data_at))?;
        Ok(Self { file, data_at, entries: Vec::new() })
    }

    /// Adds an entry whose content `write` writes. Its name may depend on that.
    pub fn add(&mut self, write: impl FnOnce(&mut NewFile) -> Result<String>) -> Result<()> {
        let start = self.file.stream_position()?;
        let name = write(&mut self.file)?;
        let size = self.file.stream_position()? - start;
        self.entries.push((name, size));
        Ok(())
    }

    pub fn finish(mut self) -> Result<()> {
        let header = header(self.entries.iter().map(|(name, size)| (name.as_str(), *size)));
        if header.len() as u64 != self.data_at {
            return Err(Error::Internal);
        }
        self.file.seek(SeekFrom::Start(0))?;
        self.file.write_all(&header)?;
        self.file.finish()
    }

    /// What was written since `start`, to look at it again.
    pub fn written(&mut self) -> Result<Source> {
        let (_, size) = self.entries.last().ok_or(Error::Internal)?;
        let end = self.file.stream_position()?;
        Ok(Arc::new(SubStorage::new(self.file.file().try_clone()?, end - size, *size)?))
    }
}

fn header<'a>(entries: impl Iterator<Item = (&'a str, u64)>) -> Vec<u8> {
    let mut builder = Pfs0Builder::new();
    entries.for_each(|(name, size)| {
        builder.add_file(name, size);
    });
    builder.to_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fixture::{self, TitleSpec};

    #[test]
    fn nsp_and_xci_hold_the_same_files() {
        let folder = fixture::folder("containers");
        let files = TitleSpec::game().encrypted_for(3, true).files();
        for (name, data) in [("a.nsp", fixture::pfs0(&files)), ("a.xci", fixture::xci(&files))] {
            let package = Package::open(&folder.write(name, data)).unwrap();
            let read = |entry: &Entry| package.read(entry).unwrap().read_vec(0, entry.size as usize).unwrap();
            let found: Vec<_> = package.entries.iter().map(|entry| (entry.name.clone(), read(entry))).collect();
            assert!(found == files, "{name}");
            assert_eq!(package.title_keys(fixture::keys()).len(), 1);
        }
    }

    #[test]
    fn other_files_are_not_packages() {
        let folder = fixture::folder("other-files");
        for content in [vec![], vec![0; 3], vec![7; 0x3000]] {
            let path = folder.write("x.nsp", content);
            assert!(matches!(Package::open(&path), Err(Error::UnknownFile)));
        }
        let mut cut = fixture::pfs0(&TitleSpec::game().files());
        cut.truncate(cut.len() / 2);
        assert!(matches!(Package::open(&folder.write("x.nsp", cut)), Err(Error::Damaged(_))));
        assert!(matches!(Package::open(&folder.join("gone.nsp")), Err(Error::Io(_))));
    }

    #[test]
    fn a_written_package_can_be_opened() {
        let folder = fixture::folder("writer");
        let target = folder.join("new.nsp");
        let mut writer = PackageWriter::create(&target, &["a.nca".into(), "bb.tik".into()]).unwrap();
        for (name, content) in [("c.nca", "one"), ("dd.tik", "three")] {
            writer
                .add(|file| {
                    file.write_all(content.as_bytes())?;
                    Ok(name.into())
                })
                .unwrap();
            assert_eq!(writer.written().unwrap().read_vec(0, content.len()).unwrap(), content.as_bytes());
        }
        assert!(!target.exists());
        writer.finish().unwrap();
        let package = Package::open(&target).unwrap();
        let sizes: Vec<_> = package.entries.iter().map(|entry| (entry.name.as_str(), entry.size)).collect();
        assert_eq!(sizes, [("c.nca", 3), ("dd.tik", 5)]);
    }

    #[test]
    fn endings_are_compared_without_case_and_without_panic() {
        let entry = |name: &str| Entry { name: name.into(), offset: 0, size: 0 };
        assert!(entry("AB.NCZ").is_ncz() && entry("AB.cnmt.nca").is_nca());
        assert!(!entry("é").is_nca() && !entry("aé.nca2").is_nca() && !entry("").is_nca());
        assert_eq!(entry("ab.cnmt.nca").id(), "ab");
    }
}
