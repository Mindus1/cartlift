//! From the files on the page to a card for each game.

use crate::engine::scan::{Found, Obstacle, Offer};
use crate::engine::titles::Kind;
use gpui_kit::{Image, ImageFormat};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Everything about one game, whatever files it comes from.
pub struct Card {
    pub id: u64,
    pub name: Option<String>,
    pub version: Option<String>,
    pub icon: Option<Arc<Image>>,
    pub rows: Vec<Row>,
    /// Why not everything of this game can be extracted.
    pub trouble: Option<Obstacle>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub what: What,
    /// The position of the file on the page.
    pub file: usize,
    /// The name of the file already stands in an earlier row.
    pub is_same_file: bool,
    /// A newer version takes its place.
    pub is_unused: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    Game,
    Update(String),
    /// How many there are in the file.
    Dlc(usize),
}

/// `titles` come with the position of their file.
pub fn cards(titles: &[(usize, &Found)]) -> Vec<Card> {
    let mut games: BTreeMap<u64, Vec<(usize, &Found)>> = BTreeMap::new();
    titles.iter().for_each(|(file, title)| games.entry(title.game).or_default().push((*file, title)));
    games.into_iter().map(|(id, titles)| card(id, titles)).collect()
}

fn card(id: u64, mut titles: Vec<(usize, &Found)>) -> Card {
    // The game, then updates from new to old, then DLC in the order of the files.
    titles.sort_by_key(|(file, title)| {
        let version = if title.kind == Kind::Update { u32::MAX - title.version } else { 0 };
        (title.kind, version, *file)
    });
    let newest_first = || {
        let updates = titles.iter().filter(|(_, title)| title.kind == Kind::Update);
        updates.chain(titles.iter().filter(|(_, title)| title.kind == Kind::Game)).filter_map(|(_, title)| title.control.as_ref())
    };
    let mut rows: Vec<Row> = Vec::new();
    let mut has_update = false;
    for (file, title) in &titles {
        let (what, is_unused) = match title.kind {
            Kind::Game => (What::Game, rows.iter().any(|row| row.what == What::Game)),
            Kind::Update => (What::Update(version_text(title)), std::mem::replace(&mut has_update, true) && !title.is_layer),
            Kind::Dlc => match rows.last_mut() {
                Some(Row { what: What::Dlc(count), file: last, .. }) if last == file => {
                    *count += 1;
                    continue;
                }
                _ => (What::Dlc(1), false),
            },
        };
        let is_same_file = rows.iter().any(|row| row.file == *file);
        rows.push(Row { what, file: *file, is_same_file, is_unused });
    }
    let icon = newest_first().find_map(|control| control.icon.as_deref()).and_then(image);
    Card {
        id,
        name: newest_first().find_map(|control| control.name.clone()),
        version: newest_first().find_map(|control| control.version.clone()),
        icon,
        rows,
        trouble: trouble(&titles.iter().map(|(_, title)| *title).collect::<Vec<_>>()),
    }
}

/// That something isn't in the files is no trouble. The options tell that.
fn trouble(titles: &[&Found]) -> Option<Obstacle> {
    let Offer { exefs, romfs, control, dlc } = Offer::of(titles);
    [exefs, romfs, control, dlc].into_iter().filter_map(Result::err).find(|obstacle| *obstacle != Obstacle::NotInFiles)
}

/// What the game calls its version, or the number that counts for the console.
fn version_text(title: &Found) -> String {
    let named = title.control.as_ref().and_then(|control| control.version.clone());
    named.unwrap_or_else(|| format!("v{}", title.version))
}

fn image(bytes: &[u8]) -> Option<Arc<Image>> {
    let format = match bytes {
        [0xFF, 0xD8, 0xFF, ..] => ImageFormat::Jpeg,
        [0x89, b'P', b'N', b'G', ..] => ImageFormat::Png,
        _ => return None,
    };
    Some(Arc::new(Image::from_bytes(format, bytes.to_vec())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::control::Control;

    fn title(kind: Kind, id: u64, version: u32, name: &str) -> Found {
        let control = Control { name: Some(name.into()), version: Some(format!("1.{version}")), ..Control::default() };
        let control = (kind != Kind::Dlc).then_some(control);
        Found { kind, id, game: 0x1000, version, control, sizes: Default::default(), needs_game: false, is_layer: false, missing_key: None }
    }

    #[test]
    fn a_file_is_named_once_and_old_versions_are_marked() {
        let titles = [
            title(Kind::Dlc, 0x2001, 0, ""),
            title(Kind::Update, 0x1800, 1, "Old name"),
            title(Kind::Game, 0x1000, 0, "Game"),
            title(Kind::Update, 0x1800, 2, "New name"),
            title(Kind::Dlc, 0x2002, 0, ""),
            title(Kind::Dlc, 0x2003, 0, ""),
        ];
        let files = [0, 0, 0, 1, 0, 2];
        let titles: Vec<_> = files.into_iter().zip(&titles).collect();
        let cards = cards(&titles);
        assert_eq!((cards.len(), cards[0].name.as_deref(), cards[0].version.as_deref()), (1, Some("New name"), Some("1.2")));
        let row = |what, file, is_same_file, is_unused| Row { what, file, is_same_file, is_unused };
        assert_eq!(
            cards[0].rows,
            [
                row(What::Game, 0, false, false),
                row(What::Update("1.2".into()), 1, false, false),
                row(What::Update("1.1".into()), 0, true, true),
                row(What::Dlc(2), 0, true, false),
                row(What::Dlc(1), 2, false, false),
            ]
        );
    }

    #[test]
    fn a_card_tells_what_is_in_the_way() {
        let update = Found { needs_game: true, ..title(Kind::Update, 0x1800, 1, "Update") };
        assert_eq!(cards(&[(0, &update)])[0].trouble, Some(Obstacle::GameMissing));
        let game = title(Kind::Game, 0x1000, 0, "Game");
        assert_eq!(cards(&[(0, &update), (0, &game)])[0].trouble, None);
    }

    #[test]
    fn each_game_has_its_own_card() {
        let other = Found { game: 0x5000, id: 0x5000, ..title(Kind::Game, 0, 0, "Other") };
        let game = title(Kind::Game, 0x1000, 0, "Game");
        assert_eq!(cards(&[(0, &other), (0, &game)]).iter().map(|card| card.id).collect::<Vec<_>>(), [0x1000, 0x5000]);
    }
}
