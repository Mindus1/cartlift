//! Making a package that an older firmware accepts.

mod meta;

use super::convert::{Hashing, Preview, Target, in_order, nca_name};
use super::error::{Error, Result};
use super::firmware::Firmware;
use super::keys::{KeySet, TitleKeys, to_hex};
use super::monitor::{Monitor, Step};
use super::nca::{HEADER_SIZE, Header, Nca};
use super::ncz::Ncz;
use super::output::{check_space, create_folder};
use super::package::{Entry, Package, PackageWriter};
use super::paths::{display_name, result_paths, without_repetition};
use super::stream;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Lower {
    pub files: Vec<PathBuf>,
    pub folder: PathBuf,
    pub firmware: Firmware,
    /// Also lower the system version that games and updates ask for.
    pub lower_required_version: bool,
}

/// Old IDs of NCAs with the SHA-256 that they have now.
type NewHashes = HashMap<String, [u8; 32]>;

impl Lower {
    pub fn results(&self) -> Vec<(PathBuf, PathBuf)> {
        let inputs = without_repetition(&self.files);
        let results = result_paths(&inputs, &self.folder, ".nsp");
        inputs.into_iter().zip(results).collect()
    }

    /// Looks at every input without writing anything.
    pub fn preview(&self) -> Vec<Preview> {
        let check = |input: &Path| match Target::Nsp.check(input) {
            Err(Error::WrongInput) => Err(Error::PackagesOnly),
            other => other,
        };
        self.results().into_iter().map(|pair| Preview::new(pair, check)).collect()
    }

    pub fn run(&self, keys: Option<&KeySet>, monitor: &Monitor) -> Result<()> {
        let keys = keys.ok_or(Error::NoKeys)?;
        keys.key_area_key(self.firmware.generation, 0)?;
        create_folder(&self.folder)?;
        let mut work = Vec::new();
        for (input, result) in self.results() {
            if let Some(size) = monitor.attempt_input(&input, unpacked_size(&input))? {
                work.push((input, result, size));
            }
        }
        let size = work.iter().map(|(.., size)| size).sum();
        check_space(&self.folder, size)?;
        monitor.plan(size);
        for (input, result, _) in work {
            if monitor.attempt_input(&input, self.lower(&input, &result, keys, monitor))?.is_some() {
                monitor.wrote(result);
            }
        }
        Ok(())
    }

    fn lower(&self, input: &Path, result: &Path, keys: &KeySet, monitor: &Monitor) -> Result<()> {
        monitor.step(Step::Reading(display_name(input)));
        let package = Package::open(input)?;
        let titles = package.title_keys(keys);
        let mut parts = Vec::new();
        for entry in in_order(&package) {
            parts.push(self.part(&package, entry, keys, &titles)?);
        }
        let size: u64 = parts.iter().map(|part| part.size).sum();
        let lost_rights = parts.iter().any(|part| part.lost_rights);
        // Descriptions of the old content would be wrong, and tickets for keys that aren't used any more, too.
        parts.retain(|part| {
            let is_rights = part.entry.has_ending(".tik") || part.entry.has_ending(".cert");
            !part.entry.has_ending(".cnmt.xml") && !(lost_rights && is_rights)
        });
        // What is left out is done.
        let kept: u64 = parts.iter().map(|part| part.size).sum();
        drop(monitor.stage(size - kept, 0));
        self.settle_metas(&mut parts, monitor)?;
        // The metas need to know what all others became.
        parts.sort_by_key(|part| matches!(part.content, Content::Meta(_)));

        let names: Vec<String> = parts.iter().map(Part::provisional_name).collect();
        let mut writer = PackageWriter::create(result, &names)?;
        let mut new_hashes = NewHashes::new();
        for part in &parts {
            monitor.step(Step::Copying(part.entry.name.clone()));
            let _stage = monitor.stage(part.size, part.size);
            writer.add(|file| {
                let hash = part.write(&package, &new_hashes, keys, file, monitor)?;
                if !part.is_changed {
                    return Ok(nca_name(part.entry));
                }
                new_hashes.insert(part.entry.id().to_lowercase(), hash);
                Ok(format!("{}{}", to_hex(&hash[..16]), part.ending()))
            })?;
        }
        writer.finish()
    }

    fn part<'a>(&self, package: &Package, entry: &'a Entry, keys: &KeySet, titles: &TitleKeys) -> Result<Part<'a>> {
        let other = Part { entry, size: entry.size, is_changed: false, lost_rights: false, content: Content::Other };
        if !entry.is_nca() {
            return Ok(other);
        }
        let mut header = package.header(entry, keys)?;
        let had_rights = !header.rights_id().is_zero();
        let is_changed = header.lower(self.firmware.generation, keys, titles)?;
        let size = if entry.is_ncz() { Ncz::open(package.read(entry)?)?.nca_size() } else { entry.size };
        let content = if header.content_type() == super::nca::ContentType::Meta {
            let nca: Nca = package.small_nca(entry, keys, titles)?;
            Content::Meta(Box::new(meta::Meta::read(&nca, header)?))
        } else {
            Content::Nca(Box::new(header))
        };
        Ok(Part { size, is_changed, lost_rights: is_changed && had_rights, content, ..other })
    }

    /// Finds out which metas change because of the NCAs that they list or the version that they ask for.
    fn settle_metas(&self, parts: &mut [Part], monitor: &Monitor) -> Result<()> {
        monitor.check()?;
        let changed: Vec<String> = parts.iter().filter(|p| p.is_changed).map(|p| p.entry.id().to_lowercase()).collect();
        // A new name helps nobody if no meta tells it.
        let is_listed = |id: &String| {
            let metas = parts.iter().filter_map(|part| if let Content::Meta(meta) = &part.content { Some(meta) } else { None });
            metas.into_iter().any(|meta| meta.lists_any(std::slice::from_ref(id)))
        };
        let mut ncas = parts.iter().filter(|part| part.is_changed && matches!(part.content, Content::Nca(_)));
        if !ncas.all(|part| is_listed(&part.entry.id().to_lowercase())) {
            return Err(Error::damaged("changed NCA that no cnmt lists"));
        }
        for part in parts {
            if let Content::Meta(meta) = &mut part.content {
                let lowered = self.lower_required_version && meta.lower_required_version(self.firmware.system_version());
                part.is_changed |= lowered || meta.lists_any(&changed);
            }
        }
        Ok(())
    }
}

fn unpacked_size(input: &Path) -> Result<u64> {
    let package = Package::open(input)?;
    if !package.entries.iter().any(Entry::is_nca) {
        return Err(Error::NothingInside);
    }
    let size = |entry: &Entry| match entry.is_ncz() {
        true => Ok(Ncz::open(package.read(entry)?)?.nca_size()),
        false => Ok(entry.size),
    };
    package.entries.iter().map(size).sum()
}

/// An entry of the package and what happens to it.
struct Part<'a> {
    entry: &'a Entry,
    /// Not compressed.
    size: u64,
    is_changed: bool,
    lost_rights: bool,
    content: Content,
}

enum Content {
    /// Any NCA but a meta, with the header it will have.
    Nca(Box<Header>),
    Meta(Box<meta::Meta>),
    Other,
}

impl Part<'_> {
    fn ending(&self) -> &'static str {
        if matches!(self.content, Content::Meta(_)) { ".cnmt.nca" } else { ".nca" }
    }

    /// Has the length of the final name, which is only known when everything is written.
    fn provisional_name(&self) -> String {
        if self.is_changed { format!("{}{}", "0".repeat(32), self.ending()) } else { nca_name(self.entry) }
    }

    /// Writes the entry and gives the SHA-256 of what was written.
    fn write(&self, package: &Package, new_hashes: &NewHashes, keys: &KeySet, file: &mut dyn Write, monitor: &Monitor) -> Result<[u8; 32]> {
        let mut written = Hashing { inner: file, hasher: Sha256::new() };
        if let (Content::Meta(meta), true) = (&self.content, self.is_changed) {
            written.write_all(&meta.build(new_hashes, keys)?)?;
            monitor.advance(self.size)?;
            return Ok(written.hasher.finalize().into());
        }
        let head = match &self.content {
            Content::Nca(header) if self.is_changed => header.seal(keys).to_vec(),
            _ => Vec::new(),
        };
        let mut original = Hashing { inner: Replacing { head: &head, inner: &mut written }, hasher: Sha256::new() };
        if self.entry.is_ncz() {
            Ncz::open(package.read(self.entry)?)?.unpack(true, &mut original, monitor)?;
        } else {
            stream::copy(&mut package.reader(self.entry)?, &mut original, monitor)?;
        }
        // New hashes would hide any damage for good.
        let original = original.hasher.finalize().into();
        if self.entry.is_nca() {
            super::convert::check_id(self.entry, original)?;
        }
        Ok(written.hasher.finalize().into())
    }
}

/// Puts `head` in the place of the first bytes.
struct Replacing<'a, W> {
    head: &'a [u8],
    inner: W,
}

impl<W: Write> Write for Replacing<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let (now, later) = self.head.split_at(self.head.len().min(bytes.len()));
        self.inner.write_all(now)?;
        self.inner.write_all(&bytes[now.len()..])?;
        self.head = later;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

const _: () = assert!(HEADER_SIZE < stream::STEP);

#[cfg(test)]
mod tests;
