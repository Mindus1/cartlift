use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// No space, or none left for this user.
pub const DISK_FULL: &[i32] = &[libc::ENOSPC, libc::EDQUOT];
/// An open file is in nobody's way here.
pub const IN_USE: &[i32] = &[];
pub const NOT_ENOUGH_MEMORY: i32 = libc::ENOMEM;

/// Free bytes for the user on the disk of a folder that exists.
pub fn free_space(folder: &Path) -> Option<u64> {
    let path = CString::new(folder.as_os_str().as_bytes()).ok()?;
    // SAFETY: the struct is only numbers, and the path ends in a zero.
    unsafe {
        let mut disk: libc::statvfs = std::mem::zeroed();
        (libc::statvfs(path.as_ptr(), &mut disk) == 0).then(|| disk.f_bavail.saturating_mul(disk.f_frsize))
    }
}

/// Where the desktop keeps documents.
pub fn results_folder() -> PathBuf {
    let user_dirs = std::fs::read_to_string(base_folder("XDG_CONFIG_HOME", ".config").join("user-dirs.dirs"));
    documents_from(&user_dirs.unwrap_or_default(), &home())
}

pub fn settings_folder() -> PathBuf {
    base_folder("XDG_CONFIG_HOME", ".config").join("cartlift")
}

/// Where `prod.keys` usually is, the likeliest place first.
pub fn key_folders() -> Vec<PathBuf> {
    // The program itself is somewhere else while an AppImage runs.
    let program = std::env::var_os("APPIMAGE").map(PathBuf::from).or_else(|| std::env::current_exe().ok());
    let beside_program = program.and_then(|program| Some(program.parent()?.to_path_buf()));
    let others = [home().join(".switch"), base_folder("XDG_DATA_HOME", ".local/share").join("eden/keys")];
    beside_program.into_iter().chain(others).collect()
}

pub fn language() -> String {
    language_from(|name| std::env::var(name).ok())
}

/// ponytail: desktops on Linux keep this in different places. Ask the settings portal once somebody needs it.
pub fn text_scale() -> f32 {
    1.
}

fn home() -> PathBuf {
    std::env::home_dir().unwrap_or_default()
}

/// A path that isn't whole has to be ignored, says the specification.
fn base_folder(variable: &str, usual: &str) -> PathBuf {
    let set = std::env::var_os(variable).map(PathBuf::from).filter(|path| path.is_absolute());
    set.unwrap_or_else(|| home().join(usual))
}

/// Reads `user-dirs.dirs`, in which each path is below `$HOME` or whole.
fn documents_from(user_dirs: &str, home: &Path) -> PathBuf {
    let value = user_dirs.lines().find_map(|line| line.trim().strip_prefix("XDG_DOCUMENTS_DIR="));
    let value = value.map_or("", |value| value.trim_matches('"'));
    let folder = match value.strip_prefix("$HOME/") {
        // The desktop says so if there is no folder for documents.
        Some("") => None,
        Some(below) => Some(home.join(below)),
        None => Some(PathBuf::from(value)).filter(|path| path.is_absolute()),
    };
    folder.unwrap_or_else(|| home.join("Documents"))
}

/// The first one that is set counts. `LANGUAGE` is a list, best first.
fn language_from(get: impl Fn(&str) -> Option<String>) -> String {
    let set = ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"].into_iter().find_map(|name| get(name).filter(|value| !value.is_empty()));
    set.unwrap_or_default().split(':').next().unwrap_or_default().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_documents_folder_comes_from_the_desktop() {
        let home = Path::new("/home/me");
        let of = |text| documents_from(text, home);
        assert_eq!(of("# comment\nXDG_DOCUMENTS_DIR=\"$HOME/Dokumente\"\n"), home.join("Dokumente"));
        assert_eq!(of("XDG_DOCUMENTS_DIR=\"/data/docs\""), Path::new("/data/docs"));
        let useless =
            ["", "#XDG_DOCUMENTS_DIR=\"$HOME/x\"", "XDG_DOCUMENTS_DIR=", "XDG_DOCUMENTS_DIR=\"docs\"", "XDG_DOCUMENTS_DIR=\"$HOME/\""];
        for text in useless {
            assert_eq!(of(text), home.join("Documents"), "{text}");
        }
    }

    #[test]
    fn the_first_language_that_is_set_counts() {
        let of =
            |set: &[(&str, &str)]| language_from(|name| set.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).to_owned()));
        assert_eq!(of(&[("LANG", "ja_JP.UTF-8"), ("LANGUAGE", "fr:en")]), "fr");
        assert_eq!(of(&[("LANG", "en_US.UTF-8"), ("LC_ALL", "de_AT.UTF-8")]), "de_AT.UTF-8");
        assert_eq!(of(&[("LANG", "es_ES"), ("LANGUAGE", ""), ("LC_ALL", "")]), "es_ES");
        assert_eq!(of(&[]), "");
    }
}
