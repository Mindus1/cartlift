//! The files inside a section.

use super::Source;
use super::error::Result;
use super::tree::{Item, Origin};
use libhac::partition::PartitionFs;
use libhac::romfs::RomFs;

pub fn romfs(source: &Source) -> Result<Vec<Item>> {
    let files = RomFs::open(source)?.files()?.into_iter();
    Ok(files
        .map(|file| Item {
            // The path begins with the folder that holds everything.
            name: file.path.strip_prefix('/').unwrap_or(&file.path).to_owned(),
            size: file.size,
            origin: Origin::Section { source: source.clone(), offset: file.offset },
        })
        .collect())
}

pub fn pfs0(source: &Source) -> Result<Vec<Item>> {
    let files = PartitionFs::parse_pfs0(source)?;
    Ok(files
        .entries()
        .iter()
        .map(|file| Item {
            name: file.name.clone(),
            size: file.size,
            origin: Origin::Section { source: source.clone(), offset: file.offset },
        })
        .collect())
}
