use super::super::Source;
use super::super::control::LANGUAGES;
use super::super::error::{Error, Result};
use super::super::nca::{array_at, u32_at, u64_at};
use super::super::package::open_file;
use super::super::stream::RangeReader;
use super::super::titles::{Kind, game_of_dlc};
use super::*;
use libhac::ReadAt;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};

const LARGEST_TOC: u64 = 1 << 30;
const LARGEST_RECORDS: u64 = 64 << 20;
/// Packages may share folders, so a small table could stand for endless files.
const MOST_NODES: usize = 4_000_000;
const LONGEST_PATH: usize = 4096;
/// Names and records can be shared, too. Real packages stay far below this.
const MOST_BYTES: usize = 512 << 20;

pub struct Nup {
    pub path: PathBuf,
    pub packages: Vec<NupPackage>,
    source: Source,
}

pub struct NupPackage {
    pub kind: Kind,
    pub id: u64,
    pub game: u64,
    pub version: u32,
    /// An update whose files are all there without the game.
    pub is_alone: bool,
    /// With paths like `exefs/main`.
    pub files: Vec<NupFile>,
    pub nacp: Option<Vec<u8>>,
    /// Names as in a control NCA, with their pictures.
    pub icons: Vec<(String, Vec<u8>)>,
}

#[derive(Clone)]
pub struct NupFile {
    pub path: String,
    pub size: u64,
    pub sha256: [u8; 32],
    pub offset: u64,
    stored_size: u64,
    is_compressed: bool,
}

impl NupPackage {
    /// The files of one folder, with paths inside it.
    pub fn folder<'a>(&'a self, folder: &'a str) -> impl Iterator<Item = (&'a str, &'a NupFile)> {
        self.files.iter().filter_map(move |file| Some((file.path.strip_prefix(folder)?.strip_prefix('/')?, file)))
    }

    pub fn has(&self, folder: &str) -> bool {
        self.folder(folder).next().is_some()
    }
}

struct Node<'a> {
    name: &'a str,
    children: std::ops::Range<usize>,
}

/// How much one table may still unfold to.
struct Budget {
    nodes: usize,
    bytes: usize,
}

impl Budget {
    fn take(&mut self, nodes: usize, bytes: usize) -> Result<()> {
        let left = (self.nodes.checked_sub(nodes), self.bytes.checked_sub(bytes));
        let (Some(nodes), Some(bytes)) = left else { return Err(Error::damaged("NUP unfolds endlessly")) };
        (self.nodes, self.bytes) = (nodes, bytes);
        Ok(())
    }
}

struct Toc<'a> {
    folders: Vec<Node<'a>>,
    /// Names, and files whose path is still empty.
    files: Vec<(&'a str, NupFile)>,
    children: Vec<u32>,
}

impl Nup {
    pub fn open(path: &Path) -> Result<Self> {
        let source = open_file(path)?;
        let head = source.read_vec(0, HEADER_SIZE).map_err(|_| Error::UnknownFile)?;
        if &head[..4] != MAGIC {
            return Err(Error::UnknownFile);
        }
        let (toc_at, toc_size) = (u64_at(&head, 0x08), u64_at(&head, 0x10));
        if !(TOC_HEADER_SIZE as u64..=LARGEST_TOC).contains(&toc_size) {
            return Err(Error::damaged("size of the NUP table"));
        }
        let toc = source.read_vec(toc_at, toc_size as usize)?;
        if Sha256::digest(&toc)[..] != head[0x18..0x38] || &toc[..4] != TOC_MAGIC {
            return Err(Error::damaged("NUP table"));
        }
        let packages = read_packages(&source, &toc)?;
        Ok(Self { path: path.to_path_buf(), packages, source })
    }

    pub fn reader(&self, file: &NupFile) -> Result<Box<dyn Read>> {
        let stored = RangeReader::new(self.source.clone(), file.offset..file.offset + file.stored_size);
        if !file.is_compressed || file.size == 0 {
            return Ok(Box::new(stored));
        }
        // One byte more than it may be, so that a longer one is noticed.
        Ok(Box::new(zstd::Decoder::new(stored)?.take(file.size.saturating_add(1))))
    }
}

/// Splits a part with `count` rows of `size` bytes off the front.
fn rows<'a>(rest: &mut &'a [u8], count: u64, size: usize) -> Result<std::slice::ChunksExact<'a, u8>> {
    let length = usize::try_from(count).ok().and_then(|count| count.checked_mul(size));
    let (part, left) = length.and_then(|length| rest.split_at_checked(length)).ok_or(Error::damaged("NUP table"))?;
    *rest = left;
    Ok(part.chunks_exact(size))
}

fn read_packages(source: &Source, toc: &[u8]) -> Result<Vec<NupPackage>> {
    let (pool_at, pool_size) = (u64_at(toc, 0x18), u64_at(toc, 0x20));
    let pool_end = pool_at.checked_add(pool_size).filter(|end| *end <= toc.len() as u64);
    pool_end.filter(|_| pool_at >= TOC_HEADER_SIZE as u64).ok_or(Error::damaged("names of a NUP"))?;
    let pool = &toc[pool_at as usize..(pool_at + pool_size) as usize];
    let mut rest = &toc[TOC_HEADER_SIZE..pool_at as usize];
    let packages = rows(&mut rest, u32_at(toc, 4).into(), PACKAGE_SIZE)?;
    let folders = rows(&mut rest, u64_at(toc, 0x08), FOLDER_SIZE)?;
    let files = rows(&mut rest, u64_at(toc, 0x10), FILE_SIZE)?;
    let children: Vec<u32> = rest.as_chunks::<4>().0.iter().map(|raw| u32::from_le_bytes(*raw)).collect();
    let toc = Toc {
        folders: folders.map(|row| folder(row, pool)).collect::<Result<_>>()?,
        files: files.map(|row| file(row, pool, source)).collect::<Result<_>>()?,
        children,
    };
    let mut budget = Budget { nodes: MOST_NODES, bytes: MOST_BYTES };
    packages.map(|row| package(row, &toc, source, &mut budget)).collect()
}

fn text<'a>(row: &[u8], pool: &'a [u8]) -> Result<&'a str> {
    let (at, length) = (u32_at(row, 0) as usize, u32_at(row, 4) as usize);
    let raw = at.checked_add(length).and_then(|end| pool.get(at..end));
    raw.and_then(|raw| std::str::from_utf8(raw).ok()).ok_or(Error::damaged("name in a NUP"))
}

fn folder<'a>(row: &[u8], pool: &'a [u8]) -> Result<Node<'a>> {
    let (first, count) = (u32_at(row, 8) as usize, u32_at(row, 12) as usize);
    Ok(Node { name: text(row, pool)?, children: first..first + count })
}

fn file<'a>(row: &[u8], pool: &'a [u8], source: &Source) -> Result<(&'a str, NupFile)> {
    let (size, offset, stored_size) = (u64_at(row, 0x08), u64_at(row, 0x10), u64_at(row, 0x18));
    let is_compressed = match row[0x40] {
        STORED if size == stored_size => false,
        ZSTD => true,
        STORED => return Err(Error::damaged("size of a file in a NUP")),
        other => return Err(Error::Unsupported(format!("NUP compression {other}").into())),
    };
    if offset.checked_add(stored_size).is_none_or(|end| source.size().is_ok_and(|size| end > size)) {
        return Err(Error::damaged("position of a file in a NUP"));
    }
    let path = String::new();
    Ok((text(row, pool)?, NupFile { path, size, sha256: array_at(row, 0x20), offset, stored_size, is_compressed }))
}

fn package(row: &[u8], toc: &Toc, source: &Source, budget: &mut Budget) -> Result<NupPackage> {
    let id = u64_at(row, 0);
    let (kind, game) = match row[0x18] {
        0 => (Kind::Game, id),
        1 => (Kind::Update, id & !0xFFF),
        2 => (Kind::Dlc, game_of_dlc(id)),
        other => return Err(Error::Unsupported(format!("NUP package {other}").into())),
    };
    let [root, exefs, romfs] = [0x08, 0x0C, 0x10].map(|at| u32_at(row, at));
    let mut files = Vec::new();
    for (folder, name) in [(exefs, Some("exefs")), (romfs, Some("romfs")), (root, None)] {
        if folder != NONE {
            // The root holds the other two again.
            let skipped = if name.is_none() { [exefs, romfs] } else { [NONE; 2] };
            toc.collect(folder, name.unwrap_or_default(), &skipped, budget, &mut files)?;
        }
    }
    budget.take(0, u32_at(row, 0x28) as usize)?;
    let (nacp, icons) = records(source, u64_at(row, 0x20), u32_at(row, 0x28).into())?;
    let is_alone = row[0x19] & ALONE != 0;
    Ok(NupPackage { kind, id, game, version: u32_at(row, 0x14), is_alone, files, nacp, icons })
}

impl Toc<'_> {
    /// Adds all files below a folder.
    fn collect(&self, folder: u32, path: &str, skipped: &[u32], budget: &mut Budget, files: &mut Vec<NupFile>) -> Result<()> {
        let mut open = vec![(folder, path.to_owned())];
        while let Some((folder, path)) = open.pop() {
            let folder = self.folders.get(folder as usize).ok_or(Error::damaged("folder in a NUP"))?;
            let children = self.children.get(folder.children.clone()).ok_or(Error::damaged("folder in a NUP"))?;
            budget.take(children.len() + 1, 0)?;
            for child in children.iter().filter(|child| !skipped.contains(child)) {
                let mut join = |name: &str| {
                    let length = path.len() + 1 + name.len();
                    if length > LONGEST_PATH {
                        return Err(Error::damaged("path in a NUP"));
                    }
                    budget.take(0, length)?;
                    Ok(if path.is_empty() { name.to_owned() } else { format!("{path}/{name}") })
                };
                if let Some(folder) = self.folders.get(*child as usize) {
                    open.push((*child, join(folder.name)?));
                } else {
                    let file = self.files.get(*child as usize - self.folders.len());
                    let (name, file) = file.ok_or(Error::damaged("file in a NUP"))?;
                    files.push(NupFile { path: join(name)?, ..file.clone() });
                }
            }
        }
        Ok(())
    }
}

type Records = (Option<Vec<u8>>, Vec<(String, Vec<u8>)>);

fn records(source: &Source, at: u64, size: u64) -> Result<Records> {
    if size > LARGEST_RECORDS {
        return Err(Error::damaged("records of a NUP"));
    }
    let raw = if size == 0 { Vec::new() } else { source.read_vec(at, size as usize)? };
    let (mut nacp, mut icons) = (None, Vec::new());
    let mut rest = &raw[..];
    while let Some((head, left)) = rest.split_at_checked(8) {
        let kind = u16::from_le_bytes([head[0], head[1]]);
        let (body, left) = left.split_at_checked(u32_at(head, 4) as usize).ok_or(Error::damaged("record of a NUP"))?;
        match kind {
            RECORD_NACP => nacp = Some(body.to_vec()),
            RECORD_ICONS => icons = localized_icons(body),
            _ => {}
        }
        rest = left;
    }
    Ok((nacp, icons))
}

/// Each icon has a language tag in front. What is unknown or cut off isn't worth an error.
fn localized_icons(body: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut icons = Vec::new();
    let mut rest = body;
    let mut next = || {
        let (length, left) = rest.split_first()?;
        let (tag, left) = left.split_at_checked(usize::from(*length))?;
        let (size, left) = left.split_at_checked(4)?;
        let (icon, left) = left.split_at_checked(u32_at(size, 0) as usize)?;
        rest = left;
        Some((tag, icon))
    };
    while let Some((tag, icon)) = next() {
        if let Some(index) = LANGUAGE_TAGS.iter().position(|known| known.as_bytes().eq_ignore_ascii_case(tag)) {
            icons.push((format!("icon_{}.dat", LANGUAGES[index]), icon.to_vec()));
        }
    }
    icons
}
