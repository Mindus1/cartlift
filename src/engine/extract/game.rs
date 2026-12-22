use super::super::control::{Control, parse_nacp, read_control};
use super::super::error::{Error, Result};
use super::super::input::TitlePackage;
use super::super::keys::KeySet;
use super::super::monitor::{Monitor, Step};
use super::super::nca::Nca;
use super::super::nup::{Nup, NupPackage};
use super::super::output::{NewFile, TemporaryFolder, check_space};
use super::super::package::Entry;
use super::super::titles::{Kind, Title};
use super::super::tree::{self, Inputs, Item, Origin};
use super::super::{Source, contents};
use super::Extract;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The section of a program NCA with the code and the one with the data.
const EXEFS: usize = 0;
const ROMFS: usize = 1;

/// A game, an update or a DLC in one of the files.
#[derive(Clone, Copy)]
pub enum Member<'a> {
    Package { file: &'a str, package: &'a TitlePackage, title: &'a Title },
    Nup { file: &'a str, nup: &'a Arc<Nup>, package: &'a NupPackage },
}

impl<'a> Member<'a> {
    fn file(&self) -> &'a str {
        match self {
            Member::Package { file, .. } | Member::Nup { file, .. } => file,
        }
    }

    /// Kind, ID and version. A higher one is newer.
    fn identity(&self) -> (Kind, u64, u32) {
        match self {
            Member::Package { title, .. } => (title.kind, title.id, title.version),
            Member::Nup { package, .. } => (package.kind, package.id, package.version),
        }
    }

    fn missing_count(&self) -> usize {
        if let Member::Package { title, .. } = self { title.missing.len() } else { 0 }
    }

    /// Whether its files make sense without the game.
    fn needs_game(&self) -> bool {
        matches!(self, Member::Nup { package, .. } if package.kind == Kind::Update && !package.is_alone)
    }

    fn is_nup(&self) -> bool {
        matches!(self, Member::Nup { .. })
    }

    /// The files of a folder in a NUP. Packages have none that are ready to be written.
    fn nup_items(&self, folder: &str) -> Vec<Item> {
        let Member::Nup { nup, package, .. } = self else { return Vec::new() };
        let item = |(name, file): (&str, &super::super::nup::NupFile)| Item {
            name: name.to_owned(),
            size: file.size,
            origin: Origin::Nup { nup: Arc::clone(nup), file: file.clone() },
        };
        package.folder(folder).map(item).collect()
    }

    fn program(&self) -> Option<&'a Entry> {
        let Member::Package { package, title, .. } = self else { return None };
        Some(&package.package.entries[title.program?])
    }

    fn has_exefs(&self) -> bool {
        self.program().is_some() || !self.nup_items("exefs").is_empty()
    }
}

/// How much a program NCA holds, as its header tells.
#[derive(Clone, Copy, Default)]
struct Sizes {
    exefs: u64,
    romfs: u64,
    /// Extra work and space if the whole NCA has to be unpacked first.
    unpacked: u64,
}

pub struct Game<'a> {
    job: &'a Extract,
    keys: Option<&'a KeySet>,
    pub id: u64,
    /// The game first, then its updates from old to new.
    versions: Vec<Member<'a>>,
    dlc: Vec<Member<'a>>,
    inputs: &'a Inputs,
}

impl<'a> Game<'a> {
    pub fn new(job: &'a Extract, keys: Option<&'a KeySet>, id: u64, members: Vec<Member<'a>>, inputs: &'a Inputs) -> Self {
        // The same title in two files counts once, and the more complete one is better.
        let mut unique: BTreeMap<(Kind, u64, u32), Member> = BTreeMap::new();
        for member in members {
            let known = unique.entry(member.identity()).or_insert(member);
            if member.missing_count() < known.missing_count() {
                *known = member;
            }
        }
        let (dlc, versions): (Vec<_>, Vec<_>) = unique.into_values().partition(|m| m.identity().0 == Kind::Dlc);
        // They are sorted, so the newest version of each DLC comes last.
        let newest: BTreeMap<u64, Member> = dlc.into_iter().map(|member| (member.identity().1, member)).collect();
        let dlc = if job.parts.dlc { newest.into_values().collect() } else { Vec::new() };
        Self { job, keys, id, versions, dlc, inputs }
    }

    pub fn folder(&self) -> PathBuf {
        self.job.folder.join(format!("{:016X}", self.id))
    }

    fn keys(&self) -> Result<&'a KeySet> {
        self.keys.ok_or(Error::NoKeys)
    }

    fn wants_program(&self) -> bool {
        self.job.parts.exefs || self.job.parts.romfs
    }

    /// The version whose program counts.
    fn exefs_member(&self) -> Option<Member<'a>> {
        self.versions.iter().rev().find(|member| member.has_exefs()).copied()
    }

    /// The package that the merged RomFS begins with: the newest update, or the game.
    fn romfs_package(&self) -> Option<Member<'a>> {
        self.versions.iter().rev().find(|member| member.program().is_some()).copied()
    }

    /// The game itself, if it is in a package.
    fn game_package(&self) -> Option<Member<'a>> {
        self.versions.iter().find(|m| m.identity().0 == Kind::Game && m.program().is_some()).copied()
    }

    /// NUPs that lie over the RomFS of `below`. An NCA brings everything before it along.
    fn nup_layers(&self, below: Option<Member<'a>>) -> impl Iterator<Item = Member<'a>> {
        let newer = move |member: &Member| below.is_none_or(|below| member.identity() > below.identity());
        self.versions.iter().filter(|member| member.is_nup()).copied().filter(newer)
    }

    fn sizes(&self, member: Member) -> Sizes {
        let (Member::Package { package, .. }, Some(entry), Some(keys)) = (member, member.program(), self.keys) else {
            let size = |folder| member.nup_items(folder).iter().map(|item| item.size).sum();
            return Sizes { exefs: size("exefs"), romfs: size("romfs"), unpacked: 0 };
        };
        let Ok(header) = package.package.header(entry, keys) else { return Sizes::default() };
        let size = |index| header.section_range(index).map_or(0, |range| range.end - range.start);
        let unpacked = if entry.is_ncz() { header.nca_size() } else { 0 };
        Sizes { exefs: size(EXEFS), romfs: size(ROMFS), unpacked }
    }

    fn program_weight(&self) -> u64 {
        if !self.wants_program() {
            return 0;
        }
        let exefs = self.exefs_member().filter(|_| self.job.parts.exefs).map_or(0, |member| self.sizes(member).exefs);
        let romfs = self.versions.iter().filter(|_| self.job.parts.romfs).map(|member| self.sizes(*member).romfs);
        exefs + romfs.max().unwrap_or(0)
    }

    fn dlc_size(&self, member: Member) -> u64 {
        match member {
            Member::Package { package, title, .. } => {
                let size = |index: &usize| {
                    let entry = &package.package.entries[*index];
                    let header = self.keys.and_then(|keys| package.package.header(entry, keys).ok());
                    header.map_or(entry.size, |header| header.nca_size())
                };
                title.data.iter().map(size).sum()
            }
            Member::Nup { .. } => member.nup_items("romfs").iter().map(|item| item.size).sum(),
        }
    }

    fn unpack_weight(&self) -> u64 {
        let programs: u64 = self.versions.iter().map(|member| self.sizes(*member).unpacked).sum();
        let is_packed = |member: &&Member| match member {
            Member::Package { package, title, .. } => title.data.iter().any(|i| package.package.entries[*i].is_ncz()),
            Member::Nup { .. } => false,
        };
        let dlc: u64 = self.dlc.iter().filter(is_packed).map(|member| self.dlc_size(*member)).sum();
        dlc + if self.wants_program() { programs } else { 0 }
    }

    /// How much work it is, in bytes.
    pub fn weight(&self) -> u64 {
        let dlc: u64 = self.dlc.iter().map(|member| self.dlc_size(*member)).sum();
        self.program_weight() + dlc + self.unpack_weight()
    }

    /// Writes everything that is wanted and gives the number of files.
    pub fn extract(&self, monitor: &Monitor) -> Result<u64> {
        if !self.folder().exists() {
            check_space(&self.job.folder, self.weight())?;
        }
        self.tell_what_is_missing(monitor);
        let control = self.newest_control(monitor)?;
        let name = control.as_ref().and_then(|(control, _)| control.name.clone());
        let name = name.unwrap_or_else(|| format!("{:016X}", self.id));
        let mut written = 0;
        if self.wants_program() && !self.versions.is_empty() {
            written += self.extract_program(&name, monitor)?;
        }
        let info = control.map(|(control, files)| {
            let files = if self.job.parts.control { files } else { Vec::new() };
            (control, files)
        });
        if let Some((_, files)) = &info {
            written += self.write(&self.folder().join("control"), files.clone(), monitor)?;
        }
        for member in &self.dlc {
            let (_, id, _) = member.identity();
            monitor.step(Step::Extracting(format!("DLC {id:016X}")));
            written += monitor.attempt(member.file(), self.extract_dlc(*member, id, monitor))?.unwrap_or(0);
        }
        if let Some((control, _)) = info.filter(|_| written > 0) {
            monitor.attempt("info.txt", self.write_info(&control))?;
        }
        Ok(written)
    }

    fn write(&self, root: &Path, files: Vec<Item>, monitor: &Monitor) -> Result<u64> {
        tree::write(root, files, self.inputs, monitor)
    }

    fn tell_what_is_missing(&self, monitor: &Monitor) {
        for member in self.versions.iter().chain(&self.dlc) {
            let Member::Package { file, title, .. } = member else { continue };
            title.missing.iter().for_each(|id| monitor.problem(*file, Error::PartMissing(id.clone())));
            if title.more_programs && self.wants_program() {
                monitor.problem(*file, Error::MorePrograms);
            }
        }
    }

    /// The control data that counts, with its files.
    fn newest_control(&self, monitor: &Monitor) -> Result<Option<(Control, Vec<Item>)>> {
        for member in self.versions.iter().rev() {
            let found = match member {
                Member::Package { package, title, .. } => {
                    let Some(index) = title.control else { continue };
                    let entry = &package.package.entries[index];
                    let control = self.keys().and_then(|keys| {
                        let nca = package.package.small_nca(entry, keys, &package.title_keys)?;
                        let section = nca.section(0)?.ok_or(Error::damaged("control NCA without content"))?;
                        let files = contents::romfs(&nca.content(&section, None)?)?;
                        Ok((read_control(&nca, self.job.languages)?, files))
                    });
                    monitor.attempt(member.file(), control)?
                }
                Member::Nup { package, .. } => self.nup_control(member, package),
            };
            if found.is_some() {
                return Ok(found);
            }
        }
        Ok(None)
    }

    /// As files or, if there are none, from the records of the package.
    fn nup_control(&self, member: &Member, package: &NupPackage) -> Option<(Control, Vec<Item>)> {
        let mut files = ["control", "data/control"].map(|folder| member.nup_items(folder)).concat();
        let nacp = package.nacp.clone().unwrap_or_default();
        if files.is_empty() {
            let memory =
                |name: &str, bytes: &[u8]| Item { name: name.to_owned(), size: bytes.len() as u64, origin: Origin::Memory(bytes.into()) };
            files.extend(package.nacp.iter().map(|nacp| memory("control.nacp", nacp)));
            files.extend(package.icons.iter().map(|(name, icon)| memory(name, icon)));
        }
        (!files.is_empty()).then(|| (parse_nacp(&nacp, self.job.languages), files))
    }

    fn write_info(&self, control: &Control) -> Result<()> {
        let id = format!("{:016X}", self.id);
        let values = [&control.name, &control.publisher, &control.version, &Some(id)];
        let mut text = String::new();
        for (label, value) in self.job.labels.iter().zip(values) {
            text += &format!("{label}: {}\r\n", value.as_deref().unwrap_or("-"));
        }
        let target = self.folder().join("info.txt");
        self.inputs.check(&target)?;
        let mut file = NewFile::create(&target)?;
        file.write_all(text.as_bytes())?;
        file.finish()
    }

    fn extract_program(&self, name: &str, monitor: &Monitor) -> Result<u64> {
        let folder = TemporaryFolder::create(&self.job.folder)?;
        let mut programs = Programs { game: self, folder, monitor, open: Vec::new() };
        let parts = self.job.parts;
        let exefs = if parts.exefs { self.exefs_files(&mut programs, monitor)? } else { Vec::new() };
        let romfs = if parts.romfs { self.romfs_files(&mut programs, monitor)? } else { Vec::new() };
        let size = exefs.iter().chain(&romfs).map(|item| item.size).sum();
        let _stage = monitor.stage(self.program_weight(), size);
        monitor.step(Step::Extracting(name.to_owned()));
        let written = self.write(&self.folder().join("exefs"), exefs, monitor)?;
        Ok(written + self.write(&self.folder().join("romfs"), romfs, monitor)?)
    }

    fn exefs_files(&self, programs: &mut Programs<'_, 'a>, monitor: &Monitor) -> Result<Vec<Item>> {
        let Some(member) = self.exefs_member() else { return Ok(Vec::new()) };
        if member.is_nup() {
            return Ok(member.nup_items("exefs"));
        }
        let files = programs.section(member, EXEFS).and_then(|source| match source {
            Some(source) => contents::pfs0(&source),
            None => Err(Error::damaged("program without code")),
        });
        Ok(monitor.attempt(member.file(), files)?.unwrap_or_default())
    }

    fn romfs_files(&self, programs: &mut Programs<'_, 'a>, monitor: &Monitor) -> Result<Vec<Item>> {
        let below = self.romfs_package();
        let mut layers = Vec::new();
        if let Some(member) = below {
            let files = self.package_romfs(member, programs).and_then(|source| match source {
                Some(source) => contents::romfs(&source),
                None => Ok(Vec::new()),
            });
            // Without its lower part a merged file system would look complete.
            let Some(files) = monitor.attempt(member.file(), files)? else { return Ok(Vec::new()) };
            layers.push(files);
        }
        let mut nups = self.nup_layers(below).peekable();
        if nups.peek().is_none() {
            return Ok(layers.pop().unwrap_or_default());
        }
        let nups: Vec<Member> = nups.collect();
        let has_game = below.is_some() || nups.iter().any(|member| !member.needs_game());
        if let Some(member) = nups.iter().find(|_| !has_game) {
            // What the update brings along would look like all there is.
            monitor.problem(member.file(), Error::GameMissing);
            return Ok(Vec::new());
        }
        layers.extend(nups.iter().map(|member| member.nup_items("romfs")));
        Ok(tree::overlay(layers, monitor))
    }

    /// The RomFS of an update together with the game, or the one of the game.
    fn package_romfs(&self, member: Member<'a>, programs: &mut Programs<'_, 'a>) -> Result<Option<Source>> {
        if let Some(source) = programs.section(member, ROMFS)? {
            return Ok(Some(source));
        }
        match self.game_package() {
            // The update has none of its own.
            Some(game) if game.identity() != member.identity() => programs.section(game, ROMFS),
            Some(_) => Ok(None),
            None => Err(Error::GameMissing),
        }
    }

    fn extract_dlc(&self, member: Member, id: u64, monitor: &Monitor) -> Result<u64> {
        let root = self.folder().join("dlc").join(format!("{id:016X}"));
        let Member::Package { package, title, .. } = member else {
            let files = member.nup_items("romfs");
            let _stage = monitor.stage(self.dlc_size(member), files.iter().map(|item| item.size).sum());
            return self.write(&root, files, monitor);
        };
        let folder = TemporaryFolder::create(&self.job.folder)?;
        let mut files = Vec::new();
        for index in &title.data {
            let entry = &package.package.entries[*index];
            let _stage = entry.is_ncz().then(|| unpack_stage(monitor, member.file(), self.dlc_size(member)));
            let nca = package.package.nca(entry, self.keys()?, &package.title_keys, &folder, monitor)?;
            let section = nca.section(0)?.ok_or(Error::damaged("DLC without content"))?;
            if section.is_patch() {
                return Err(Error::Unsupported("update of a DLC".into()));
            }
            files.extend(contents::romfs(&nca.content(&section, None)?)?);
        }
        let _stage = monitor.stage(self.dlc_size(member), files.iter().map(|item| item.size).sum());
        self.write(&root, files, monitor)
    }
}

fn unpack_stage<'a>(monitor: &'a Monitor, file: &str, size: u64) -> super::super::monitor::Stage<'a> {
    monitor.step(Step::Unpacking(file.to_owned()));
    monitor.stage(size, size)
}

/// Program NCAs that are open. Unpacked ones are gone with the folder.
struct Programs<'b, 'a> {
    game: &'b Game<'a>,
    monitor: &'b Monitor,
    open: Vec<((Kind, u64, u32), Nca)>,
    folder: TemporaryFolder,
}

impl<'a> Programs<'_, 'a> {
    fn nca(&mut self, member: Member<'a>) -> Result<&Nca> {
        let identity = member.identity();
        let index = match self.open.iter().position(|(open, _)| *open == identity) {
            Some(index) => index,
            None => {
                let (Member::Package { package, file, .. }, Some(entry)) = (member, member.program()) else {
                    return Err(Error::Internal);
                };
                let unpacked = self.game.sizes(member).unpacked;
                let _stage = entry.is_ncz().then(|| unpack_stage(self.monitor, file, unpacked));
                let keys = self.game.keys()?;
                let nca = package.package.nca(entry, keys, &package.title_keys, &self.folder, self.monitor)?;
                self.open.push((identity, nca));
                self.open.len() - 1
            }
        };
        Ok(&self.open[index].1)
    }

    /// The file system in a section of a program, put together with the game if it is an update.
    fn section(&mut self, member: Member<'a>, index: usize) -> Result<Option<Source>> {
        let Some(section) = self.nca(member)?.section(index)? else { return Ok(None) };
        let base = if section.is_patch() { Some(self.game_data(index)?) } else { None };
        self.nca(member)?.content(&section, base).map(Some)
    }

    fn game_data(&mut self, index: usize) -> Result<Source> {
        let nca = self.nca(self.game.game_package().ok_or(Error::GameMissing)?)?;
        let section = nca.section(index)?.ok_or(Error::GameMissing)?;
        nca.data(&section, None)
    }
}
