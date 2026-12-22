//! Which game, updates and DLC a package holds, and which NCAs belong to each.

use super::error::{Error, Result};
use super::keys::{KeySet, TitleKeys, to_hex};
use super::nca::{ContentType, Header, SECTION_COUNT, Section};
use super::package::{Entry, Package};
use libhac::ReadAt;
use libhac::cnmt::{Cnmt, ContentEntryType, MetaType};
use libhac::partition::PartitionFs;

const LARGEST_CNMT: u64 = 16 << 20;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Kind {
    Game,
    Update,
    Dlc,
}

#[derive(Clone, Debug)]
pub struct Title {
    pub kind: Kind,
    pub id: u64,
    /// The ID of the game it belongs to. For a game its own.
    pub game: u64,
    pub version: u32,
    /// These are positions in the entries of the package.
    pub program: Option<usize>,
    pub control: Option<usize>,
    pub data: Vec<usize>,
    /// NCAs that are listed, but not in the package.
    pub missing: Vec<String>,
    /// There are programs besides the first one.
    pub more_programs: bool,
}

/// The game that an add-on belongs to if nothing else says so.
pub fn game_of_dlc(id: u64) -> u64 {
    id.wrapping_sub(0x1000) & !0xFFF
}

/// Gives all titles that can be read, and why others can't. Without any title that is the error.
pub fn read_titles(package: &Package, keys: &KeySet, titles: &TitleKeys) -> Result<(Vec<Title>, Vec<Error>)> {
    let mut troubles = Vec::new();
    let metas: Vec<&Entry> = package.entries.iter().filter(|e| e.is_nca() && e.name.contains(".cnmt.")).collect();
    let mut found = Vec::new();
    for meta in &metas {
        match read_cnmt(package, meta, keys, titles) {
            Ok(cnmt) => found.extend(from_cnmt(package, &cnmt)),
            Err(error) => troubles.push(error),
        }
    }
    if metas.is_empty() {
        found = from_ncas(package, keys, &mut troubles);
    }
    if found.is_empty() { Err(troubles.into_iter().next().unwrap_or(Error::NothingInside)) } else { Ok((found, troubles)) }
}

fn read_cnmt(package: &Package, entry: &Entry, keys: &KeySet, titles: &TitleKeys) -> Result<Cnmt> {
    let nca = package.small_nca(entry, keys, titles)?;
    let section = nca.section(0)?.ok_or(Error::damaged("meta NCA without content"))?;
    let content = nca.content(&section, None)?;
    let files = PartitionFs::parse_pfs0(&content)?;
    let file = files.entries().iter().find(|file| file.name.ends_with(".cnmt") && file.size <= LARGEST_CNMT);
    let file = file.ok_or(Error::damaged("meta NCA without cnmt"))?;
    Ok(Cnmt::parse(&content.read_vec(file.offset, file.size as usize)?)?)
}

fn from_cnmt(package: &Package, cnmt: &Cnmt) -> Option<Title> {
    let kind = match cnmt.meta_type {
        MetaType::APPLICATION => Kind::Game,
        MetaType::PATCH => Kind::Update,
        MetaType::ADD_ON_CONTENT => Kind::Dlc,
        _ => return None,
    };
    let id = cnmt.title_id.0;
    let game = match (kind, cnmt.application_title_id().0) {
        (Kind::Game, _) => id,
        (Kind::Update, 0) => id & !0xFFF,
        (Kind::Dlc, 0) => game_of_dlc(id),
        (_, game) => game,
    };
    let mut missing = Vec::new();
    let mut find = |wanted: ContentEntryType| -> Vec<usize> {
        let mut contents: Vec<_> = cnmt.content_entries.iter().filter(|c| c.content_type == wanted).collect();
        contents.sort_by_key(|content| content.id_offset);
        contents
            .into_iter()
            .filter_map(|content| {
                let id = to_hex(&content.nca_id.0);
                let position = package.entries.iter().position(|e| e.is_nca() && e.id().eq_ignore_ascii_case(&id));
                if position.is_none() {
                    missing.push(id);
                }
                position
            })
            .collect()
    };
    let programs = find(ContentEntryType::PROGRAM);
    let control = find(ContentEntryType::CONTROL).first().copied();
    let data = if kind == Kind::Dlc { find(ContentEntryType::DATA) } else { Vec::new() };
    let more_programs = programs.len() > 1;
    let version = cnmt.title_version;
    Some(Title { kind, id, game, version, program: programs.first().copied(), control, data, missing, more_programs })
}

/// Without a cnmt the NCAs have to tell: a program that patches another one is an update.
fn from_ncas(package: &Package, keys: &KeySet, troubles: &mut Vec<Error>) -> Vec<Title> {
    let mut titles: Vec<Title> = Vec::new();
    let mut controls = Vec::new();
    for (position, entry) in package.entries.iter().enumerate().filter(|(_, entry)| entry.is_nca()) {
        let header = match package.header(entry, keys) {
            Ok(header) => header,
            Err(error) => {
                troubles.push(error);
                continue;
            }
        };
        let id = header.title_id().0;
        let (kind, game) = match header.content_type() {
            ContentType::Program if is_patch(&header) => (Kind::Update, id & !0xFFF),
            ContentType::Program => (Kind::Game, id & !0xFFF),
            ContentType::Data if id & 0xFFF != 0 => (Kind::Dlc, game_of_dlc(id)),
            ContentType::Control => {
                controls.push((header.sdk_version(), position, id & !0xFFF));
                continue;
            }
            _ => continue,
        };
        let id = if kind == Kind::Dlc { id } else { game };
        let index = titles.iter().position(|title| (title.kind, title.id) == (kind, id)).unwrap_or_else(|| {
            titles.push(empty_title(kind, id, game));
            titles.len() - 1
        });
        let title = &mut titles[index];
        if kind == Kind::Dlc {
            title.data.push(position);
        } else if title.program.is_none() {
            title.program = Some(position);
        } else {
            title.more_programs = true;
        }
    }
    // The control data that was made last belongs to the update.
    controls.sort();
    for (_, position, game) in controls {
        let owners = titles.iter_mut().filter(|title| title.game == game && title.kind != Kind::Dlc);
        match owners.max_by_key(|title| title.kind) {
            Some(title) => title.control = Some(position),
            None => titles.push(Title { control: Some(position), ..empty_title(Kind::Game, game, game) }),
        }
    }
    titles
}

fn empty_title(kind: Kind, id: u64, game: u64) -> Title {
    let (missing, data) = (Vec::new(), Vec::new());
    Title { kind, id, game, version: 0, program: None, control: None, data, missing, more_programs: false }
}

fn is_patch(header: &Header) -> bool {
    (0..SECTION_COUNT).any(|index| section(header, index).is_some_and(|section| section.is_patch()))
}

pub fn section(header: &Header, index: usize) -> Option<Section> {
    Section::parse(header.section_range(index)?, header.section(index)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fixture::{self, DLC, File, GAME, TitleSpec, UPDATE};

    fn titles(files: &[File]) -> Vec<Title> {
        let folder = fixture::folder("titles");
        let package = Package::open(&folder.write("a.nsp", fixture::pfs0(files))).unwrap();
        read_titles(&package, fixture::keys(), &TitleKeys::new()).unwrap().0
    }

    fn all() -> (TitleSpec, TitleSpec, TitleSpec) {
        let game = TitleSpec::game();
        let update = TitleSpec::update(&game, 0x20000, &[("/hello.txt", b"hello again, longer")]);
        (game, update, TitleSpec::dlc(DLC, 0, &[("/dlc.bin", b"more")]))
    }

    #[test]
    fn the_cnmt_says_what_belongs_together() {
        let (game, update, dlc) = all();
        let found = titles(&fixture::joined(&[&game, &update, &dlc]));
        let summary: Vec<_> = found.iter().map(|t| (t.kind, t.id, t.game, t.version)).collect();
        assert_eq!(summary, [(Kind::Game, GAME, GAME, 0), (Kind::Update, UPDATE, GAME, 0x20000), (Kind::Dlc, DLC, GAME, 0)]);
        assert_eq!((found[0].program, found[0].control), (Some(0), Some(1)));
        assert_eq!((found[1].program, found[1].control), (Some(3), Some(4)));
        assert_eq!(found[2].data, [6]);
        assert!(found.iter().all(|title| title.missing.is_empty() && !title.more_programs));
    }

    #[test]
    fn without_cnmt_the_ncas_decide() {
        let (game, update, dlc) = all();
        let files = [update.bare(), game.bare(), dlc.bare()].concat();
        let found = titles(&files);
        let summary: Vec<_> = found.iter().map(|t| (t.kind, t.game, t.program, t.control, t.data.clone())).collect();
        // The newer control data goes to the update, the other one is of no use.
        assert_eq!(
            summary,
            [
                (Kind::Update, GAME, Some(0), Some(1), vec![]),
                (Kind::Game, GAME, Some(2), None, vec![]),
                (Kind::Dlc, GAME, None, None, vec![4])
            ]
        );
    }

    #[test]
    fn listed_ncas_that_are_not_there_are_named() {
        let mut files = TitleSpec::game().files();
        let (name, _) = files.remove(0);
        let found = titles(&files);
        assert_eq!(found[0].missing, [name.trim_end_matches(".nca")]);
        assert_eq!(found[0].program, None);
    }

    #[test]
    fn a_title_that_cannot_be_read_does_not_hide_the_others() {
        let folder = fixture::folder("titles-trouble");
        let (game, update, _) = all();
        let files = fixture::joined(&[&game, &update.encrypted_for(20, false)]);
        let package = Package::open(&folder.write("a.nsp", fixture::pfs0(&files))).unwrap();
        let (found, troubles) = read_titles(&package, fixture::keys(), &TitleKeys::new()).unwrap();
        assert_eq!((found.len(), found[0].kind), (1, Kind::Game));
        assert!(matches!(&troubles[..], [Error::MissingKey(_)]));
    }

    #[test]
    fn the_game_of_an_add_on() {
        assert_eq!(game_of_dlc(DLC), GAME);
        assert_eq!(game_of_dlc(5), 0xFFFF_FFFF_FFFF_F000);
    }
}
