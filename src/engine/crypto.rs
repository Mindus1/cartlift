//! The AES modes of the formats, as far as `libhac` doesn't have them or is slower.

use aes::Aes128;
use aes::cipher::{Block, BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};

pub type Key = [u8; 16];

/// AES-128-CTR whose counter is an upper half and the offset in units of 16 bytes.
pub struct Ctr(Aes128);

impl Ctr {
    pub fn new(key: &Key) -> Self {
        Self(Aes128::new(&(*key).into()))
    }

    /// Encrypts or decrypts `data`, which starts at `offset` of the stream.
    pub fn apply(&self, upper: u64, offset: u64, data: &mut [u8]) {
        const BATCH: usize = 64;
        let mut skip = (offset % 16) as usize;
        let mut counter = u128::from(upper) << 64 | u128::from(offset / 16);
        let mut data = data;
        let mut blocks = [Block::<Aes128>::default(); BATCH];
        while !data.is_empty() {
            let used = (skip + data.len()).div_ceil(16).min(BATCH);
            for block in &mut blocks[..used] {
                *block = counter.to_be_bytes().into();
                counter = counter.wrapping_add(1);
            }
            self.0.encrypt_blocks(&mut blocks[..used]);
            let (now, rest) = data.split_at_mut(data.len().min(used * 16 - skip));
            xor(now, &blocks[..used], skip);
            data = rest;
            skip = 0;
        }
    }
}

fn xor(data: &mut [u8], stream: &[Block<Aes128>], skip: usize) {
    if skip == 0 {
        let (whole, tail) = data.as_chunks_mut::<16>();
        for (bytes, key) in whole.iter_mut().zip(stream) {
            *bytes = (u128::from_ne_bytes(*bytes) ^ u128::from_ne_bytes((*key).into())).to_ne_bytes();
        }
        if let Some(last) = stream.get(whole.len()) {
            tail.iter_mut().zip(last.iter()).for_each(|(byte, key)| *byte ^= key);
        }
    } else {
        let stream = stream.iter().flat_map(|block| block.iter()).skip(skip);
        data.iter_mut().zip(stream).for_each(|(byte, key)| *byte ^= key);
    }
}

pub fn decrypt_block(key: &Key, block: &Key) -> Key {
    let mut block = (*block).into();
    Aes128::new(&(*key).into()).decrypt_block(&mut block);
    block.into()
}

pub fn encrypt_block(key: &Key, block: &Key) -> Key {
    let mut block = (*block).into();
    Aes128::new(&(*key).into()).encrypt_block(&mut block);
    block.into()
}

/// The inverse of `libhac::crypto::aes_xts_decrypt`: the sector number is a big-endian tweak.
pub fn xts_encrypt(key: &[u8; 32], data: &mut [u8], sector_size: usize, first_sector: u128) {
    let (halves, _) = key.as_chunks::<16>();
    let content = Aes128::new(&halves[0].into());
    for (number, sector) in (first_sector..).zip(data.chunks_mut(sector_size)) {
        let mut tweak = u128::from_le_bytes(encrypt_block(&halves[1], &number.to_be_bytes()));
        for bytes in sector.as_chunks_mut::<16>().0 {
            let mut block = (u128::from_le_bytes(*bytes) ^ tweak).to_le_bytes().into();
            content.encrypt_block(&mut block);
            *bytes = (u128::from_le_bytes(block.into()) ^ tweak).to_le_bytes();
            tweak = (tweak << 1) ^ ((tweak >> 127) * 0x87);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctr_agrees_with_libhac_at_every_offset() {
        let key: Key = std::array::from_fn(|i| i as u8 * 3);
        let upper = 0x0102_0304_0506_0708;
        let plain: Vec<u8> = (0..5000u32).map(|i| i as u8).collect();
        for offset in [0u64, 1, 15, 16, 17, 4096, 0x1_0000_0003] {
            let (mut ours, mut theirs) = (plain.clone(), plain.clone());
            Ctr::new(&key).apply(upper, offset, &mut ours);
            libhac::crypto::CtrKey::new(&key, upper.to_be_bytes()).apply(offset, &mut theirs);
            assert_eq!(ours, theirs, "offset {offset}");
        }
    }

    #[test]
    fn xts_is_undone_by_libhac() {
        let key: [u8; 32] = std::array::from_fn(|i| i as u8 + 7);
        let plain: Vec<u8> = (0..0x600u32).map(|i| (i * 7) as u8).collect();
        let mut data = plain.clone();
        xts_encrypt(&key, &mut data, 0x200, 2);
        assert_ne!(data, plain);
        libhac::crypto::aes_xts_decrypt(&key, &mut data, 0x200, 2);
        assert_eq!(data, plain);
    }

    #[test]
    fn blocks_go_there_and_back() {
        let key = [9; 16];
        assert_eq!(decrypt_block(&key, &encrypt_block(&key, &[4; 16])), [4; 16]);
    }
}
