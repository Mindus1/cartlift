//! Name, publisher, version and icon of a game.

use super::Source;
use super::error::Result;
use super::nca::Nca;
use libhac::ReadAt;
use libhac::romfs::{RomFs, RomFsFile};

const SLOT: usize = 0x300;
const TITLES_SIZE: usize = 0x3000;
const LARGEST_NACP: u64 = 1 << 20;
const LARGEST_ICON: u64 = 4 << 20;

/// The languages of a game in the order of its titles, as its icons are named.
pub const LANGUAGES: [&str; 16] = [
    "AmericanEnglish",
    "BritishEnglish",
    "Japanese",
    "French",
    "German",
    "LatinAmericanSpanish",
    "Spanish",
    "Italian",
    "Dutch",
    "CanadianFrench",
    "Portuguese",
    "Russian",
    "Korean",
    "TraditionalChinese",
    "SimplifiedChinese",
    "BrazilianPortuguese",
];

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct Control {
    pub name: Option<String>,
    pub publisher: Option<String>,
    pub version: Option<String>,
    /// JPEG or PNG, as it is in the game.
    pub icon: Option<Vec<u8>>,
}

/// Reads what is there, first in the `preferred` languages.
pub fn read_control(nca: &Nca, preferred: &[&str]) -> Result<Control> {
    let Some(section) = nca.section(0)? else { return Ok(Control::default()) };
    let content = nca.content(&section, None)?;
    let files = RomFs::open(&content)?.files()?;
    let nacp = files.iter().find(|file| file.path == "/control.nacp" && file.size <= LARGEST_NACP);
    let nacp = nacp.map(|file| read_file(&content, file)).transpose()?.unwrap_or_default();
    let icon = icon_file(&files, preferred).map(|file| read_file(&content, file)).transpose()?;
    Ok(Control { icon, ..parse_nacp(&nacp, preferred) })
}

fn read_file(content: &Source, file: &RomFsFile) -> Result<Vec<u8>> {
    Ok(content.read_vec(file.offset, file.size as usize)?)
}

fn icon_file<'a>(files: &'a [RomFsFile], preferred: &[&str]) -> Option<&'a RomFsFile> {
    in_order(preferred).find_map(|index| {
        let path = format!("/icon_{}.dat", LANGUAGES[index]);
        files.iter().find(|file| file.path == path && file.size <= LARGEST_ICON)
    })
}

/// The preferred languages, then all others.
fn in_order(preferred: &[&str]) -> impl Iterator<Item = usize> {
    let first: Vec<_> = preferred.iter().filter_map(|name| LANGUAGES.iter().position(|l| l == name)).collect();
    first.into_iter().chain(0..LANGUAGES.len())
}

pub fn parse_nacp(nacp: &[u8], preferred: &[&str]) -> Control {
    let version = nacp.get(0x3060..0x3070).and_then(readable);
    let titles = titles(nacp);
    let titles: Vec<&[u8]> = titles.as_chunks::<SLOT>().0.iter().map(|slot| &slot[..]).collect();
    let text = |at: std::ops::Range<usize>| {
        in_order(preferred).chain(LANGUAGES.len()..titles.len()).find_map(|i| readable(&titles.get(i)?[at.clone()]))
    };
    Control { name: text(0..0x200), publisher: text(0x200..0x300), version, icon: None }
}

/// The slots with name and publisher. Newer games may have them compressed.
fn titles(nacp: &[u8]) -> Vec<u8> {
    let Some(stored) = nacp.get(..TITLES_SIZE) else { return Vec::new() };
    match nacp.get(0x3215) {
        Some(0) => stored.to_vec(),
        Some(1) => {
            let size = usize::from(u16::from_le_bytes([stored[0], stored[1]]));
            let packed = stored.get(2..2 + size).unwrap_or_default();
            miniz_oxide::inflate::decompress_to_vec_with_limit(packed, 2 * TITLES_SIZE).unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

/// Text up to the first zero, if it is real text in one line.
fn readable(raw: &[u8]) -> Option<String> {
    let end = raw.iter().position(|byte| *byte == 0).unwrap_or(raw.len());
    one_line(std::str::from_utf8(&raw[..end]).ok()?)
}

pub fn one_line(text: &str) -> Option<String> {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let is_invisible = |c: char| {
        c.is_control()
            || matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{FEFF}' | '\u{FFF9}'..='\u{FFFF}')
    };
    (!line.is_empty() && !line.contains(is_invisible)).then_some(line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fixture;
    use crate::engine::keys::TitleKeys;
    use std::sync::Arc;

    fn put(nacp: &mut [u8], slot: usize, name: &str, publisher: &str) {
        nacp[slot * SLOT..][..name.len()].copy_from_slice(name.as_bytes());
        nacp[slot * SLOT + 0x200..][..publisher.len()].copy_from_slice(publisher.as_bytes());
    }

    #[test]
    fn the_control_nca_gives_name_version_and_icon() {
        let nca = fixture::control(fixture::GAME, "Test Game", "1.0.0").build();
        let nca = Nca::open(Arc::new(nca), fixture::keys(), &TitleKeys::new()).unwrap();
        let control = read_control(&nca, &["German"]).unwrap();
        assert_eq!(control.name.as_deref(), Some("Test Game"));
        assert_eq!(control.publisher.as_deref(), Some("Publisher"));
        assert_eq!(control.version.as_deref(), Some("1.0.0"));
        assert_eq!(control.icon.as_deref(), Some(fixture::ICON));
    }

    #[test]
    fn the_preferred_language_goes_first() {
        let mut nacp = vec![0; 0x4000];
        put(&mut nacp, 0, "English", "Publisher");
        put(&mut nacp, 4, "Deutsch", "");
        let german = parse_nacp(&nacp, &["German"]);
        assert_eq!((german.name.as_deref(), german.publisher.as_deref()), (Some("Deutsch"), Some("Publisher")));
        assert_eq!(parse_nacp(&nacp, &["French"]).name.as_deref(), Some("English"));
    }

    #[test]
    fn compressed_titles_are_unpacked() {
        let mut titles = vec![0; 2 * TITLES_SIZE];
        put(&mut titles, 20, "Late language", "Someone");
        let packed = miniz_oxide::deflate::compress_to_vec(&titles, 6);
        let mut nacp = vec![0; 0x4000];
        nacp[..2].copy_from_slice(&(packed.len() as u16).to_le_bytes());
        nacp[2..2 + packed.len()].copy_from_slice(&packed);
        nacp[0x3215] = 1;
        assert_eq!(parse_nacp(&nacp, &[]).name.as_deref(), Some("Late language"));
        nacp[0x3215] = 2;
        assert_eq!(parse_nacp(&nacp, &[]), Control::default());
        nacp[0x3215] = 1;
        nacp[..TITLES_SIZE].fill(0xFF);
        assert_eq!(parse_nacp(&nacp, &[]), Control::default());
        assert_eq!(parse_nacp(&[1, 2, 3], &[]), Control::default());
    }

    #[test]
    fn only_real_text_is_shown_and_in_one_line() {
        assert_eq!(readable(b"Two\nlines\0rest").as_deref(), Some("Two lines"));
        for raw in [&b""[..], b"\0abc", b"  ", b"\xFF\xFE", b"a\x07b", "a\u{202E}b".as_bytes(), "\u{FFFD}".as_bytes()] {
            assert_eq!(readable(raw), None, "{raw:?}");
        }
    }
}
