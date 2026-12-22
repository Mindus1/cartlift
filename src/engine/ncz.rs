//! NCZ: an NCA whose content is decrypted and compressed.

use super::Source;
use super::compressor::Compressor;
use super::crypto::{Ctr, Key};
use super::error::{Error, Result};
use super::monitor::Monitor;
use super::nca::{self, ContentType, Encryption, Header, Nca, SECTION_COUNT, array_at, u64_at};
use super::stream::{self, RangeReader};
use libhac::ReadAt;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::ops::Range;

/// Stands at the beginning as it is in the NCA.
const KEPT: u64 = 0x4000;
const MAGIC: &[u8; 8] = b"NCZSECTN";
const BLOCK_MAGIC: &[u8; 8] = b"NCZBLOCK";
const ENTRY_SIZE: usize = 0x40;
const MOST_SECTIONS: u64 = 1 << 20;
/// As NCZ files number them.
const PLAIN: u64 = 1;
const CTR: u64 = 3;
const CTR_EX: u64 = 4;

/// How a range of the NCA is encrypted.
struct Section {
    range: Range<u64>,
    cipher: Option<(Ctr, u64)>,
}

impl Section {
    fn parse(raw: &[u8; ENTRY_SIZE]) -> Result<Self> {
        let start = u64_at(raw, 0);
        let end = start.checked_add(u64_at(raw, 8)).ok_or(Error::damaged("NCZ section range"))?;
        let cipher = match u64_at(raw, 0x10) {
            CTR | CTR_EX => Some((Ctr::new(&array_at(raw, 0x20)), u64::from_be_bytes(array_at(raw, 0x30)))),
            _ => None,
        };
        Ok(Self { range: start..end, cipher })
    }
}

/// Encrypts or decrypts the part of `data`, which begins at `offset`, that lies in one of the sections.
fn apply(sections: &[Section], offset: u64, data: &mut [u8]) {
    let end = offset + data.len() as u64;
    let first = sections.partition_point(|section| section.range.end <= offset);
    for section in sections[first..].iter().take_while(|section| section.range.start < end) {
        if let Some((cipher, counter)) = &section.cipher {
            let start = section.range.start.max(offset);
            let part = (start - offset) as usize..(section.range.end.min(end) - offset) as usize;
            cipher.apply(*counter, start, &mut data[part]);
        }
    }
}

enum Body {
    /// One zstd stream up to the end of the file.
    Solid {
        at: u64,
    },
    Blocks {
        at: u64,
        block_size: u64,
        stored_sizes: Vec<u32>,
    },
}

pub struct Ncz {
    source: Source,
    sections: Vec<Section>,
    body: Body,
    nca_size: u64,
}

impl Ncz {
    pub fn open(source: Source) -> Result<Self> {
        let head = source.read_vec(KEPT, 16)?;
        let count = u64_at(&head, 8);
        if &head[..8] != MAGIC || count == 0 || count > MOST_SECTIONS {
            return Err(Error::damaged("NCZ header"));
        }
        let table = source.read_vec(KEPT + 16, count as usize * ENTRY_SIZE)?;
        let sections = table.as_chunks::<ENTRY_SIZE>().0.iter().map(Section::parse).collect::<Result<Vec<_>>>()?;
        if !sections.is_sorted_by(|a, b| a.range.end <= b.range.start) {
            return Err(Error::damaged("NCZ sections overlap"));
        }
        let at = KEPT + 16 + table.len() as u64;
        let end = sections.last().map_or(KEPT, |section| section.range.end).max(KEPT);
        let is_blocks = source.read_vec(at, 8).is_ok_and(|magic| magic == BLOCK_MAGIC);
        let (body, nca_size) = if is_blocks { read_blocks(&source, at)? } else { (Body::Solid { at }, end) };
        if end > nca_size {
            return Err(Error::damaged("NCZ sections behind the end"));
        }
        Ok(Self { source, sections, body, nca_size })
    }

    pub fn nca_size(&self) -> u64 {
        self.nca_size
    }

    /// Whether the NCA can be read without encrypting it again. Then every section has to be decrypted
    /// from its first to its last byte.
    pub fn can_stay_decrypted(&self, header: &Header) -> bool {
        (0..SECTION_COUNT).filter_map(|i| Some((i, header.section_range(i)?))).all(|(i, range)| {
            let Ok(section) = nca::Section::parse(range.clone(), header.section(i)) else { return false };
            let covered = self.is_covered(&range, section.encryption != Encryption::Plain);
            section.sparse.is_none() && range.start >= KEPT && covered
        })
    }

    fn is_covered(&self, range: &Range<u64>, encrypted: bool) -> bool {
        let mut covered = range.start;
        for section in self.sections.iter().filter(|section| section.cipher.is_some() == encrypted) {
            if section.range.start <= covered && covered < section.range.end {
                covered = section.range.end;
            }
        }
        covered >= range.end
    }

    /// Writes the whole NCA. With `encrypt` it is the original, byte for byte.
    pub fn unpack(&self, encrypt: bool, writer: &mut dyn Write, monitor: &Monitor) -> Result<()> {
        writer.write_all(&self.source.read_vec(0, KEPT as usize)?)?;
        let mut at = KEPT;
        self.read_body(&mut |reader| {
            stream::in_steps(reader, monitor, |bytes| {
                if at + bytes.len() as u64 > self.nca_size {
                    return Err(Error::damaged("NCZ is longer than its sections"));
                }
                if encrypt {
                    apply(&self.sections, at, bytes);
                }
                at += bytes.len() as u64;
                Ok(writer.write_all(bytes)?)
            })
        })?;
        if at == self.nca_size { Ok(()) } else { Err(Error::damaged("NCZ ends too early")) }
    }

    fn read_body(&self, each: &mut dyn FnMut(&mut dyn Read) -> Result<u64>) -> Result<()> {
        match &self.body {
            Body::Solid { at } => {
                let stored = RangeReader::new(self.source.clone(), *at..self.source.size()?);
                each(&mut zstd::Decoder::new(stored)?)?;
            }
            Body::Blocks { at, block_size, stored_sizes } => {
                let mut at = *at;
                let mut left = self.nca_size - KEPT;
                for stored_size in stored_sizes.iter().copied().map(u64::from) {
                    let size = left.min(*block_size);
                    let mut stored = RangeReader::new(self.source.clone(), at..at + stored_size);
                    let read = if stored_size < size { each(&mut zstd::Decoder::new(stored)?.take(size + 1))? } else { each(&mut stored)? };
                    if read != size {
                        return Err(Error::damaged("size of an NCZ block"));
                    }
                    at += stored_size;
                    left -= size;
                }
            }
        }
        Ok(())
    }
}

fn read_blocks(source: &Source, at: u64) -> Result<(Body, u64)> {
    let head = source.read_vec(at, 0x18)?;
    let exponent = head[11];
    let count = u32::from_le_bytes(array_at(&head, 12));
    let size = u64_at(&head, 16);
    if !(14..=32).contains(&exponent) || size.div_ceil(1 << exponent) != u64::from(count) {
        return Err(Error::damaged("NCZ block header"));
    }
    let table = source.read_vec(at + 0x18, count as usize * 4)?;
    let stored_sizes = table.as_chunks::<4>().0.iter().map(|raw| u32::from_le_bytes(*raw)).collect();
    let nca_size = size.checked_add(KEPT).ok_or(Error::damaged("NCZ size"))?;
    let at = at + 0x18 + table.len() as u64;
    Ok((Body::Blocks { at, block_size: 1 << exponent, stored_sizes }, nca_size))
}

/// Whether `pack` can handle an NCA. Meta NCAs have to stay readable without unpacking, and updates and
/// anything unusual aren't worth the risk.
pub fn is_packable(nca: &Nca, size: u64) -> bool {
    let Ok(sections) = sections_in_order(nca) else { return false };
    let simple = |section: &nca::Section| {
        section.encryption != Encryption::CtrEx
            && !section.is_patch()
            && section.sparse.is_none()
            && section.range.end <= size
            && (section.encryption == Encryption::Plain || nca.key().is_ok())
    };
    size > KEPT
        && nca.header.content_type() != ContentType::Meta
        && sections.iter().all(simple)
        && sections.is_sorted_by(|a, b| a.range.end <= b.range.start)
}

fn sections_in_order(nca: &Nca) -> Result<Vec<nca::Section>> {
    let mut found = Vec::new();
    for i in 0..SECTION_COUNT {
        found.extend(nca.section(i)?);
    }
    found.sort_by_key(|section| section.range.start);
    Ok(found)
}

/// Writes an NCA as an NCZ and gives the SHA-256 of the NCA.
pub fn pack(nca: &Nca, level: i32, writer: &mut dyn Write, monitor: &Monitor) -> Result<[u8; 32]> {
    let source = nca.source();
    let size = source.size()?;
    let kept = source.read_vec(0, KEPT as usize)?;
    let table = section_table(nca, size)?;
    let sections = table.as_chunks::<ENTRY_SIZE>().0.iter().map(Section::parse).collect::<Result<Vec<_>>>()?;
    writer.write_all(&kept)?;
    writer.write_all(MAGIC)?;
    writer.write_all(&(sections.len() as u64).to_le_bytes())?;
    writer.write_all(&table)?;

    let mut hasher = Sha256::new_with_prefix(&kept);
    let mut compressor = Compressor::new(level, size - KEPT)?;
    let mut reader = RangeReader::new(source.clone(), KEPT..size);
    let mut buffer = vec![0; stream::STEP];
    let mut at = KEPT;
    while at < size {
        let length = stream::fill(&mut reader, &mut buffer)?;
        let bytes = &mut buffer[..length];
        if bytes.is_empty() {
            return Err(Error::damaged("NCA ends too early"));
        }
        hasher.update(&bytes);
        apply(&sections, at, bytes);
        at += length as u64;
        compressor.feed(bytes, writer, monitor)?;
    }
    compressor.finish(writer, monitor)?;
    Ok(hasher.finalize().into())
}

/// The sections of the NCA in order, with plain ones where nothing is said about the bytes.
fn section_table(nca: &Nca, size: u64) -> Result<Vec<u8>> {
    let mut table = Vec::new();
    let mut done = KEPT;
    for section in sections_in_order(nca)? {
        if section.range.start > done {
            table.extend(entry(done..section.range.start, PLAIN, &[0; 16], 0));
        }
        table.extend(match section.encryption {
            Encryption::Plain => entry(section.range.clone(), PLAIN, &[0; 16], 0),
            _ => entry(section.range.clone(), CTR, &nca.key()?, section.counter),
        });
        done = done.max(section.range.end);
    }
    if done < size {
        table.extend(entry(done..size, PLAIN, &[0; 16], 0));
    }
    Ok(table)
}

fn entry(range: Range<u64>, kind: u64, key: &Key, counter: u64) -> Vec<u8> {
    let mut entry = [range.start, range.end - range.start, kind, 0].map(u64::to_le_bytes).concat();
    entry.extend(key);
    entry.extend(counter.to_be_bytes());
    entry.extend([0; 8]);
    entry
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fixture::{self, NcaSpec, SectionSpec};
    use crate::engine::keys::TitleKeys;
    use std::sync::Arc;

    fn nca(data: Vec<u8>) -> Nca {
        Nca::open(Arc::new(data), fixture::keys(), &TitleKeys::new()).unwrap()
    }

    fn packed(data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let hash = pack(&nca(data.to_vec()), 3, &mut out, &Monitor::default()).unwrap();
        assert_eq!(hash, *Sha256::digest(data));
        out
    }

    fn unpacked(ncz: Vec<u8>, encrypt: bool) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        Ncz::open(Arc::new(ncz))?.unpack(encrypt, &mut out, &Monitor::default())?;
        Ok(out)
    }

    fn spec(start: u64) -> NcaSpec {
        let big = vec![3; 40_000];
        let sections = vec![SectionSpec::pfs0(&[("main", &big)]), SectionSpec::romfs(&[("/a", &big)]).encryption(1)];
        NcaSpec { start, ..NcaSpec::new(0, 1, sections) }
    }

    /// The same content in independent blocks, one of them stored.
    fn in_blocks(solid: &[u8]) -> Vec<u8> {
        let count = u64_at(solid, 0x4008) as usize;
        let at = 0x4010 + count * ENTRY_SIZE;
        let plain = zstd::decode_all(&solid[at..]).unwrap();
        let blocks: Vec<Vec<u8>> = plain
            .chunks(1 << 14)
            .enumerate()
            .map(|(i, block)| if i == 1 { block.to_vec() } else { zstd::encode_all(block, 3).unwrap() })
            .collect();
        let mut out = solid[..at].to_vec();
        out.extend(BLOCK_MAGIC);
        out.extend([2, 1, 0, 14]);
        out.extend((blocks.len() as u32).to_le_bytes());
        out.extend((plain.len() as u64).to_le_bytes());
        blocks.iter().for_each(|block| out.extend((block.len() as u32).to_le_bytes()));
        out.extend(blocks.concat());
        out
    }

    #[test]
    fn there_and_back_gives_the_same_bytes() {
        for start in [0x4000, 0xC00, 0x5000] {
            let mut data = spec(start).build();
            data.extend([9; 0x200]);
            let ncz = packed(&data);
            assert!(ncz.len() < data.len() / 2);
            assert!(unpacked(ncz.clone(), true).unwrap() == data, "solid from {start:#x}");
            assert!(unpacked(in_blocks(&ncz), true).unwrap() == data, "blocks from {start:#x}");
        }
    }

    #[test]
    fn a_decrypted_copy_reads_like_the_original() {
        let data = spec(0x4000).build();
        let ncz = Ncz::open(Arc::new(packed(&data))).unwrap();
        let original = nca(data);
        assert!(ncz.can_stay_decrypted(&original.header));
        let mut copy = Vec::new();
        ncz.unpack(false, &mut copy, &Monitor::default()).unwrap();
        let copy = Nca::open_decrypted(Arc::new(copy), fixture::keys()).unwrap();
        for i in 0..2 {
            let read = |nca: &Nca| {
                let content = nca.content(&nca.section(i).unwrap().unwrap(), None).unwrap();
                content.read_vec(0, content.size().unwrap() as usize).unwrap()
            };
            assert!(read(&copy) == read(&original));
        }
    }

    #[test]
    fn a_copy_with_encrypted_rests_is_not_left_decrypted() {
        // The first section begins in the part that is kept as it is.
        let early = spec(0xC00).build();
        assert!(!Ncz::open(Arc::new(packed(&early))).unwrap().can_stay_decrypted(&nca(early).header));
        // The list of sections has a hole.
        let data = spec(0x4000).build();
        let mut ncz = packed(&data);
        let size = u64_at(&ncz, 0x4018);
        ncz[0x4018..0x4020].copy_from_slice(&(size - 0x200).to_le_bytes());
        assert!(!Ncz::open(Arc::new(ncz)).unwrap().can_stay_decrypted(&nca(data).header));
    }

    #[test]
    fn only_simple_ncas_are_packed() {
        let packable = |spec: NcaSpec| {
            let data = spec.build();
            is_packable(&nca(data.clone()), data.len() as u64)
        };
        let game = SectionSpec::romfs(&[("/a", &[1; 500])]);
        let patch = SectionSpec::romfs(&[("/a", &[2; 500])]).patching(&game);
        assert!(packable(spec(0x4000)));
        assert!(!packable(NcaSpec::new(1, 1, vec![game.clone()])));
        assert!(!packable(NcaSpec::new(0, 1, vec![patch])));
        assert!(!packable(NcaSpec::new(0, 1, vec![game.sparse(vec![0..0x200, 0x400..0x600])])));
        assert!(!packable(NcaSpec { generation: 30, ..spec(0x4000) }));
    }

    #[test]
    fn broken_files_are_errors() {
        let ncz = packed(&spec(0x4000).build());
        let blocks = in_blocks(&ncz);
        for good in [&ncz, &blocks] {
            assert!(unpacked(good[..good.len() - 20].to_vec(), true).is_err());
            assert!(unpacked([good.clone(), vec![1; 50]].concat(), true).is_err() || good == &blocks);
            // The numbers of the header, one after the other.
            for at in (0x4000..0x4020).chain(0x40D0..0x4100) {
                let mut crafted = good.clone();
                crafted[at] ^= 0x81;
                let _ = unpacked(crafted, true);
            }
        }
        assert!(unpacked(vec![0; 0x4020], true).is_err());
        assert!(unpacked(vec![0; 10], true).is_err());
    }

    #[test]
    fn unpacking_can_be_cancelled() {
        let monitor = Monitor::default();
        monitor.cancel();
        let ncz = Ncz::open(Arc::new(packed(&spec(0x4000).build()))).unwrap();
        assert!(matches!(ncz.unpack(true, &mut Vec::new(), &monitor), Err(Error::Cancelled)));
    }
}
