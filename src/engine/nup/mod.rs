//! NUP: extracted games in one file.
//!
//! A header of 0x80 bytes points to a table of contents with a SHA-256. That lists packages (a game, an
//! update or an add-on each), folders, files, the children of all folders and a pool with the names.

mod read;
mod write;

pub use read::{Nup, NupFile, NupPackage};
pub use write::{Contents, FolderFile, NupWriter};

use super::titles::Kind;

const MAGIC: &[u8; 4] = b"NUP\x01";
const TOC_MAGIC: &[u8; 4] = b"TOC\x01";
const HEADER_SIZE: usize = 0x80;
const TOC_HEADER_SIZE: usize = 0x30;
const PACKAGE_SIZE: usize = 0x40;
const FOLDER_SIZE: usize = 0x18;
const FILE_SIZE: usize = 0x50;
/// Contents of files begin at multiples of this.
const ALIGNMENT: u64 = 16;
/// Instead of a folder that a package doesn't have.
const NONE: u32 = u32::MAX;
/// Marks an update that needs no game.
const ALONE: u8 = 1;

/// Records with data about a package that isn't in one of its files.
const RECORD_NACP: u16 = 0x0002;
const RECORD_ICONS: u16 = 0x000A;

const STORED: u8 = 0;
const ZSTD: u8 = 1;

/// The tags of icons, in the order of `control::LANGUAGES`.
const LANGUAGE_TAGS: [&str; 16] =
    ["en-us", "en-gb", "ja", "fr", "de", "es-419", "es", "it", "nl", "fr-ca", "pt", "ru", "ko", "zh-hant", "zh-hans", "pt-br"];

fn kind_number(kind: Kind) -> u8 {
    match kind {
        Kind::Game => 0,
        Kind::Update => 1,
        Kind::Dlc => 2,
    }
}

#[cfg(test)]
mod tests;
