//! What the header of a section says about its layout.

use super::super::error::{Error, Result};
use super::header::{array_at, u32_at, u64_at};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileSystem {
    RomFs,
    Pfs0,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Encryption {
    Plain,
    Ctr,
    /// AES-CTR whose counter changes by the generation of each range.
    CtrEx,
}

/// Where a bucket tree lies and how many entries it claims to have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub offset: u64,
    pub size: u64,
    pub entry_count: u32,
}

#[derive(Clone, Debug)]
pub struct Sparse {
    /// Counted from `stored_at`.
    pub table: Table,
    /// Where the stored parts begin in the NCA.
    pub stored_at: u64,
    pub generation: u16,
}

#[derive(Clone, Debug)]
pub struct Section {
    /// In the NCA. For a sparse section the virtual range.
    pub range: Range<u64>,
    pub file_system: FileSystem,
    pub encryption: Encryption,
    /// The upper half of the AES counter.
    pub counter: u64,
    /// The file system without the hashes above it.
    pub content: Range<u64>,
    pub indirect: Option<Table>,
    pub ctr_ex: Option<Table>,
    pub sparse: Option<Sparse>,
    /// Inside the content.
    pub compression: Option<Table>,
}

impl Section {
    pub fn parse(range: Range<u64>, raw: &[u8; 0x200]) -> Result<Self> {
        let file_system = match raw[2] {
            0 => FileSystem::RomFs,
            1 => FileSystem::Pfs0,
            other => return Err(Error::Unsupported(format!("file system {other}").into())),
        };
        let generation = u16::from_le_bytes(array_at(raw, 0x170));
        Ok(Self {
            range,
            file_system,
            encryption: encryption(raw[4])?,
            counter: u64_at(raw, 0x140),
            content: content(raw)?,
            indirect: table(raw, 0x100)?,
            ctr_ex: table(raw, 0x120)?,
            sparse: (generation != 0)
                .then(|| {
                    let table = table(raw, 0x148)?.ok_or(Error::damaged("sparse section without table"))?;
                    Ok::<_, Error>(Sparse { table, stored_at: u64_at(raw, 0x168), generation })
                })
                .transpose()?,
            compression: table(raw, 0x178)?,
        })
    }

    /// An update that takes the rest from the game.
    pub fn is_patch(&self) -> bool {
        self.indirect.is_some()
    }

    /// The counter of everything but the ranges of the AES-CTR-EX table.
    pub fn counter_with(&self, lower: u32) -> u64 {
        self.counter & 0xFFFF_FFFF_0000_0000 | u64::from(lower)
    }
}

fn encryption(kind: u8) -> Result<Encryption> {
    match kind {
        1 => Ok(Encryption::Plain),
        // 5 and 6 only skip a layer of hashes that isn't looked at here.
        3 | 5 => Ok(Encryption::Ctr),
        4 | 6 => Ok(Encryption::CtrEx),
        other => Err(Error::Unsupported(format!("section encryption {other}").into())),
    }
}

fn content(raw: &[u8; 0x200]) -> Result<Range<u64>> {
    let (offset, size) = match raw[3] {
        // The hash table comes first, then the content.
        2 => (u64_at(raw, 0x40), u64_at(raw, 0x48)),
        // Six levels of 0x18 bytes, the last is the content.
        3 => (u64_at(raw, 0x18 + 5 * 0x18), u64_at(raw, 0x20 + 5 * 0x18)),
        other => return Err(Error::Unsupported(format!("section hash {other}").into())),
    };
    let end = offset.checked_add(size).ok_or(Error::damaged("content range"))?;
    Ok(offset..end)
}

fn table(raw: &[u8; 0x200], at: usize) -> Result<Option<Table>> {
    let table = Table { offset: u64_at(raw, at), size: u64_at(raw, at + 8), entry_count: u32_at(raw, at + 0x18) };
    if table.size == 0 {
        return Ok(None);
    }
    if &raw[at + 0x10..at + 0x14] != b"BKTR" {
        return Err(Error::damaged("table header"));
    }
    Ok(Some(table))
}
