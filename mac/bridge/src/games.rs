//! What is in the files of the Extract page.

use crate::{Note, Tone};
use cartlift::cards::{self, What};
use cartlift::engine::error::Error;
use cartlift::engine::extract::Parts as EngineParts;
use cartlift::engine::keys::KeySet;
use cartlift::engine::paths::display_name;
use cartlift::engine::scan::{Found, Obstacle, Offer, Scan, scan};
use cartlift::texts::{Language, Texts};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(uniffi::Record, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Parts {
    pub exefs: bool,
    pub romfs: bool,
    pub control: bool,
    pub dlc: bool,
}

/// A file with what was found in it.
#[derive(uniffi::Object)]
pub struct ScannedFile {
    pub(crate) path: PathBuf,
    found: Result<Scan, Error>,
}

#[uniffi::export]
impl ScannedFile {
    pub fn path(&self) -> String {
        self.path.display().to_string()
    }
}

impl ScannedFile {
    pub(crate) fn read(path: PathBuf, keys: Option<&KeySet>, language: Language) -> Self {
        // A bug in reading a broken file must not end the app.
        let found = catch_unwind(AssertUnwindSafe(|| scan(&path, keys, language.of_games()))).unwrap_or(Err(Error::Internal));
        Self { found, path }
    }

    pub(crate) fn is_readable(&self) -> bool {
        self.found.is_ok()
    }
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct GameRow {
    pub label: String,
    /// Its file.
    pub path: String,
    /// The name of the file, or that it is the same as in an earlier row.
    pub place: String,
    pub is_same_file: bool,
    /// Said beside it if a newer version takes its place.
    pub hint: Option<String>,
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct GameCard {
    /// 16 hex digits.
    pub id: String,
    pub name: Option<String>,
    pub version: Option<String>,
    /// JPEG or PNG.
    pub icon: Option<Vec<u8>>,
    pub rows: Vec<GameRow>,
    pub notes: Vec<Note>,
}

/// A file that isn't on a card: one that can't be read, or an NX file.
#[derive(uniffi::Record, Clone, Debug)]
pub struct OtherFile {
    pub path: String,
    pub name: String,
    pub note: Note,
}

/// Something that can be extracted, with its size or the reason why it can't be.
#[derive(uniffi::Record, Clone, Debug)]
pub struct PartOffer {
    pub label: String,
    pub hint: String,
    pub is_possible: bool,
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct Games {
    pub cards: Vec<GameCard>,
    pub others: Vec<OtherFile>,
    /// Program, game data, name and icons, DLC.
    pub parts: Vec<PartOffer>,
    /// Bytes for what is chosen.
    pub needed: Option<u64>,
    /// Something is chosen that can be had.
    pub has_work: bool,
}

impl Games {
    pub(crate) fn of(files: &[Arc<ScannedFile>], parts: Parts, texts: &Texts) -> Self {
        let titles = titles(files);
        let offer = offer(&titles);
        let nx_sizes = files.iter().filter_map(|file| match file.found {
            Ok(Scan::Nx { size }) => Some(size),
            _ => None,
        });
        let nx_sizes: Vec<u64> = nx_sizes.collect();
        let possible = Self::possible_parts(files, parts);
        let needed = offer.size(possible) + nx_sizes.iter().sum::<u64>();
        let part = |label: &str, offer: &Result<u64, Obstacle>| PartOffer {
            label: label.into(),
            hint: offer.as_ref().map_or_else(|obstacle| texts.obstacle(obstacle), |size| texts.size(*size)),
            is_possible: offer.is_ok(),
        };
        Self {
            parts: vec![
                part(texts.part_exefs, &offer.exefs),
                part(texts.part_romfs, &offer.romfs),
                part(texts.part_control, &offer.control),
                part(texts.part_dlc, &offer.dlc),
            ],
            cards: cards::cards(&titles).into_iter().map(|card| game_card(card, files, texts)).collect(),
            others: files.iter().filter_map(|file| other_file(file, texts)).collect(),
            needed: Some(needed).filter(|needed| *needed > 0),
            has_work: possible.exefs || possible.romfs || possible.control || possible.dlc || !nx_sizes.is_empty(),
        }
    }

    /// The chosen parts, without those that can't be had.
    pub(crate) fn possible_parts(files: &[Arc<ScannedFile>], parts: Parts) -> EngineParts {
        let offer = offer(&titles(files));
        EngineParts {
            exefs: parts.exefs && offer.exefs.is_ok(),
            romfs: parts.romfs && offer.romfs.is_ok(),
            control: parts.control && offer.control.is_ok(),
            dlc: parts.dlc && offer.dlc.is_ok(),
        }
    }
}

fn offer(titles: &[(usize, &Found)]) -> Offer {
    Offer::of(&titles.iter().map(|(_, title)| *title).collect::<Vec<_>>())
}

fn titles(files: &[Arc<ScannedFile>]) -> Vec<(usize, &Found)> {
    let titles = files.iter().enumerate().filter_map(|(index, file)| match &file.found {
        Ok(Scan::Titles(titles, _)) => Some(titles.iter().map(move |title| (index, title))),
        _ => None,
    });
    titles.flatten().collect()
}

fn game_card(card: cards::Card, files: &[Arc<ScannedFile>], texts: &Texts) -> GameCard {
    let trouble = card.trouble.as_ref().map(|trouble| Note::new(Tone::Warning, texts.obstacle(trouble)));
    // What else is in the same file can't be read.
    let unreadable = card.rows.iter().filter(|row| !row.is_same_file).filter_map(|row| match &files[row.file].found {
        Ok(Scan::Titles(_, Some(error))) => Some(Note::new(Tone::Warning, texts.error(error))),
        _ => None,
    });
    GameCard {
        id: format!("{:016X}", card.id),
        notes: trouble.into_iter().chain(unreadable).collect(),
        rows: card.rows.iter().map(|row| game_row(row, files, texts)).collect(),
        version: card.version.map(|version| (texts.version)(&version)),
        name: card.name,
        icon: card.icon.map(|icon| icon.to_vec()),
    }
}

fn game_row(row: &cards::Row, files: &[Arc<ScannedFile>], texts: &Texts) -> GameRow {
    GameRow {
        label: match &row.what {
            What::Game => texts.game.into(),
            What::Update(version) => (texts.update)(version),
            What::Dlc(count) => (texts.dlc)(*count),
        },
        path: files[row.file].path(),
        place: if row.is_same_file { texts.same_file.into() } else { display_name(&files[row.file].path) },
        is_same_file: row.is_same_file,
        hint: row.is_unused.then(|| texts.not_used.into()),
    }
}

fn other_file(file: &ScannedFile, texts: &Texts) -> Option<OtherFile> {
    let note = match &file.found {
        Ok(Scan::Titles(..)) => return None,
        Ok(Scan::Nx { .. }) => Note::new(Tone::Neutral, texts.nx_as_a_whole),
        Err(error) => Note::about_file(error, texts),
    };
    Some(OtherFile { path: file.path(), name: display_name(&file.path), note })
}
