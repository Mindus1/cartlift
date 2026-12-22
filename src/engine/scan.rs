//! What the window shows about a file before a job runs.

use super::control::{Control, parse_nacp, read_control};
use super::error::{Error, Result};
use super::extract::Parts;
use super::input::{self, Input, TitlePackage};
use super::keys::KeySet;
use super::nca::Header;
use super::nup::NupPackage;
use super::titles::{Kind, Title, section};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug)]
pub enum Scan {
    /// The error is about titles in the file that can't be read.
    Titles(Vec<Found>, Option<Error>),
    Nx {
        size: u64,
    },
}

/// A game, an update or a DLC in a file.
#[derive(Clone, Debug)]
pub struct Found {
    pub kind: Kind,
    pub id: u64,
    pub game: u64,
    pub version: u32,
    pub control: Option<Control>,
    /// Rough sizes in bytes, zero if it isn't there.
    pub sizes: Sizes,
    /// The RomFS only makes sense together with the one of the game.
    pub needs_game: bool,
    /// It lies over older versions, which count, too.
    pub is_layer: bool,
    /// The name of the key without which the content can't be read.
    pub missing_key: Option<String>,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Sizes {
    pub exefs: u64,
    pub romfs: u64,
    pub control: u64,
}

pub fn scan(path: &Path, keys: Option<&KeySet>, languages: &[&str]) -> Result<Scan> {
    match input::open(path, keys)? {
        Input::Nx => Ok(Scan::Nx { size: std::fs::metadata(path)?.len() }),
        Input::Nup(nup) => Ok(Scan::Titles(nup.packages.iter().map(|package| from_nup(package, languages)).collect(), None)),
        Input::Package(mut package) => {
            let keys = keys.ok_or(Error::NoKeys)?;
            let trouble = std::mem::take(&mut package.troubles).into_iter().next();
            Ok(Scan::Titles(package.titles.iter().map(|title| from_package(&package, title, keys, languages)).collect(), trouble))
        }
    }
}

fn from_package(package: &TitlePackage, title: &Title, keys: &KeySet, languages: &[&str]) -> Found {
    let header = |index: usize| package.package.header(&package.package.entries[index], keys).ok();
    let program = title.program.and_then(header);
    let data: Vec<Header> = title.data.iter().filter_map(|index| header(*index)).collect();
    let size = |header: &Header, index| header.section_range(index).map_or(0, |range| range.end - range.start);
    let control = title.control.and_then(|index| {
        let entry = &package.package.entries[index];
        Some((entry.size, package.package.small_nca(entry, keys, &package.title_keys).ok()?))
    });
    let sizes = Sizes {
        exefs: program.as_ref().map_or(0, |header| size(header, 0)),
        romfs: program.iter().map(|header| size(header, 1)).chain(data.iter().map(|header| size(header, 0))).sum(),
        control: control.as_ref().map_or(0, |(size, _)| *size),
    };
    let missing_key = program.iter().chain(&data).find_map(|header| match header.content_key(keys, &package.title_keys) {
        Err(Error::MissingKey(name)) => Some(name),
        _ => None,
    });
    Found {
        kind: title.kind,
        id: title.id,
        game: title.game,
        version: title.version,
        control: control.and_then(|(_, nca)| read_control(&nca, languages).ok()),
        sizes,
        // One that is complete by itself needs nothing else.
        needs_game: title.kind == Kind::Update && !program.as_ref().and_then(|header| section(header, 1)).is_some_and(|s| !s.is_patch()),
        is_layer: false,
        missing_key,
    }
}

fn from_nup(package: &NupPackage, languages: &[&str]) -> Found {
    let size = |folder| package.folder(folder).map(|(_, file)| file.size).sum();
    let icon = languages.iter().find_map(|language| {
        let name = format!("icon_{language}.dat");
        package.icons.iter().find(|(found, _)| *found == name)
    });
    let icon = icon.or(package.icons.first()).map(|(_, icon)| icon.clone());
    let nacp = package.nacp.as_deref().map(|nacp| Control { icon, ..parse_nacp(nacp, languages) });
    let sizes = Sizes {
        exefs: size("exefs"),
        romfs: size("romfs"),
        control: size("control") + package.nacp.as_ref().map_or(0, |nacp| nacp.len() as u64),
    };
    Found {
        kind: package.kind,
        id: package.id,
        game: package.game,
        version: package.version,
        control: nacp,
        sizes,
        is_layer: true,
        needs_game: package.kind == Kind::Update && !package.is_alone,
        missing_key: None,
    }
}

/// Why a part can't be extracted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Obstacle {
    NotInFiles,
    GameMissing,
    MissingKey(String),
}

/// What there is of each part over all files: its size, or what is in the way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub exefs: Result<u64, Obstacle>,
    pub romfs: Result<u64, Obstacle>,
    pub control: Result<u64, Obstacle>,
    pub dlc: Result<u64, Obstacle>,
}

impl Offer {
    pub fn of(titles: &[&Found]) -> Self {
        let mut games: BTreeMap<u64, Vec<&Found>> = BTreeMap::new();
        titles.iter().for_each(|title| games.entry(title.game).or_default().push(title));
        let over_all = |of_game: fn(&[&Found]) -> Result<u64, Obstacle>| {
            games.values().map(|titles| of_game(titles)).reduce(better).unwrap_or(Err(Obstacle::NotInFiles))
        };
        Self { exefs: over_all(exefs), romfs: over_all(romfs), control: over_all(control), dlc: over_all(dlc) }
    }

    /// About how much space the chosen parts take.
    pub fn size(&self, parts: Parts) -> u64 {
        let of = |part: &Result<u64, Obstacle>, wanted: bool| if wanted { *part.as_ref().unwrap_or(&0) } else { 0 };
        of(&self.exefs, parts.exefs) + of(&self.romfs, parts.romfs) + of(&self.control, parts.control) + of(&self.dlc, parts.dlc)
    }
}

/// Sizes add up. An obstacle only counts if no game is free of it, and a precise one says more.
fn better(a: Result<u64, Obstacle>, b: Result<u64, Obstacle>) -> Result<u64, Obstacle> {
    match (a, b) {
        (Ok(a), Ok(b)) => Ok(a + b),
        (Ok(size), Err(_)) | (Err(_), Ok(size)) => Ok(size),
        (Err(Obstacle::NotInFiles), other) => other,
        (first, _) => first,
    }
}

fn versions<'a>(titles: &'a [&Found]) -> impl Iterator<Item = &'a Found> {
    titles.iter().copied().filter(|title| title.kind != Kind::Dlc)
}

fn newest<'a>(titles: impl Iterator<Item = &'a Found>) -> Option<&'a Found> {
    titles.max_by_key(|title| (title.kind, title.version))
}

fn readable(title: &Found, size: u64) -> Result<u64, Obstacle> {
    title.missing_key.clone().map_or(Ok(size), |key| Err(Obstacle::MissingKey(key)))
}

fn exefs(titles: &[&Found]) -> Result<u64, Obstacle> {
    let title = newest(versions(titles).filter(|title| title.sizes.exefs > 0)).ok_or(Obstacle::NotInFiles)?;
    readable(title, title.sizes.exefs)
}

fn romfs(titles: &[&Found]) -> Result<u64, Obstacle> {
    let title = newest(versions(titles)).ok_or(Obstacle::NotInFiles)?;
    let has_game = titles.iter().any(|title| title.kind == Kind::Game);
    if title.needs_game && !has_game {
        return Err(Obstacle::GameMissing);
    }
    // Updates in between are of no use, so their keys don't matter.
    for title in versions(titles).filter(|other| other.kind == Kind::Game || other.version == title.version) {
        readable(title, 0)?;
    }
    match versions(titles).map(|title| title.sizes.romfs).max() {
        None | Some(0) => Err(Obstacle::NotInFiles),
        Some(size) => Ok(size),
    }
}

fn control(titles: &[&Found]) -> Result<u64, Obstacle> {
    let title = newest(versions(titles).filter(|title| title.sizes.control > 0));
    title.map(|title| title.sizes.control).ok_or(Obstacle::NotInFiles)
}

fn dlc(titles: &[&Found]) -> Result<u64, Obstacle> {
    let mut newest: BTreeMap<u64, &Found> = BTreeMap::new();
    for title in titles.iter().filter(|title| title.kind == Kind::Dlc) {
        let known = newest.entry(title.id).or_insert(title);
        if title.version > known.version {
            *known = title;
        }
    }
    newest.into_values().map(|title| readable(title, title.sizes.romfs)).reduce(better).unwrap_or(Err(Obstacle::NotInFiles))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fixture::{self, DLC, GAME, TitleSpec};

    fn found(titles: &[&TitleSpec]) -> Vec<Found> {
        let folder = fixture::folder("scan");
        let path = folder.write("a.nsp", fixture::pfs0(&fixture::joined(titles)));
        match scan(&path, Some(fixture::keys()), &["German"]).unwrap() {
            Scan::Titles(titles, None) => titles,
            Scan::Titles(_, trouble) => panic!("{trouble:?}"),
            Scan::Nx { .. } => panic!("that isn't an NX"),
        }
    }

    fn offer(titles: &[&TitleSpec]) -> Offer {
        let found = found(titles);
        Offer::of(&found.iter().collect::<Vec<_>>())
    }

    fn update() -> TitleSpec {
        TitleSpec::update(&TitleSpec::game(), 0x10000, &[("/hello.txt", b"new")])
    }

    #[test]
    fn a_game_with_name_and_icon() {
        let found = found(&[&TitleSpec::game(), &TitleSpec::dlc(DLC, 0, &[("/x", b"x")])]);
        let control = found[0].control.as_ref().unwrap();
        assert_eq!((found[0].id, control.name.as_deref()), (GAME, Some("Test Game")));
        assert!(control.icon.is_some() && found[0].sizes.exefs > 0 && found[0].sizes.romfs > 5000);
        assert_eq!((found[1].kind, found[1].game), (Kind::Dlc, GAME));
    }

    #[test]
    fn everything_that_is_there_is_offered() {
        let offer = offer(&[&TitleSpec::game(), &update(), &TitleSpec::dlc(DLC, 0, &[("/x", b"x")])]);
        assert!(offer.exefs.is_ok() && offer.romfs.is_ok() && offer.control.is_ok() && offer.dlc.is_ok());
        let only_dlc = Parts { exefs: false, romfs: false, control: false, dlc: true };
        assert_eq!(offer.size(only_dlc), offer.dlc.clone().unwrap());
        assert!(offer.size(Parts::ALL) > offer.size(only_dlc));
    }

    #[test]
    fn a_complete_update_needs_no_game_and_old_keys_do_not_matter() {
        let mut complete = update();
        complete.ncas[0].sections[1] = crate::engine::fixture::SectionSpec::romfs(&[("/all", b"x")]);
        assert!(offer(&[&complete]).romfs.is_ok());
        let mut old = TitleSpec::update(&TitleSpec::game(), 0x8000, &[("/hello.txt", b"old")]);
        old.ncas[0].generation = 30;
        assert!(offer(&[&TitleSpec::game(), &old, &update()]).romfs.is_ok());
    }

    #[test]
    fn what_cannot_be_had_says_why() {
        let alone = offer(&[&update()]);
        assert!(alone.exefs.is_ok());
        assert_eq!((alone.romfs, alone.dlc), (Err(Obstacle::GameMissing), Err(Obstacle::NotInFiles)));

        let mut newer = TitleSpec::game();
        newer.ncas[0].generation = 30;
        let key = Err(Obstacle::MissingKey("key_area_key_application_1d".into()));
        let locked = offer(&[&newer]);
        assert_eq!((&locked.exefs, &locked.romfs), (&key, &key));
        assert!(locked.control.is_ok());
        assert_eq!(Offer::of(&[]).exefs, Err(Obstacle::NotInFiles));
    }
}
