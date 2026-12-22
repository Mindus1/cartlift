use super::{invented_header_key, invented_key};
use crate::engine::crypto::{self, Ctr, Key};
use libhac::RightsId;
use sha2::{Digest, Sha256};
use std::ops::Range;

pub struct NcaSpec {
    pub legacy: bool,
    pub content_type: u8,
    pub title_id: u64,
    pub generation: u8,
    /// Encrypted with a title key instead of the key area.
    pub ticket: bool,
    pub sdk_version: u32,
    pub start: u64,
    pub sections: Vec<SectionSpec>,
}

impl NcaSpec {
    pub fn new(content_type: u8, title_id: u64, sections: Vec<SectionSpec>) -> Self {
        Self { legacy: false, content_type, title_id, generation: 1, ticket: false, sdk_version: 0x0900_0000, start: 0x4000, sections }
    }

    pub fn program(title_id: u64) -> Self {
        let exefs = SectionSpec::pfs0(&[("main", b"the program"), ("main.npdm", &super::npdm(title_id))]);
        let romfs = SectionSpec::romfs(&[("/hello.txt", b"hello"), ("/sub/deep.bin", &[7; 5000])]);
        Self::new(0, title_id, vec![exefs, romfs])
    }

    fn content_key(&self) -> Key {
        invented_key(&format!("content of {:x} {}", self.title_id, self.content_type))
    }

    fn revision(&self) -> u8 {
        self.generation.saturating_sub(1)
    }

    pub fn rights_id(&self) -> RightsId {
        let mut id = [0; 16];
        id[..8].copy_from_slice(&self.title_id.to_be_bytes());
        id[15] = self.generation;
        RightsId(id)
    }

    pub fn sealed_title_key(&self) -> Key {
        crypto::encrypt_block(&invented_key(&format!("titlekek_{:02x}", self.revision())), &self.content_key())
    }

    pub fn build(&self) -> Vec<u8> {
        let mut header = [0u8; 0xC00];
        header[0x200..0x204].copy_from_slice(if self.legacy { b"NCA2" } else { b"NCA3" });
        header[0x205] = self.content_type;
        header[0x206] = self.generation.min(2);
        header[0x220] = if self.generation > 2 { self.generation } else { 0 };
        header[0x210..0x218].copy_from_slice(&self.title_id.to_le_bytes());
        header[0x21C..0x220].copy_from_slice(&self.sdk_version.to_le_bytes());
        if self.ticket {
            header[0x230..0x240].copy_from_slice(&self.rights_id().0);
        } else {
            let kek = invented_key(&format!("key_area_key_application_{:02x}", self.revision()));
            header[0x320..0x330].copy_from_slice(&crypto::encrypt_block(&kek, &self.content_key()));
        }

        let mut file = vec![0u8; self.start as usize];
        for (i, section) in self.sections.iter().enumerate() {
            let start = file.len() as u64;
            let end = start + section.data.len() as u64;
            for (at, value) in [(0x240, start), (0x244, end)] {
                header[at + i * 0x10..][..4].copy_from_slice(&((value / 0x200) as u32).to_le_bytes());
            }
            let mut section_header = section.header;
            file.extend(section.store(&self.content_key(), start, &mut section_header));
            header[0x280 + i * 0x20..][..0x20].copy_from_slice(&Sha256::digest(section_header));
            header[0x400 + i * 0x200..][..0x200].copy_from_slice(&section_header);
        }
        header[0x208..0x210].copy_from_slice(&(file.len() as u64).to_le_bytes());

        let key = invented_header_key();
        if self.legacy {
            crypto::xts_encrypt(&key, &mut header[..0x400], 0x200, 0);
            header[0x400..].chunks_mut(0x200).for_each(|one| crypto::xts_encrypt(&key, one, 0x200, 0));
        } else {
            crypto::xts_encrypt(&key, &mut header, 0x200, 0);
        }
        file[..0xC00].copy_from_slice(&header);
        file
    }
}

/// A section before encryption.
#[derive(Clone)]
pub struct SectionSpec {
    pub header: [u8; 0x200],
    pub data: Vec<u8>,
    /// Ranges with a counter of their own, up to the indirect table.
    by_range: Vec<(Range<usize>, u32, bool)>,
    /// What a sparse section keeps.
    kept: Option<Vec<Range<usize>>>,
}

const COUNTER: u64 = 0x0000_0007_0000_0003;
const SPARSE_GENERATION: u16 = 5;

impl SectionSpec {
    fn new(file_system: u8, hash: u8, data: Vec<u8>) -> Self {
        let mut header = [0; 0x200];
        header[0] = 2;
        header[2] = file_system;
        header[3] = hash;
        header[4] = 3;
        header[0x140..0x148].copy_from_slice(&COUNTER.to_le_bytes());
        Self { header, data: padded(data, 0x200), by_range: Vec::new(), kept: None }
    }

    /// With a real hash table, as the meta NCA needs it.
    pub fn pfs0(files: &[(&str, &[u8])]) -> Self {
        const BLOCK: usize = 0x100;
        let files: Vec<_> = files.iter().map(|(name, data)| (name.to_string(), data.to_vec())).collect();
        let content = super::pfs0(&files);
        let hashes: Vec<u8> = content.chunks(BLOCK).flat_map(|block| Sha256::digest(block).to_vec()).collect();
        let content_at = hashes.len().next_multiple_of(0x200);
        let mut section = Self::new(1, 2, [padded(hashes.clone(), 0x200), content.clone()].concat());
        section.header[0x08..0x28].copy_from_slice(&Sha256::digest(&hashes));
        section.header[0x28..0x2C].copy_from_slice(&(BLOCK as u32).to_le_bytes());
        section.put(0x30, 0);
        section.put(0x38, hashes.len() as u64);
        section.put(0x40, content_at as u64);
        section.put(0x48, content.len() as u64);
        section
    }

    pub fn romfs(files: &[(&str, &[u8])]) -> Self {
        Self::integrity(super::romfs(files))
    }

    /// Any content below the hashes of its blocks. The levels above those aren't there.
    pub fn integrity(content: Vec<u8>) -> Self {
        const BLOCK: usize = 0x400;
        let hash = |block: &[u8]| Sha256::digest(padded(block.to_vec(), BLOCK)).to_vec();
        let hashes: Vec<u8> = content.chunks(BLOCK).flat_map(hash).collect();
        let content_at = hashes.len().next_multiple_of(0x200);
        let mut section = Self::new(0, 3, [padded(hashes, 0x200), content.clone()].concat());
        section.put(0x18 + 5 * 0x18, content_at as u64);
        section.put(0x20 + 5 * 0x18, content.len() as u64);
        section.put(0x28 + 5 * 0x18, BLOCK.trailing_zeros().into());
        section
    }

    pub fn encryption(mut self, kind: u8) -> Self {
        self.header[4] = kind;
        self
    }

    fn put(&mut self, at: usize, value: u64) {
        self.header[at..at + 8].copy_from_slice(&value.to_le_bytes());
    }

    fn put_table(&mut self, at: usize, offset: usize, size: usize, count: usize) {
        self.put(at, offset as u64);
        self.put(at + 8, size as u64);
        self.header[at + 0x10..at + 0x14].copy_from_slice(b"BKTR");
        self.header[at + 0x14] = 1;
        self.header[at + 0x18..at + 0x1C].copy_from_slice(&(count as u32).to_le_bytes());
    }

    /// Turns this section of an update into a patch on `game`: equal pieces of 16 bytes come from there.
    pub fn patching(self, game: &SectionSpec) -> Self {
        const PIECE: usize = 16;
        let mut places = std::collections::HashMap::new();
        game.data.chunks(PIECE).enumerate().for_each(|(i, piece)| _ = places.entry(piece).or_insert(i));
        let mut own = Vec::new();
        let mut entries: Vec<Vec<u8>> = Vec::new();
        let mut last = None;
        for (i, piece) in self.data.chunks(PIECE).enumerate() {
            let (source, at) = match places.get(piece) {
                Some(found) => (0u32, found * PIECE),
                None => {
                    own.extend_from_slice(piece);
                    (1, own.len() - PIECE)
                }
            };
            // Neighbors that stay neighbors are one range.
            if last != Some((source, at.wrapping_sub(PIECE))) {
                let numbers = [((i * PIECE) as u64).to_le_bytes(), (at as u64).to_le_bytes()].concat();
                entries.push([numbers, source.to_le_bytes().to_vec()].concat());
            }
            last = Some((source, at));
        }
        let own = padded(own, 0x200);
        let middle = own.len() / 2;
        let ranges = [(0..16, 40u32, true), (16..middle.max(32), 41, false), (middle.max(32)..own.len(), 42, true)];
        let by_range: Vec<_> = ranges.into_iter().filter(|(range, ..)| !range.is_empty()).collect();
        let generations: Vec<Vec<u8>> = by_range
            .iter()
            .map(|(range, generation, encrypted)| {
                let kind = [u8::from(!encrypted), 0, 0, 0];
                [&(range.start as u64).to_le_bytes()[..], &kind, &generation.to_le_bytes()].concat()
            })
            .collect();
        let indirect = bucket_tree(&entries, self.data.len() as u64);
        let by_generation = bucket_tree(&generations, own.len() as u64);

        let mut patch = Self { data: own.clone(), by_range, ..self }.encryption(4);
        patch.put_table(0x100, own.len(), indirect.len(), entries.len());
        patch.put_table(0x120, own.len() + indirect.len(), by_generation.len(), generations.len());
        patch.data.extend(indirect);
        patch.data.extend(by_generation);
        patch
    }

    /// Leaves out everything but `kept`, which has to begin and end at multiples of 16.
    pub fn sparse(mut self, kept: Vec<Range<usize>>) -> Self {
        self.kept = Some(kept);
        self
    }

    /// A RomFS in blocks: stored, zeros and LZ4 in turn.
    pub fn compressed_romfs(files: &[(&str, &[u8])]) -> Self {
        const BLOCK: usize = 0x400;
        let plain = super::romfs(files);
        let mut stored = Vec::new();
        let mut entries = Vec::new();
        for (i, block) in plain.chunks(BLOCK).enumerate() {
            let at = stored.len();
            let kind = if block.iter().all(|byte| *byte == 0) { 1 } else { [0u8, 3][i % 2] };
            match kind {
                0 => stored.extend_from_slice(block),
                3 => stored.extend(lz4_flex::block::compress(block)),
                _ => {}
            }
            let mut entry = [0; 0x18];
            entry[..8].copy_from_slice(&((i * BLOCK) as u64).to_le_bytes());
            entry[8..16].copy_from_slice(&(at as u64).to_le_bytes());
            entry[0x10] = kind;
            entry[0x14..].copy_from_slice(&((stored.len() - at) as u32).to_le_bytes());
            entries.push(entry.to_vec());
            stored = padded(stored, 0x10);
        }
        let tree = bucket_tree(&entries, plain.len() as u64);
        let at = stored.len();
        let mut section = Self::integrity([stored, tree.clone()].concat());
        section.put_table(0x178, at, tree.len(), entries.len());
        section
    }

    fn store(&self, key: &Key, start: u64, header: &mut [u8; 0x200]) -> Vec<u8> {
        let mut data = self.data.clone();
        if self.header[4] == 1 {
            return data;
        }
        let cipher = Ctr::new(key);
        let mut done = 0;
        for (range, generation, encrypted) in &self.by_range {
            if *encrypted {
                let counter = COUNTER & !0xFFFF_FFFF | u64::from(*generation);
                cipher.apply(counter, start + range.start as u64, &mut data[range.clone()]);
            }
            done = range.end;
        }
        cipher.apply(COUNTER, start + done as u64, &mut data[done..]);
        match &self.kept {
            Some(kept) => store_sparse(&data, kept, &cipher, start, header),
            None => data,
        }
    }
}

fn store_sparse(data: &[u8], kept: &[Range<usize>], cipher: &Ctr, start: u64, header: &mut [u8; 0x200]) -> Vec<u8> {
    let mut stored = Vec::new();
    let mut entries = Vec::new();
    let mut entry = |at: usize, physical: usize, source: u32| {
        entries.push([&(at as u64).to_le_bytes()[..], &(physical as u64).to_le_bytes(), &source.to_le_bytes()].concat());
    };
    let mut done = 0;
    for range in kept {
        if done < range.start {
            entry(done, 0, 1);
        }
        entry(range.start, stored.len(), 0);
        stored.extend_from_slice(&data[range.clone()]);
        done = range.end;
    }
    if done < data.len() {
        entry(done, 0, 1);
    }
    let mut stored = padded(stored, 0x200);
    let mut tree = bucket_tree(&entries, data.len() as u64);
    let counter = COUNTER & !0xFFFF_FFFF | u64::from(SPARSE_GENERATION) << 16;
    cipher.apply(counter, start + stored.len() as u64, &mut tree);
    let mut scratch = SectionSpec { header: *header, data: Vec::new(), by_range: Vec::new(), kept: None };
    scratch.put_table(0x148, stored.len(), tree.len(), entries.len());
    scratch.put(0x168, start);
    scratch.header[0x170..0x172].copy_from_slice(&SPARSE_GENERATION.to_le_bytes());
    *header = scratch.header;
    stored.extend(tree);
    stored
}

fn padded(mut data: Vec<u8>, unit: usize) -> Vec<u8> {
    data.resize(data.len().next_multiple_of(unit), 0);
    data
}

/// Nodes of 0x4000 bytes around entries that begin with their offset.
pub fn bucket_tree(entries: &[Vec<u8>], end: u64) -> Vec<u8> {
    const NODE: usize = 0x4000;
    const LIST: usize = 0x7FE;
    let start = |entry: &Vec<u8>| u64::from_le_bytes(entry[..8].try_into().unwrap());
    let per_node = (NODE - 0x10) / entries[0].len();
    let nodes: Vec<&[Vec<u8>]> = entries.chunks(per_node).collect();
    let node = |index: usize, count: usize, end: u64, content: Vec<u8>| {
        let head = [&(index as u32).to_le_bytes()[..], &(count as u32).to_le_bytes(), &end.to_le_bytes()].concat();
        padded([head, content].concat(), NODE)
    };
    let list = |index: usize, nodes: &[&[Vec<u8>]]| {
        node(index, nodes.len(), end, nodes.iter().flat_map(|node| start(&node[0]).to_le_bytes()).collect())
    };
    let mut out = Vec::new();
    if nodes.len() <= LIST {
        out.extend(list(0, &nodes));
    } else {
        // The first node lists the nodes of the second level, then as many entry nodes as still fit.
        let second = nodes.len().div_ceil(LIST);
        let (direct, rest) = nodes.split_at(LIST - (second - 1));
        out.extend(list(0, direct));
        rest.chunks(LIST).enumerate().for_each(|(i, part)| out.extend(list(i, part)));
    }
    for (i, entries) in nodes.iter().enumerate() {
        let end = nodes.get(i + 1).map_or(end, |next| start(&next[0]));
        out.extend(node(i, entries.len(), end, entries.concat()));
    }
    out
}

/// A RomFS from absolute paths. Parents have to come from the paths themselves.
pub fn romfs(files: &[(&str, &[u8])]) -> Vec<u8> {
    const NONE: u32 = u32::MAX;
    struct Dir {
        name: String,
        parent: usize,
        dirs: Vec<usize>,
        files: Vec<usize>,
    }
    let mut dirs = vec![Dir { name: String::new(), parent: 0, dirs: vec![], files: vec![] }];
    let mut names = Vec::new();
    for (index, (path, _)) in files.iter().enumerate() {
        let mut parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
        names.push((parts.pop().unwrap(), 0));
        let mut dir = 0;
        for part in parts {
            let found = dirs[dir].dirs.iter().copied().find(|child| dirs[*child].name == part);
            dir = found.unwrap_or_else(|| {
                dirs.push(Dir { name: part.into(), parent: dir, dirs: vec![], files: vec![] });
                let new = dirs.len() - 1;
                dirs[dir].dirs.push(new);
                new
            });
        }
        dirs[dir].files.push(index);
        names[index].1 = dir;
    }
    fn offsets(sizes: impl Iterator<Item = usize>) -> Vec<u32> {
        sizes
            .scan(0, |at, size| {
                let now = *at;
                *at += size.next_multiple_of(4) as u32;
                Some(now)
            })
            .collect()
    }
    let dir_at = offsets(dirs.iter().map(|dir| 0x18 + dir.name.len()));
    let file_at = offsets(names.iter().map(|(name, _)| 0x20 + name.len()));
    let next = |list: &[usize], one: usize, at: &[u32]| list.iter().skip_while(|i| **i != one).nth(1).map_or(NONE, |i| at[*i]);
    let mut dir_table = Vec::new();
    for (i, dir) in dirs.iter().enumerate() {
        let fields = [
            dir_at[dir.parent],
            next(&dirs[dir.parent].dirs, i, &dir_at),
            dir.dirs.first().map_or(NONE, |i| dir_at[*i]),
            dir.files.first().map_or(NONE, |i| file_at[*i]),
            NONE,
            dir.name.len() as u32,
        ];
        fields.iter().for_each(|field| dir_table.extend(field.to_le_bytes()));
        dir_table = padded([dir_table, dir.name.clone().into_bytes()].concat(), 4);
    }
    let mut data = Vec::new();
    let mut file_table = Vec::new();
    for (i, (name, dir)) in names.iter().enumerate() {
        data = padded(data, 16);
        file_table.extend(dir_at[*dir].to_le_bytes());
        file_table.extend(next(&dirs[*dir].files, i, &file_at).to_le_bytes());
        file_table.extend((data.len() as u64).to_le_bytes());
        file_table.extend((files[i].1.len() as u64).to_le_bytes());
        file_table.extend(NONE.to_le_bytes());
        file_table.extend((name.len() as u32).to_le_bytes());
        file_table = padded([file_table, name.as_bytes().to_vec()].concat(), 4);
        data.extend_from_slice(files[i].1);
    }
    let dirs_at = 0x50;
    let files_at = dirs_at + dir_table.len();
    let data_at = (files_at + file_table.len()).next_multiple_of(16);
    let header = [0x50, 0, 0, dirs_at, dir_table.len(), 0, 0, files_at, file_table.len(), data_at];
    let mut out: Vec<u8> = header.iter().flat_map(|value| (*value as u64).to_le_bytes()).collect();
    out.extend(dir_table);
    out.extend(file_table);
    padded([padded(out, 16), data].concat(), 16)
}
