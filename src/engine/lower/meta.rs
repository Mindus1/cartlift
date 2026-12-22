//! Meta NCAs, which list the hashes of all others and so change with them.

use super::super::crypto::{Ctr, Key};
use super::super::error::{Error, Result};
use super::super::keys::{KeySet, to_hex};
use super::super::nca::{Encryption, HEADER_SIZE, Header, Nca, Section, u32_at};
use super::NewHashes;
use libhac::ReadAt;
use libhac::partition::PartitionFs;
use sha2::{Digest, Sha256};
use std::ops::Range;

const HASH: usize = 0x20;
const APPLICATION: u8 = 0x80;
const PATCH: u8 = 0x81;
/// In the cnmt of a game or an update.
const REQUIRED_VERSION: usize = 0x28;
const CONTENT_SIZE: usize = 0x38;

/// Usual ones have a few kilobytes.
const LARGEST: u64 = 64 << 20;

pub struct Meta {
    /// With the generation that it will have.
    header: Header,
    /// The whole file, with its section decrypted.
    plain: Vec<u8>,
    key: Option<Key>,
    section: Section,
    /// These are positions in `plain`.
    cnmt: Range<usize>,
    contents: Vec<Range<usize>>,
}

impl Meta {
    pub fn read(nca: &Nca, header: Header) -> Result<Self> {
        let section = nca.section(0)?.ok_or(Error::damaged("meta NCA without content"))?;
        let is_simple = !section.is_patch()
            && section.sparse.is_none()
            && section.compression.is_none()
            && !section.hashes.is_padded
            && section.encryption != Encryption::CtrEx;
        if !is_simple {
            return Err(Error::Unsupported("form of the meta NCA".into()));
        }
        let key = if section.encryption == Encryption::Plain { None } else { Some(nca.key()?) };
        let source = nca.source();
        if source.size()? > LARGEST {
            return Err(Error::damaged("huge meta NCA"));
        }
        let mut plain = source.read_vec(0, source.size()? as usize)?;
        let data = nca.data(&section, None)?;
        plain[section.range.start as usize..section.range.end as usize].copy_from_slice(&data.read_vec(0, data.size()? as usize)?);

        // Reading it this way checks the hashes, too.
        let content = nca.content(&section, None)?;
        let files = PartitionFs::parse_pfs0(&content)?;
        let file = files.entries().iter().find(|file| file.name.ends_with(".cnmt"));
        let file = file.ok_or(Error::damaged("meta NCA without cnmt"))?;
        content.read_vec(0, content.size()? as usize)?;
        let start = (section.range.start + section.content.start + file.offset) as usize;
        let cnmt = start..start + file.size as usize;
        let contents = contents(&plain[cnmt.clone()]).ok_or(Error::damaged("cnmt"))?;
        let contents = contents.map(|content| start + content.start..start + content.end).collect();
        Ok(Self { header, plain, key, section, cnmt, contents })
    }

    fn id(&self, content: &Range<usize>) -> String {
        to_hex(&self.plain[content.start + HASH..][..16])
    }

    pub fn lists_any(&self, ids: &[String]) -> bool {
        self.contents.iter().any(|content| ids.contains(&self.id(content)))
    }

    /// Never raises it. Says whether it changed.
    pub fn lower_required_version(&mut self, version: u32) -> bool {
        let cnmt = &mut self.plain[self.cnmt.clone()];
        let has_one = matches!(cnmt[0x0C], APPLICATION | PATCH) && extended_header_size(cnmt) >= 0x0C;
        if !has_one || u32_at(cnmt, REQUIRED_VERSION) <= version {
            return false;
        }
        cnmt[REQUIRED_VERSION..REQUIRED_VERSION + 4].copy_from_slice(&version.to_le_bytes());
        true
    }

    /// The new file: hashes and IDs of changed NCAs, then all hashes above them.
    pub fn build(&self, new_hashes: &NewHashes, keys: &KeySet) -> Result<Vec<u8>> {
        let mut file = self.plain.clone();
        for content in &self.contents {
            if let Some(hash) = new_hashes.get(&self.id(content)) {
                file[content.start..][..HASH].copy_from_slice(hash);
                file[content.start + HASH..][..16].copy_from_slice(&hash[..16]);
            }
        }
        let range = self.section.range.start as usize..self.section.range.end as usize;
        let data = &mut file[range];
        let content = self.section.content.start as usize..self.section.content.end as usize;
        let hashes: Vec<u8> =
            data[content].chunks(self.section.hashes.block_size as usize).flat_map(|block| Sha256::digest(block).to_vec()).collect();
        let hashes_at = self.section.hashes.offset as usize;
        data[hashes_at..hashes_at + hashes.len()].copy_from_slice(&hashes);
        if let Some(key) = &self.key {
            Ctr::new(key).apply(self.section.counter, self.section.range.start, data);
        }
        let mut header = self.header.clone();
        header.set_master_hash(0, &Sha256::digest(&hashes).into());
        file[..HEADER_SIZE].copy_from_slice(&header.seal(keys));
        Ok(file)
    }
}

fn extended_header_size(cnmt: &[u8]) -> usize {
    usize::from(u16::from_le_bytes([cnmt[0x0E], cnmt[0x0F]]))
}

/// Where the NCAs are listed, or nothing if the list doesn't fit into the cnmt.
fn contents(cnmt: &[u8]) -> Option<impl Iterator<Item = Range<usize>> + use<>> {
    let count = usize::from(u16::from_le_bytes([*cnmt.get(0x10)?, *cnmt.get(0x11)?]));
    let start = 0x20 + extended_header_size(cnmt);
    let fits = start + count * CONTENT_SIZE <= cnmt.len();
    fits.then(|| (0..count).map(move |i| start + i * CONTENT_SIZE..start + (i + 1) * CONTENT_SIZE))
}
