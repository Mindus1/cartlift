use super::super::control::LANGUAGES;
use super::super::error::{Error, Result};
use super::super::monitor::Monitor;
use super::super::output::NewFile;
use super::super::stream;
use super::super::titles::Kind;
use super::*;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, mpsc};

/// Files up to this size are read whole, by several threads at a time.
const SMALL: u64 = 16 << 20;
const LEVEL: i32 = 3;

/// A file on the disk and its place in the package, like `exefs/main`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderFile {
    pub path: String,
    pub source: PathBuf,
    pub size: u64,
}

/// A package of a new NUP.
pub struct Contents {
    pub kind: Kind,
    pub id: u64,
    pub version: u32,
    /// An update without its game.
    pub is_alone: bool,
    pub files: Vec<FolderFile>,
}

#[derive(Clone, Copy, Default)]
struct Extent {
    offset: u64,
    size: u64,
    codec: u8,
}

/// Size and hash of a file. Files with the same hash share one extent.
type Content = (u64, [u8; 32]);

pub struct NupWriter<'a> {
    monitor: &'a Monitor,
    output: NewFile,
    /// Where the next content goes.
    end: u64,
    extents: HashMap<[u8; 32], Extent>,
    compress: bool,
}

impl<'a> NupWriter<'a> {
    pub fn write(target: &Path, packages: &[Contents], compress: bool, monitor: &'a Monitor) -> Result<()> {
        let output = NewFile::create(target)?;
        let layout = Layout::new(packages)?;
        let blob_at = (HEADER_SIZE as u64 + layout.toc_size()).next_multiple_of(ALIGNMENT);
        let mut writer = Self { monitor, output, end: blob_at, extents: HashMap::new(), compress };
        let files: Vec<&FolderFile> = packages.iter().flat_map(|package| &package.files).collect();
        let contents = writer.write_contents(&files)?;
        let records = packages.iter().map(|package| writer.write_records(package)).collect::<Result<Vec<_>>>()?;
        let toc = layout.toc(packages, &records, &contents, &writer.extents);
        writer.write_header(&toc, blob_at, packages.len() as u32)?;
        writer.output.finish()
    }

    fn write_contents(&mut self, files: &[&FolderFile]) -> Result<Vec<Content>> {
        let mut contents = vec![(0, [0; 32]); files.len()];
        let (small, large): (Vec<usize>, Vec<usize>) = (0..files.len()).partition(|i| files[*i].size <= SMALL);
        self.write_small(files, &small, &mut contents)?;
        for index in large {
            contents[index] = self.write_large(files[index])?;
        }
        Ok(contents)
    }

    fn write_small(&mut self, files: &[&FolderFile], indices: &[usize], contents: &mut [Content]) -> Result<()> {
        let next = AtomicUsize::new(0);
        let seen = Mutex::new(HashSet::new());
        let (compress, monitor) = (self.compress, self.monitor);
        let threads = std::thread::available_parallelism().map_or(4, |count| count.get());
        // The bound keeps the memory small when the disk is slower than the threads.
        let (sender, receiver) = mpsc::sync_channel(threads);
        std::thread::scope(|scope| {
            for _ in 0..threads {
                let sender = sender.clone();
                let (next, seen) = (&next, &seen);
                scope.spawn(move || {
                    while let Some(index) = indices.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let result = monitor.check().and_then(|()| prepare(files[*index], compress, seen));
                        // Nobody listens any more after an error.
                        if sender.send((*index, result)).is_err() {
                            break;
                        }
                    }
                });
            }
            drop(sender);
            for (index, result) in receiver {
                let (content, stored) = result?;
                contents[index] = content;
                if let Some((bytes, codec)) = stored {
                    let offset = self.begin()?;
                    self.output.write_all(&bytes)?;
                    self.end = offset + bytes.len() as u64;
                    self.extents.insert(content.1, Extent { offset, size: bytes.len() as u64, codec });
                }
                monitor.advance(content.0)?;
            }
            Ok(())
        })
    }

    /// Moves to the next aligned position.
    fn begin(&mut self) -> Result<u64> {
        Ok(self.output.seek(SeekFrom::Start(self.end.next_multiple_of(ALIGNMENT)))?)
    }

    fn write_large(&mut self, file: &FolderFile) -> Result<Content> {
        let offset = self.begin()?;
        let mut source = open(file)?;
        let mut hasher = Sha256::new();
        let mut codec = STORED;
        let size = if self.compress {
            let mut encoder = zstd::Encoder::new(&mut self.output, LEVEL)?;
            encoder.multithread(std::thread::available_parallelism().map_or(1, |count| count.get() as u32))?;
            let size = stream::in_steps(&mut source, self.monitor, |bytes| {
                hasher.update(&bytes);
                Ok(encoder.write_all(bytes)?)
            })?;
            encoder.finish()?;
            codec = ZSTD;
            size
        } else {
            stream::in_steps(&mut source, self.monitor, |bytes| {
                hasher.update(&bytes);
                Ok(self.output.write_all(bytes)?)
            })?
        };
        let hash: [u8; 32] = hasher.finalize().into();
        let mut stored = self.output.stream_position()? - offset;
        if self.extents.contains_key(&hash) {
            return Ok((size, hash));
        }
        if codec == ZSTD && stored >= size {
            source.seek(SeekFrom::Start(0))?;
            self.output.seek(SeekFrom::Start(offset))?;
            // The same bytes again, so they aren't counted twice.
            self.monitor.take_back(size);
            let mut again = Sha256::new();
            stored = stream::in_steps(&mut source, self.monitor, |bytes| {
                again.update(&bytes);
                Ok(self.output.write_all(bytes)?)
            })?;
            if again.finalize()[..] != hash {
                return Err(Error::damaged("the file changed while it was read"));
            }
            codec = STORED;
        }
        self.end = offset + stored;
        self.extents.insert(hash, Extent { offset, size: stored, codec });
        Ok((size, hash))
    }

    /// Name, version and icons for programs that don't look into the files.
    fn write_records(&mut self, package: &Contents) -> Result<(u64, u32)> {
        const NACP_SIZE: u64 = 0x4000;
        const LARGEST_ICON: u64 = 4 << 20;
        let control = |name: &str, largest: u64| {
            let of_package = |folder: &str| {
                let path = format!("{folder}/{name}");
                package.files.iter().find(|file| file.path == path && file.size <= largest)
            };
            of_package("control").or_else(|| of_package("data/control")).and_then(|file| std::fs::read(&file.source).ok())
        };
        let mut raw = Vec::new();
        if let Some(nacp) = control("control.nacp", NACP_SIZE).filter(|nacp| nacp.len() as u64 == NACP_SIZE) {
            raw.extend(record(RECORD_NACP, &nacp));
        }
        let mut icons = Vec::new();
        for (language, tag) in LANGUAGES.iter().zip(LANGUAGE_TAGS) {
            if let Some(icon) = control(&format!("icon_{language}.dat"), LARGEST_ICON) {
                icons.push(tag.len() as u8);
                icons.extend(tag.as_bytes());
                icons.extend((icon.len() as u32).to_le_bytes());
                icons.extend(icon);
            }
        }
        if !icons.is_empty() {
            raw.extend(record(RECORD_ICONS, &icons));
        }
        if raw.is_empty() {
            return Ok((0, 0));
        }
        let offset = self.begin()?;
        self.output.write_all(&raw)?;
        self.end = offset + raw.len() as u64;
        Ok((offset, raw.len() as u32))
    }

    fn write_header(&mut self, toc: &[u8], blob_at: u64, packages: u32) -> Result<()> {
        let mut head = [0; HEADER_SIZE];
        head[..4].copy_from_slice(MAGIC);
        head[0x04..0x06].copy_from_slice(&(HEADER_SIZE as u16).to_le_bytes());
        head[0x06..0x08].copy_from_slice(&1u16.to_le_bytes());
        for (at, value) in [(0x08, HEADER_SIZE as u64), (0x10, toc.len() as u64), (0x38, blob_at), (0x40, self.end)] {
            head[at..at + 8].copy_from_slice(&value.to_le_bytes());
        }
        head[0x18..0x38].copy_from_slice(&Sha256::digest(toc));
        head[0x48..0x4C].copy_from_slice(&packages.to_le_bytes());
        self.output.seek(SeekFrom::Start(0))?;
        self.output.write_all(&head)?;
        self.output.write_all(toc)?;
        // Something longer may have been there before a file was stored in another way.
        Ok(self.output.file().set_len(self.end)?)
    }
}

fn open(file: &FolderFile) -> Result<File> {
    Ok(File::open(&file.source)?)
}

type Prepared = (Content, Option<(Vec<u8>, u8)>);

/// Reads and compresses a file. There are no bytes for one that is empty or was already seen.
fn prepare(file: &FolderFile, compress: bool, seen: &Mutex<HashSet<[u8; 32]>>) -> Result<Prepared> {
    let mut bytes = Vec::with_capacity(file.size as usize);
    // It may have grown since the folder was listed.
    open(file)?.take(2 * SMALL).read_to_end(&mut bytes)?;
    if bytes.len() as u64 != file.size {
        return Err(Error::damaged("the file changed while it was read"));
    }
    let hash: [u8; 32] = Sha256::digest(&bytes).into();
    let content = (file.size, hash);
    if bytes.is_empty() || !seen.lock().unwrap().insert(hash) {
        return Ok((content, None));
    }
    let packed = if compress { zstd::bulk::compress(&bytes, LEVEL)? } else { Vec::new() };
    let is_worth_it = compress && packed.len() < bytes.len();
    Ok((content, Some(if is_worth_it { (packed, ZSTD) } else { (bytes, STORED) })))
}

fn record(kind: u16, body: &[u8]) -> Vec<u8> {
    [&kind.to_le_bytes()[..], &[0, 0], &(body.len() as u32).to_le_bytes(), body].concat()
}

#[derive(Default)]
struct Folder {
    name: String,
    folders: BTreeMap<String, u32>,
    files: Vec<u32>,
}

/// All folders and names of a NUP, known before the contents are written.
struct Layout {
    folders: Vec<Folder>,
    file_names: Vec<String>,
    /// Root, ExeFS and RomFS of each package.
    roots: Vec<[u32; 3]>,
}

impl Layout {
    fn new(packages: &[Contents]) -> Result<Self> {
        let mut layout = Self { folders: Vec::new(), file_names: Vec::new(), roots: Vec::new() };
        for package in packages {
            let root = layout.add_folder(String::new());
            for file in &package.files {
                let (folder, name) = file.path.rsplit_once('/').unwrap_or(("", &file.path));
                let folder = folder.split('/').filter(|part| !part.is_empty()).fold(root, |at, part| layout.child(at, part));
                let index = layout.file_names.len() as u32;
                layout.folders[folder as usize].files.push(index);
                layout.file_names.push(name.to_owned());
            }
            let of_root = |name: &str| layout.folders[root as usize].folders.get(name).copied().unwrap_or(NONE);
            let roots = [root, of_root("exefs"), of_root("romfs")];
            layout.roots.push(roots);
        }
        // The numbers of folders and files together have to stay below the one that means none.
        let nodes = layout.folders.len() + layout.file_names.len();
        if nodes >= NONE as usize { Err(Error::Unsupported("too many files".into())) } else { Ok(layout) }
    }

    fn add_folder(&mut self, name: String) -> u32 {
        self.folders.push(Folder { name, ..Folder::default() });
        self.folders.len() as u32 - 1
    }

    fn child(&mut self, folder: u32, name: &str) -> u32 {
        if let Some(child) = self.folders[folder as usize].folders.get(name) {
            return *child;
        }
        let child = self.add_folder(name.to_owned());
        self.folders[folder as usize].folders.insert(name.to_owned(), child);
        child
    }

    fn child_count(&self) -> usize {
        self.folders.iter().map(|folder| folder.folders.len() + folder.files.len()).sum()
    }

    fn pool_at(&self) -> usize {
        TOC_HEADER_SIZE
            + self.roots.len() * PACKAGE_SIZE
            + self.folders.len() * FOLDER_SIZE
            + self.file_names.len() * FILE_SIZE
            + self.child_count() * 4
    }

    fn toc_size(&self) -> u64 {
        let folders: usize = self.folders.iter().map(|folder| folder.name.len()).sum();
        let files: usize = self.file_names.iter().map(String::len).sum();
        (self.pool_at() + folders + files) as u64
    }

    fn toc(&self, packages: &[Contents], records: &[(u64, u32)], contents: &[Content], extents: &HashMap<[u8; 32], Extent>) -> Vec<u8> {
        let mut pool: Vec<u8> = Vec::new();
        let mut children = Vec::new();
        let mut toc = [&TOC_MAGIC[..], &(packages.len() as u32).to_le_bytes()].concat();
        let pool_size = self.toc_size() - self.pool_at() as u64;
        for value in [self.folders.len() as u64, self.file_names.len() as u64, self.pool_at() as u64, pool_size, 0] {
            toc.extend(value.to_le_bytes());
        }
        for ((package, [root, exefs, romfs]), (records_at, records_size)) in packages.iter().zip(&self.roots).zip(records) {
            toc.extend(package.id.to_le_bytes());
            [*root, *exefs, *romfs, package.version].iter().for_each(|value| toc.extend(value.to_le_bytes()));
            toc.extend([kind_number(package.kind), if package.is_alone { ALONE } else { 0 }, 0, 0, 0, 0, 0, 0]);
            toc.extend(records_at.to_le_bytes());
            toc.extend(records_size.to_le_bytes());
            toc.extend([0; 0x14]);
        }
        let mut name = |toc: &mut Vec<u8>, name: &str| {
            toc.extend((pool.len() as u32).to_le_bytes());
            toc.extend((name.len() as u32).to_le_bytes());
            pool.extend(name.as_bytes());
        };
        for folder in &self.folders {
            name(&mut toc, &folder.name);
            toc.extend((children.len() as u32).to_le_bytes());
            toc.extend(((folder.folders.len() + folder.files.len()) as u32).to_le_bytes());
            toc.extend([0; 8]);
            children.extend(folder.folders.values());
            children.extend(folder.files.iter().map(|file| file + self.folders.len() as u32));
        }
        for (file, (size, hash)) in self.file_names.iter().zip(contents) {
            let extent = extents.get(hash).copied().unwrap_or_default();
            name(&mut toc, file);
            [*size, extent.offset, extent.size].iter().for_each(|value| toc.extend(value.to_le_bytes()));
            toc.extend(hash);
            toc.push(extent.codec);
            toc.extend([0; 0x0F]);
        }
        children.iter().for_each(|child| toc.extend(child.to_le_bytes()));
        toc.extend(pool);
        toc
    }
}
