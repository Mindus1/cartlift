//! From NSP, NSZ, XCI and XCZ to NSP and NSZ.

use super::super::error::{Error, Result};
use super::super::keys::{KeySet, TitleKeys, from_hex};
use super::super::monitor::{Monitor, Step};
use super::super::nca::Nca;
use super::super::ncz::{self, Ncz};
use super::super::output::{NewFile, TemporaryFolder};
use super::super::package::{Entry, Package, PackageWriter};
use super::super::stream;
use super::{Plan, Target};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::Path;

/// Reading a result again is that much faster than compressing it.
const VERIFY_SHARE: u64 = 8;

/// NCAs first, then tickets, certificates and the rest, each in the order they had.
pub fn in_order(package: &Package) -> Vec<&Entry> {
    let rank = |entry: &&Entry| match entry {
        entry if entry.is_nca() => 0,
        entry if entry.has_ending(".tik") => 1,
        entry if entry.has_ending(".cert") => 2,
        _ => 3,
    };
    let mut entries: Vec<&Entry> = package.entries.iter().collect();
    entries.sort_by_key(rank);
    entries
}

fn nca_size(package: &Package, entry: &Entry) -> Result<u64> {
    if entry.is_ncz() { Ok(Ncz::open(package.read(entry)?)?.nca_size()) } else { Ok(entry.size) }
}

pub fn plan(input: &Path, target: Target, keys: Option<&KeySet>) -> Result<Plan> {
    let package = Package::open(input)?;
    if !package.entries.iter().any(Entry::is_nca) {
        return Err(Error::NothingInside);
    }
    let mut size = 0;
    for entry in &package.entries {
        size += nca_size(&package, entry)?;
    }
    if target == Target::Nsp {
        return Ok(Plan { weight: size, space: size, packages: Vec::new() });
    }
    let keys = keys.ok_or(Error::NoKeys)?;
    let titles = package.title_keys(keys);
    let weight = package.entries.iter().map(|entry| nsz_weight(&package, entry, keys, &titles)).sum();
    // Nobody knows before how well it can be compressed, but this much will be needed.
    Ok(Plan { weight, space: size / 4, packages: Vec::new() })
}

pub fn to_nsp(input: &Path, result: &Path, monitor: &Monitor) -> Result<()> {
    let package = Package::open(input)?;
    let entries = in_order(&package);
    let names: Vec<String> = entries.iter().map(|entry| nca_name(entry)).collect();
    let mut writer = PackageWriter::create(result, &names)?;
    for (entry, name) in entries.into_iter().zip(names) {
        writer.add(|file| {
            write_unpacked(&package, entry, file, monitor)?;
            Ok(name)
        })?;
    }
    writer.finish()
}

/// `a.ncz` was `a.nca`.
pub fn nca_name(entry: &Entry) -> String {
    if entry.is_ncz() { with_last_letter(&entry.name, 'a') } else { entry.name.clone() }
}

fn with_last_letter(name: &str, letter: char) -> String {
    let mut name = name[..name.len() - 1].to_owned();
    name.push(letter);
    name
}

fn copy(package: &Package, entry: &Entry, file: &mut NewFile, monitor: &Monitor) -> Result<()> {
    monitor.step(Step::Copying(entry.name.clone()));
    let _stage = monitor.stage(entry.size, entry.size);
    stream::copy(&mut package.reader(entry)?, file, monitor)?;
    Ok(())
}

/// Writes an entry as it was before it was compressed.
fn write_unpacked(package: &Package, entry: &Entry, file: &mut NewFile, monitor: &Monitor) -> Result<()> {
    if !entry.is_ncz() {
        return copy(package, entry, file, monitor);
    }
    let ncz = Ncz::open(package.read(entry)?)?;
    monitor.step(Step::Unpacking(entry.name.clone()));
    let _stage = monitor.stage(ncz.nca_size(), ncz.nca_size());
    let mut hashing = Hashing { inner: file, hasher: Sha256::new() };
    ncz.unpack(true, &mut hashing, monitor)?;
    check_id(entry, hashing.hasher.finalize().into())
}

/// An NCA is named by its hash.
pub fn check_id(entry: &Entry, hash: [u8; 32]) -> Result<()> {
    match from_hex::<16>(entry.id()) {
        Some(id) if id != hash[..16] => Err(Error::damaged("hash of an NCA")),
        _ => Ok(()),
    }
}

/// Knows the SHA-256 of what went through it.
pub struct Hashing<W> {
    pub inner: W,
    pub hasher: Sha256,
}

impl<W: Write> Write for Hashing<W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let length = self.inner.write(bytes)?;
        self.hasher.update(&bytes[..length]);
        Ok(length)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

/// An NCA that will become an NCZ, or an NCZ that can be compressed anew. The rest is copied.
fn is_packable(package: &Package, entry: &Entry, keys: &KeySet, titles: &TitleKeys) -> bool {
    // The header is all that counts, and an NCZ begins with the one of its NCA.
    let nca = || Ok::<_, Error>((Nca::open(package.read(entry)?, keys, titles)?, nca_size(package, entry)?));
    entry.is_nca() && nca().is_ok_and(|(nca, size)| ncz::is_packable(&nca, size))
}

fn nsz_weight(package: &Package, entry: &Entry, keys: &KeySet, titles: &TitleKeys) -> u64 {
    let pack = |size: u64| size + size / VERIFY_SHARE;
    match nca_size(package, entry) {
        // Unpacked first, then compressed with the level that is wanted now.
        Ok(size) if is_packable(package, entry, keys, titles) => pack(size) + if entry.is_ncz() { size } else { 0 },
        _ => entry.size,
    }
}

pub fn to_nsz(input: &Path, result: &Path, level: i32, keys: &KeySet, monitor: &Monitor) -> Result<()> {
    let package = Package::open(input)?;
    let titles = package.title_keys(keys);
    let entries = in_order(&package);
    let names: Vec<String> = entries.iter().map(|entry| entry.name.clone()).collect();
    let mut writer = PackageWriter::create(result, &names)?;
    for entry in entries {
        let is_packable = is_packable(&package, entry, keys, &titles);
        if is_packable && entry.is_ncz() {
            let folder = TemporaryFolder::create(result.parent().ok_or(Error::Internal)?)?;
            let nca = unpacked(&package, entry, &folder, keys, &titles, monitor)?;
            add_packed(&mut writer, entry, &nca, level, monitor)?;
        } else if is_packable {
            let nca = Nca::open(package.read(entry)?, keys, &titles)?;
            add_packed(&mut writer, entry, &nca, level, monitor)?;
        } else {
            writer.add(|file| copy(&package, entry, file, monitor).map(|()| entry.name.clone()))?;
        }
    }
    writer.finish()
}

/// The NCA of an NCZ, exactly as it was.
fn unpacked(
    package: &Package,
    entry: &Entry,
    folder: &TemporaryFolder,
    keys: &KeySet,
    titles: &TitleKeys,
    monitor: &Monitor,
) -> Result<Nca> {
    let path = folder.path().join("nca");
    let mut file = NewFile::create(&path)?;
    write_unpacked(package, entry, &mut file, monitor)?;
    file.finish()?;
    Nca::open(super::super::package::open_file(&path)?, keys, titles)
}

fn add_packed(writer: &mut PackageWriter, entry: &Entry, nca: &Nca, level: i32, monitor: &Monitor) -> Result<()> {
    let size = nca.source().size()?;
    let mut hash = [0; 32];
    monitor.step(Step::Compressing(entry.name.clone()));
    let stage = monitor.stage(size, size);
    writer.add(|file| {
        hash = ncz::pack(nca, level, file, monitor)?;
        Ok(with_last_letter(&entry.name, 'z'))
    })?;
    drop(stage);
    // Whoever deletes the original afterwards relies on this.
    monitor.step(Step::Verifying(entry.name.clone()));
    let _stage = monitor.stage(size / VERIFY_SHARE, size);
    let mut hashing = Hashing { inner: std::io::sink(), hasher: Sha256::new() };
    Ncz::open(writer.written()?)?.unpack(true, &mut hashing, monitor)?;
    if hashing.hasher.finalize()[..] == hash { Ok(()) } else { Err(Error::Internal) }
}

use libhac::ReadAt;
