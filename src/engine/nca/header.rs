//! The encrypted header of an NCA: what it holds, how it is opened and closed.

use super::super::crypto::{self, Key};
use super::super::error::{Error, Result};
use super::super::keys::{KeySet, TitleKeys};
use libhac::{ReadAt, RightsId, TitleId};
use sha2::{Digest, Sha256};
use std::ops::Range;

pub const HEADER_SIZE: usize = 0xC00;
pub const SECTION_COUNT: usize = 4;
const SECTOR: usize = 0x200;
const FIRST_SECTION_HEADER: usize = 0x400;
/// The key area holds four keys; this one is for AES-CTR.
const CTR_KEY: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ContentType {
    Program,
    Meta,
    Control,
    Data,
    Other,
}

/// A decrypted header.
#[derive(Clone)]
pub struct Header {
    pub(super) raw: [u8; HEADER_SIZE],
}

impl Header {
    pub fn read(nca: &dyn ReadAt, keys: &KeySet) -> Result<Self> {
        let mut raw = [0; HEADER_SIZE];
        nca.read_at(0, &mut raw)?;
        Self::open(raw, &keys.console.header_key)
    }

    fn open(mut raw: [u8; HEADER_SIZE], key: &[u8; 32]) -> Result<Self> {
        let (fixed, sections) = raw.split_at_mut(FIRST_SECTION_HEADER);
        libhac::crypto::aes_xts_decrypt(key, fixed, SECTOR, 0);
        match &fixed[0x200..0x204] {
            b"NCA3" => libhac::crypto::aes_xts_decrypt(key, sections, SECTOR, 2),
            b"NCA2" => sections.chunks_mut(SECTOR).for_each(|one| libhac::crypto::aes_xts_decrypt(key, one, SECTOR, 0)),
            _ => return Err(Error::Unreadable),
        }
        let header = Self { raw };
        header.check_section_hashes()?;
        Ok(header)
    }

    fn check_section_hashes(&self) -> Result<()> {
        let broken = (0..SECTION_COUNT).any(|i| self.section_range(i).is_some() && self.section_hash(i) != self.stored_hash(i));
        if broken { Err(Error::damaged("section header hash")) } else { Ok(()) }
    }

    fn section_hash(&self, index: usize) -> [u8; 32] {
        Sha256::digest(self.section(index)).into()
    }

    fn stored_hash(&self, index: usize) -> &[u8] {
        &self.raw[0x280 + index * 0x20..][..0x20]
    }

    /// The header as it is stored in a file.
    pub fn seal(&self, keys: &KeySet) -> [u8; HEADER_SIZE] {
        let key = &keys.console.header_key;
        let mut raw = self.raw;
        let (fixed, sections) = raw.split_at_mut(FIRST_SECTION_HEADER);
        crypto::xts_encrypt(key, fixed, SECTOR, 0);
        if self.is_nca3() {
            crypto::xts_encrypt(key, sections, SECTOR, 2);
        } else {
            sections.chunks_mut(SECTOR).for_each(|one| crypto::xts_encrypt(key, one, SECTOR, 0));
        }
        raw
    }

    pub fn is_nca3(&self) -> bool {
        &self.raw[0x200..0x204] == b"NCA3"
    }

    pub fn content_type(&self) -> ContentType {
        match self.raw[0x205] {
            0 => ContentType::Program,
            1 => ContentType::Meta,
            2 => ContentType::Control,
            4 | 5 => ContentType::Data,
            _ => ContentType::Other,
        }
    }

    pub fn key_generation(&self) -> u8 {
        self.raw[0x206].max(self.raw[0x220])
    }

    fn key_area_index(&self) -> u8 {
        self.raw[0x207]
    }

    /// The size that the whole file should have.
    pub fn nca_size(&self) -> u64 {
        u64_at(&self.raw, 0x208)
    }

    pub fn title_id(&self) -> TitleId {
        TitleId(u64_at(&self.raw, 0x210))
    }

    /// The version of the tools it was made with. Newer content has a higher one.
    pub fn sdk_version(&self) -> u32 {
        u32_at(&self.raw, 0x21C)
    }

    pub fn rights_id(&self) -> RightsId {
        RightsId(array_at(&self.raw, 0x230))
    }

    /// Where a section lies in the file, if the NCA has it.
    pub fn section_range(&self, index: usize) -> Option<Range<u64>> {
        let entry = 0x240 + index * 0x10;
        let bytes = |at| u64::from(u32_at(&self.raw, at)) * 0x200;
        Some(bytes(entry)..bytes(entry + 4)).filter(|range| range.start < range.end)
    }

    pub fn section(&self, index: usize) -> &[u8; SECTOR] {
        self.raw[FIRST_SECTION_HEADER + index * SECTOR..].first_chunk().expect("inside the header")
    }

    /// Replaces the hash above the hash table of a section and the hash of its header.
    pub fn set_master_hash(&mut self, index: usize, hash: &[u8; 32]) {
        let at = FIRST_SECTION_HEADER + index * SECTOR + 0x08;
        self.raw[at..at + 0x20].copy_from_slice(hash);
        let hash = self.section_hash(index);
        self.raw[0x280 + index * 0x20..][..0x20].copy_from_slice(&hash);
    }

    /// The key that the content is encrypted with.
    pub fn content_key(&self, keys: &KeySet, titles: &TitleKeys) -> Result<Key> {
        Ok(self.key_area(keys, titles)?[CTR_KEY])
    }

    /// The four content keys, decrypted. With a title key, all of them are that key.
    fn key_area(&self, keys: &KeySet, titles: &TitleKeys) -> Result<[Key; 4]> {
        let generation = self.key_generation();
        let rights = self.rights_id();
        if !rights.is_zero() {
            return Ok([keys.title_key(&rights, generation, titles)?; 4]);
        }
        let kek = keys.key_area_key(generation, self.key_area_index())?;
        Ok(std::array::from_fn(|i| crypto::decrypt_block(kek, &array_at(&self.raw, 0x300 + i * 0x10))))
    }

    /// Makes the NCA readable with the keys of `generation` or older, without a ticket.
    /// Says whether anything had to change.
    pub fn lower(&mut self, generation: u8, keys: &KeySet, titles: &TitleKeys) -> Result<bool> {
        let lowered = self.key_generation().min(generation);
        if !self.is_nca3() || (self.rights_id().is_zero() && lowered == self.key_generation()) {
            return Ok(false);
        }
        let kek = keys.key_area_key(lowered, self.key_area_index())?;
        for (i, key) in self.key_area(keys, titles)?.iter().enumerate() {
            self.raw[0x300 + i * 0x10..][..0x10].copy_from_slice(&crypto::encrypt_block(kek, key));
        }
        self.raw[0x230..0x240].fill(0);
        // The first field is from before there were more than two generations.
        self.raw[0x206] = lowered.min(2);
        self.raw[0x220] = if lowered < 3 { 0 } else { lowered };
        Ok(true)
    }
}

pub fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(array_at(bytes, at))
}

pub fn u64_at(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(array_at(bytes, at))
}

/// Only for offsets inside a buffer whose size is known.
pub fn array_at<const N: usize>(bytes: &[u8], at: usize) -> [u8; N] {
    bytes[at..at + N].try_into().expect("N bytes")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fixture::{self, NcaSpec};

    fn header(spec: NcaSpec) -> Header {
        Header::read(&spec.build(), &fixture::keys()).unwrap()
    }

    #[test]
    fn a_header_survives_opening_and_sealing() {
        for legacy in [false, true] {
            let nca = NcaSpec { legacy, ..NcaSpec::program(0x0100_0000_0000_1000) }.build();
            let keys = fixture::keys();
            let header = Header::read(&nca, &keys).unwrap();
            assert_eq!(header.is_nca3(), !legacy);
            assert_eq!(header.content_type(), ContentType::Program);
            assert_eq!(header.title_id(), TitleId(0x0100_0000_0000_1000));
            assert_eq!(header.nca_size(), nca.len() as u64);
            assert_eq!(header.seal(&keys), nca[..HEADER_SIZE]);
        }
    }

    #[test]
    fn nonsense_is_unreadable_and_a_changed_section_header_is_damage() {
        let keys = fixture::keys();
        assert!(matches!(Header::read(&vec![0x55; 0x4000], &keys), Err(Error::Unreadable)));
        let mut nca = NcaSpec::program(1).build();
        nca[0x420] ^= 1;
        assert!(matches!(Header::read(&nca, &keys), Err(Error::Damaged(_))));
        assert!(matches!(Header::read(&vec![0; 0x100], &keys), Err(Error::Damaged(_))));
    }

    #[test]
    fn lowering_keeps_the_content_key_and_writes_both_generation_fields() {
        let keys = fixture::keys();
        for (target, old, new) in [(0, 0, 0), (2, 2, 0), (3, 2, 3), (4, 2, 4)] {
            let mut header = header(NcaSpec { generation: 5, ..NcaSpec::program(1) });
            let key = header.content_key(&keys, &TitleKeys::new()).unwrap();
            assert!(header.lower(target, &keys, &TitleKeys::new()).unwrap());
            assert_eq!(header.content_key(&keys, &TitleKeys::new()).unwrap(), key);
            assert_eq!((header.raw[0x206], header.raw[0x220]), (old, new));
        }
    }

    #[test]
    fn a_title_key_moves_into_the_key_area() {
        let keys = fixture::keys();
        let spec = NcaSpec { generation: 3, ticket: true, ..NcaSpec::program(1) };
        let titles = TitleKeys::from([(spec.rights_id(), spec.sealed_title_key())]);
        let mut header = header(spec);
        let key = header.content_key(&keys, &titles).unwrap();
        // The generation is already lower than the target and stays.
        assert!(header.lower(5, &keys, &titles).unwrap());
        assert_eq!(header.key_generation(), 3);
        assert!(header.rights_id().is_zero());
        assert_eq!(header.key_area(&keys, &TitleKeys::new()).unwrap(), [key; 4]);
    }

    #[test]
    fn what_is_old_enough_stays_as_it_is() {
        let keys = fixture::keys();
        let mut header = header(NcaSpec { generation: 4, ..NcaSpec::program(1) });
        let before = header.raw;
        assert!(!header.lower(4, &keys, &TitleKeys::new()).unwrap());
        assert!(!header.lower(5, &keys, &TitleKeys::new()).unwrap());
        assert_eq!(header.raw, before);
    }
}
