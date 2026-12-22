//! Reading the sections of an NCA.

mod bucket;
mod header;
mod layers;
mod section;

pub use header::{ContentType, HEADER_SIZE, Header, SECTION_COUNT, array_at, u32_at, u64_at};
pub use section::{Encryption, FileSystem, Section};

use super::Source;
use super::crypto::{Ctr, Key};
use super::error::{Error, Result};
use super::keys::{KeySet, TitleKeys};
use layers::{Checked, Combined, Decrypted, DecryptedByRange, Unpacked, Zeros, shared};
use libhac::SubStorage;

/// How the sections of an NCA can be read.
enum Access {
    Key(Key),
    /// The name of the key that would be needed.
    Missing(String),
    /// Unpacked from an NCZ and not encrypted again.
    Decrypted,
}

pub struct Nca {
    pub header: Header,
    source: Source,
    access: Access,
}

impl Nca {
    pub fn open(source: Source, keys: &KeySet, titles: &TitleKeys) -> Result<Self> {
        let header = Header::read(&source, keys)?;
        let access = match header.content_key(keys, titles) {
            Ok(key) => Access::Key(key),
            Err(Error::MissingKey(name)) => Access::Missing(name),
            Err(error) => return Err(error),
        };
        Ok(Self { header, source, access })
    }

    /// For a file whose sections were left decrypted.
    pub fn open_decrypted(source: Source, keys: &KeySet) -> Result<Self> {
        let header = Header::read(&source, keys)?;
        Ok(Self { header, source, access: Access::Decrypted })
    }

    pub fn source(&self) -> &Source {
        &self.source
    }

    pub fn key(&self) -> Result<Key> {
        match &self.access {
            Access::Key(key) => Ok(*key),
            Access::Missing(name) => Err(Error::MissingKey(name.clone())),
            Access::Decrypted => Err(Error::Internal),
        }
    }

    fn is_decrypted(&self) -> bool {
        matches!(self.access, Access::Decrypted)
    }

    pub fn section(&self, index: usize) -> Result<Option<Section>> {
        let Some(range) = self.header.section_range(index) else { return Ok(None) };
        Section::parse(range, self.header.section(index)).map(Some)
    }

    /// The file system of a section. An update needs the same section of the game, as `data` gives it.
    pub fn content(&self, section: &Section, game: Option<Source>) -> Result<Source> {
        let data = self.data(section, game)?;
        let content: Source = if section.sparse.is_none() {
            shared(Checked::new(data, section)?)
        } else {
            // The hashes are for what is missing, too.
            let size = section.content.end - section.content.start;
            shared(SubStorage::new(data, section.content.start, size)?)
        };
        match &section.compression {
            Some(table) => Ok(shared(Unpacked::new(content, table)?)),
            None => Ok(content),
        }
    }

    /// A section with its hashes, decrypted and put together.
    pub fn data(&self, section: &Section, game: Option<Source>) -> Result<Source> {
        let stored = self.stored(section)?;
        let plain = self.decrypt(stored.clone(), section, section.counter)?;
        let Some(indirect) = &section.indirect else { return Ok(plain) };
        let game = game.ok_or(Error::GameMissing)?;
        // The tables come behind the data and have the plain counter.
        let update = shared(SubStorage::new(self.update_data(section, stored, &plain)?, 0, indirect.offset)?);
        Ok(shared(Combined::new(&plain, indirect, [game, update])?))
    }

    fn update_data(&self, section: &Section, stored: Source, plain: &Source) -> Result<Source> {
        match &section.ctr_ex {
            Some(table) if section.encryption == Encryption::CtrEx && !self.is_decrypted() => {
                Ok(shared(DecryptedByRange::new(stored, plain, &self.key()?, section, table)?))
            }
            _ => Ok(plain.clone()),
        }
    }

    fn decrypt(&self, below: Source, section: &Section, counter: u64) -> Result<Source> {
        if self.is_decrypted() || section.encryption == Encryption::Plain {
            return Ok(below);
        }
        Ok(shared(Decrypted { below, cipher: Ctr::new(&self.key()?), counter, start: section.range.start }))
    }

    /// The bytes of a section as they are in the NCA, with zeros for what a sparse one leaves out.
    fn stored(&self, section: &Section) -> Result<Source> {
        let Some(sparse) = &section.sparse else {
            let size = section.range.end - section.range.start;
            return Ok(shared(SubStorage::new(self.source.clone(), section.range.start, size)?));
        };
        let size = sparse.table.offset.checked_add(sparse.table.size).ok_or(Error::damaged("sparse table"))?;
        let stored = shared(SubStorage::new(self.source.clone(), sparse.stored_at, size)?);
        let tables: Source = if section.encryption == Encryption::Plain {
            stored.clone()
        } else {
            let counter = section.counter_with(u32::from(sparse.generation) << 16);
            shared(Decrypted { below: stored.clone(), cipher: Ctr::new(&self.key()?), counter, start: sparse.stored_at })
        };
        Ok(shared(Combined::new(&tables, &sparse.table, [stored, shared(Zeros)])?))
    }
}

#[cfg(test)]
mod tests;
