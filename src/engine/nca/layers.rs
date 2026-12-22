//! Storages that turn what is stored in an NCA into the data that a game sees. Each one reads from
//! the one below it, at any position.

use super::super::Source;
use super::super::crypto::{Ctr, Key};
use super::super::error::{Error, Result};
use super::bucket::{Entry, Ranges};
use super::header::{u32_at, u64_at};
use super::section::{Hashes, Section, Table};
use libhac::{ReadAt, SubStorage};
use sha2::{Digest, Sha256};
use std::sync::Arc;

/// Endless zeros, for what a sparse section leaves out.
pub struct Zeros;

impl ReadAt for Zeros {
    fn read_at(&self, _: u64, buffer: &mut [u8]) -> libhac::Result<()> {
        buffer.fill(0);
        Ok(())
    }
    fn size(&self) -> libhac::Result<u64> {
        Ok(u64::MAX)
    }
}

/// Decrypts a section with one counter.
pub struct Decrypted {
    pub below: Source,
    pub cipher: Ctr,
    pub counter: u64,
    /// Where `below` starts in the NCA. The counter goes by that.
    pub start: u64,
}

impl ReadAt for Decrypted {
    fn read_at(&self, offset: u64, buffer: &mut [u8]) -> libhac::Result<()> {
        self.below.read_at(offset, buffer)?;
        self.cipher.apply(self.counter, self.start + offset, buffer);
        Ok(())
    }
    fn size(&self) -> libhac::Result<u64> {
        self.below.size()
    }
}

struct Generation {
    encrypted: bool,
    generation: u32,
}

impl Entry for Generation {
    const SIZE: usize = 0x10;
    fn parse(raw: &[u8]) -> Self {
        Self { encrypted: raw[8] != 1, generation: u32_at(raw, 0x0C) }
    }
}

/// Decrypts a section whose ranges have different counters.
pub struct DecryptedByRange {
    below: Source,
    cipher: Ctr,
    section: Section,
    ranges: Ranges<Generation>,
}

impl DecryptedByRange {
    /// `tables` is the same section, decrypted with its plain counter.
    pub fn new(below: Source, tables: &dyn ReadAt, key: &Key, section: &Section, table: &Table) -> Result<Self> {
        let ranges = Ranges::read(tables, table)?;
        Ok(Self { below, cipher: Ctr::new(key), section: section.clone(), ranges })
    }
}

impl ReadAt for DecryptedByRange {
    fn read_at(&self, offset: u64, buffer: &mut [u8]) -> libhac::Result<()> {
        self.below.read_at(offset, buffer)?;
        let start = self.section.range.start;
        self.ranges.split(offset, buffer.len(), |piece| {
            if piece.entry.encrypted {
                let counter = self.section.counter_with(piece.entry.generation);
                let at = start + piece.range.start + piece.offset;
                self.cipher.apply(counter, at, &mut buffer[piece.part]);
            }
            Ok(())
        })?;
        Ok(())
    }
    fn size(&self) -> libhac::Result<u64> {
        Ok(self.ranges.end())
    }
}

struct Origin {
    offset: u64,
    source: u32,
}

impl Entry for Origin {
    const SIZE: usize = 0x14;
    fn parse(raw: &[u8]) -> Self {
        Self { offset: u64_at(raw, 8), source: u32_at(raw, 0x10) }
    }
}

/// Puts a section together from two others.
pub struct Combined {
    sources: [Source; 2],
    ranges: Ranges<Origin>,
}

impl Combined {
    pub fn new(tables: &dyn ReadAt, table: &Table, sources: [Source; 2]) -> Result<Self> {
        Ok(Self { sources, ranges: Ranges::read(tables, table)? })
    }
}

impl ReadAt for Combined {
    fn read_at(&self, offset: u64, buffer: &mut [u8]) -> libhac::Result<()> {
        self.ranges.split(offset, buffer.len(), |piece| {
            let source = self.sources.get(piece.entry.source as usize).ok_or(Error::damaged("source of a range"))?;
            Ok(source.read_at(piece.entry.offset.saturating_add(piece.offset), &mut buffer[piece.part])?)
        })?;
        Ok(())
    }
    fn size(&self) -> libhac::Result<u64> {
        Ok(self.ranges.end())
    }
}

/// The content of a section. Whatever is read of it is compared with its hashes.
pub struct Checked {
    content: Source,
    hashes: Source,
    block_size: u64,
    is_padded: bool,
}

impl Checked {
    /// `data` is the whole section.
    pub fn new(data: Source, section: &Section) -> Result<Self> {
        let size = section.content.end - section.content.start;
        let Hashes { offset, block_size, is_padded } = section.hashes;
        let hashes = shared(SubStorage::new(data.clone(), offset, size.div_ceil(block_size) * HASH as u64)?);
        let content = shared(SubStorage::new(data, section.content.start, size)?);
        Ok(Self { content, hashes, block_size, is_padded })
    }

    fn hash(&self, block: &[u8]) -> [u8; HASH] {
        let mut hasher = Sha256::new_with_prefix(block);
        let missing = self.block_size as usize - block.len();
        if self.is_padded && missing > 0 {
            hasher.update(vec![0; missing]);
        }
        hasher.finalize().into()
    }
}

const HASH: usize = 0x20;

impl ReadAt for Checked {
    fn read_at(&self, offset: u64, buffer: &mut [u8]) -> libhac::Result<()> {
        let size = self.content.size()?;
        let end = offset.checked_add(buffer.len() as u64).filter(|end| *end <= size);
        let end = end.ok_or(Error::damaged("read behind the content"))?;
        if buffer.is_empty() {
            return Ok(());
        }
        let first = offset / self.block_size;
        let start = first * self.block_size;
        let blocks_end = end.next_multiple_of(self.block_size).min(size);
        let blocks = self.content.read_vec(start, (blocks_end - start) as usize)?;
        let count = end.div_ceil(self.block_size) - first;
        let hashes = self.hashes.read_vec(first * HASH as u64, count as usize * HASH)?;
        let mut pairs = blocks.chunks(self.block_size as usize).zip(hashes.as_chunks::<HASH>().0);
        if pairs.any(|(block, hash)| self.hash(block) != *hash) {
            return Err(Error::damaged("hash of a block").into());
        }
        let from = (offset - start) as usize;
        buffer.copy_from_slice(&blocks[from..from + buffer.len()]);
        Ok(())
    }
    fn size(&self) -> libhac::Result<u64> {
        self.content.size()
    }
}

struct Packed {
    offset: u64,
    kind: u8,
    size: u32,
}

impl Entry for Packed {
    const SIZE: usize = 0x18;
    fn parse(raw: &[u8]) -> Self {
        Self { offset: u64_at(raw, 8), kind: raw[0x10], size: u32_at(raw, 0x14) }
    }
}

/// Blocks are 64 KiB in practice. More than this isn't unpacked into memory.
const LARGEST_BLOCK: u64 = 32 << 20;

/// Unpacks the blocks of a compressed file system.
pub struct Unpacked {
    below: Source,
    ranges: Ranges<Packed>,
}

impl Unpacked {
    pub fn new(below: Source, table: &Table) -> Result<Self> {
        Ok(Self { ranges: Ranges::read(&below, table)?, below })
    }

    fn unpack_block(&self, packed: &Packed, size: u64) -> Result<Vec<u8>> {
        if size > LARGEST_BLOCK || u64::from(packed.size) > LARGEST_BLOCK {
            return Err(Error::damaged("size of a compressed block"));
        }
        let stored = self.below.read_vec(packed.offset, packed.size as usize)?;
        let mut block = vec![0; size as usize];
        match lz4_flex::block::decompress_into(&stored, &mut block) {
            Ok(length) if length == block.len() => Ok(block),
            _ => Err(Error::damaged("compressed block")),
        }
    }
}

impl ReadAt for Unpacked {
    fn read_at(&self, offset: u64, buffer: &mut [u8]) -> libhac::Result<()> {
        self.ranges.split(offset, buffer.len(), |piece| {
            let target = &mut buffer[piece.part];
            match piece.entry.kind {
                0 => {
                    self.below.read_at(piece.entry.offset.saturating_add(piece.offset), target)?;
                }
                1 => target.fill(0),
                3 => {
                    let block = self.unpack_block(piece.entry, piece.range.end - piece.range.start)?;
                    let from = piece.offset as usize;
                    target.copy_from_slice(&block[from..from + target.len()]);
                }
                other => return Err(Error::Unsupported(format!("compression {other}").into())),
            }
            Ok(())
        })?;
        Ok(())
    }
    fn size(&self) -> libhac::Result<u64> {
        Ok(self.ranges.end())
    }
}

pub fn shared(storage: impl ReadAt + Send + Sync + 'static) -> Source {
    Arc::new(storage)
}
