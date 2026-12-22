//! Names from packages become paths here and nowhere else, and results find a name of their own.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// A relative path from a name inside a package, with `/` between folders. Nothing if Windows can't
/// have it or if it would lead out of the folder. The rules are the same on every system, so that
/// results can be copied from one to another.
pub fn safe_path(name: &str) -> Option<PathBuf> {
    name.split('/').map(|part| is_safe_part(part).then_some(part)).collect()
}

fn is_safe_part(part: &str) -> bool {
    const FORBIDDEN: &[char] = &['<', '>', ':', '"', '\\', '|', '?', '*', '/'];
    !part.is_empty()
        && part.encode_utf16().count() <= 255
        && !part.ends_with(['.', ' '])
        && !part.contains(|c: char| c.is_control() || FORBIDDEN.contains(&c))
        && !is_device(part)
}

/// Windows opens a device instead of a file for these, whatever ending follows.
fn is_device(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or_default().trim_end_matches(' ').to_uppercase();
    let numbered = |prefix: &str| {
        let number = stem.strip_prefix(prefix).map(|rest| rest.chars().collect::<Vec<_>>());
        matches!(number.as_deref(), Some(['0'..='9' | '¹' | '²' | '³']))
    };
    ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$", "CLOCK$"].contains(&stem.as_str()) || numbered("COM") || numbered("LPT")
}

/// Two names with the same result are the same file on Windows.
pub fn folded(name: &str) -> String {
    let upper = |c: char| {
        let mut upper = c.to_uppercase();
        // Windows only knows letters that stay one letter.
        if upper.len() == 1 { upper.next().unwrap_or(c) } else { c }
    };
    name.chars().map(upper).collect()
}

fn folded_path(path: &Path) -> String {
    folded(&path.to_string_lossy())
}

/// The real place of a file that exists, or of one that will be in a folder that exists.
pub fn resolved(path: &Path) -> PathBuf {
    if let Ok(real) = path.canonicalize() {
        return real;
    }
    match (path.parent(), path.file_name()) {
        (Some(folder), Some(name)) if !folder.as_os_str().is_empty() => resolved(folder).join(name),
        _ => path.to_path_buf(),
    }
}

/// Whether `inner` is `outer` or below it.
pub fn is_inside(inner: &Path, outer: &Path) -> bool {
    let fold = |path: &Path| PathBuf::from(folded_path(&resolved(path)));
    fold(inner).starts_with(fold(outer))
}

/// The same files without repetition, in their order.
pub fn without_repetition(files: &[PathBuf]) -> Vec<PathBuf> {
    let mut seen = HashSet::new();
    // On Linux `a` and `A` are two files, and neither may vanish without a word.
    let same = |path: PathBuf| if cfg!(target_os = "linux") { path.into_os_string() } else { folded_path(&path).into() };
    files.iter().filter(|file| seen.insert(same(resolved(file)))).cloned().collect()
}

/// A result for each input: its name with a new ending, in `folder`. None is an input itself and no two
/// are the same.
pub fn result_paths(inputs: &[PathBuf], folder: &Path, ending: &str) -> Vec<PathBuf> {
    let mut taken: HashSet<String> = inputs.iter().map(|input| folded_path(&resolved(input))).collect();
    inputs
        .iter()
        .map(|input| free_name(&stem(input), ending, |name| taken.insert(folded_path(&resolved(&folder.join(name))))))
        .map(|name| folder.join(name))
        .collect()
}

/// `name.ending`, or `name (2).ending` and so on until `is_free` agrees.
pub fn free_name(stem: &str, ending: &str, mut is_free: impl FnMut(&str) -> bool) -> String {
    (1u32..)
        .map(|number| if number == 1 { format!("{stem}{ending}") } else { format!("{stem} ({number}){ending}") })
        .find(|name| is_free(name))
        .expect("there are more numbers than files")
}

/// The name without the ending of a package. A folder keeps its whole name, dots included.
pub fn stem(path: &Path) -> String {
    let is_package = ["nsp", "nsz", "xci", "xcz", "nup", "nx"].iter().any(|ending| has_ending(path, ending));
    let name = if is_package { path.file_stem() } else { path.file_name() };
    let name = name.unwrap_or(OsStr::new("")).to_string_lossy();
    let name = name.trim_end_matches(['.', ' ']);
    if name.is_empty() { "Cartlift".into() } else { name.into() }
}

pub fn has_ending(path: &Path, ending: &str) -> bool {
    path.extension().is_some_and(|found| found.eq_ignore_ascii_case(ending))
}

/// The last part of a path, for texts.
pub fn display_name(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fixture;

    #[test]
    fn usual_names_become_paths() {
        assert_eq!(safe_path("data/a.bin").unwrap(), Path::new("data").join("a.bin"));
        for name in ["a", ".hidden", "Pokémon/日本語.txt", "console.txt", "com10", "auxiliary/nul_"] {
            assert!(safe_path(name).is_some(), "{name}");
        }
    }

    #[test]
    fn names_that_lead_elsewhere_or_cannot_be_are_refused() {
        for name in [
            "",
            "/a",
            "/",
            "//a",
            "a//b",
            "a/",
            "..",
            "../a",
            "a/../../b",
            ".",
            "a/./b",
            "C:/a",
            "a:b",
            "a\\b",
            "..\\a",
            "\\\\server\\x",
            "a.",
            "a ",
            "a./b",
            "con",
            "CON.txt",
            "x/nul.tar.gz",
            "Aux .txt",
            "com1",
            "LPT9.x",
            "com¹",
            "CONIN$",
            "a\0b",
            "a\nb",
            "a?",
            "a*",
            "<a",
            "a|b",
            "\"a",
        ] {
            assert_eq!(safe_path(name), None, "{name:?}");
        }
        assert!(safe_path(&"x".repeat(255)).is_some());
        assert!(safe_path(&"x".repeat(256)).is_none());
    }

    #[test]
    fn names_are_compared_as_windows_does() {
        assert_eq!(folded("Straße/É.TXT"), folded("STRAße/é.txt"));
        assert_ne!(folded("Straße"), folded("Strasse"));
    }

    #[test]
    fn results_replace_no_input_and_not_each_other() {
        let folder = fixture::folder("results");
        let other = fixture::folder("results-2");
        let first = folder.write("Game.nsp", "");
        let second = other.write("game.NSZ", "");
        let names = |ending| {
            let paths = result_paths(&[first.clone(), second.clone()], &folder, ending);
            paths.iter().map(|path| display_name(path)).collect::<Vec<_>>()
        };
        assert_eq!(names(".nsz"), ["Game.nsz", "game (2).nsz"]);
        assert_eq!(names(".nsp"), ["Game (2).nsp", "game (3).nsp"]);
    }

    #[test]
    fn stems_of_files_and_folders() {
        assert_eq!(stem(Path::new("x/Game v1.0.nsp")), "Game v1.0");
        assert_eq!(stem(Path::new("x/Game v1.0")), "Game v1.0");
        assert_eq!(stem(Path::new("x/ .nx")), "Cartlift");
        assert_eq!(stem(Path::new("x/Dots...nx")), "Dots");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn names_in_another_case_are_other_files_on_linux() {
        let folder = fixture::folder("case");
        let files = [folder.write("Game.nsp", "a"), folder.write("game.nsp", "b")];
        assert_eq!(without_repetition(&files), files);
        assert_eq!(without_repetition(&[files[0].clone(), folder.join("./Game.nsp")]), files[..1]);
    }

    #[test]
    fn repetition_and_nesting_are_seen_in_spite_of_case() {
        let folder = fixture::folder("nesting");
        let file = folder.write("Sub/File.nsp", "");
        let same = folder.join("sub").join("FILE.NSP");
        if !cfg!(target_os = "linux") {
            assert_eq!(without_repetition(&[file.clone(), same]), [file]);
        }
        assert!(is_inside(&folder.join("SUB/not/there/yet"), &folder.join("sub")));
        assert!(!is_inside(&folder.join("subway"), &folder.join("sub")));
    }
}
