//! `update.txt`: a signature in the first line, and in the rest what it signs.

use super::{Trouble, Version};
use crate::engine::keys::from_hex;
use crate::engine::paths::safe_path;
use aws_lc_rs::signature::{ED25519, UnparsedPublicKey};
use serde::Deserialize;
use std::collections::HashMap;

/// More would be nonsense, and nothing is kept that nobody asked for.
pub const LARGEST_LIST: u64 = 64 << 10;
const LARGEST_PACKAGE: u64 = 200 << 20;

/// What there is to download for a system.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Package {
    pub version: Version,
    pub name: String,
    pub size: u64,
    pub sha256: [u8; 32],
}

/// Fields that aren't here are ignored, so that later versions can add some.
#[derive(Deserialize)]
struct List {
    version: String,
    /// By system, like `windows-x64`.
    files: HashMap<String, serde_json::Value>,
}

#[derive(Deserialize)]
struct File {
    name: String,
    size: u64,
    sha256: String,
}

/// The newest package for `system`. Nothing if the list has none for it.
pub fn read(list: &[u8], key: &[u8; 32], system: &str) -> Result<Option<Package>, Trouble> {
    parse(signed_part(list, key).ok_or(Trouble::Untrusted)?, system)
}

fn signed_part<'a>(list: &'a [u8], key: &[u8; 32]) -> Option<&'a [u8]> {
    if list.len() as u64 > LARGEST_LIST {
        return None;
    }
    let end = list.iter().position(|byte| *byte == b'\n')?;
    let signature: [u8; 64] = from_hex(std::str::from_utf8(&list[..end]).ok()?)?;
    let signed = &list[end + 1..];
    UnparsedPublicKey::new(&ED25519, key).verify(signed, &signature).ok()?;
    Some(signed)
}

fn parse(json: &[u8], system: &str) -> Result<Option<Package>, Trouble> {
    let mut list: List = serde_json::from_slice(json).map_err(|_| Trouble::Untrusted)?;
    let version = Version::parse(&list.version).ok_or(Trouble::Untrusted)?;
    let Some(file) = list.files.remove(system) else { return Ok(None) };
    let file: File = serde_json::from_value(file).map_err(|_| Trouble::Untrusted)?;
    let is_file_name = safe_path(&file.name).is_some_and(|path| path.components().count() == 1);
    match from_hex(&file.sha256) {
        Some(sha256) if is_file_name && file.name.starts_with("Cartlift-") && (1..=LARGEST_PACKAGE).contains(&file.size) => {
            Ok(Some(Package { version, name: file.name, size: file.size, sha256 }))
        }
        _ => Err(Trouble::Untrusted),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Made with the commands of the release and a key that is gone.
    const SIGNED: &[u8] = include_bytes!("signed-for-tests.txt");
    const KEY: &str = "8ebbfcc524b03d0502783d795b24c85e339810f750b059127c7e3794d242d6ad";

    fn key() -> [u8; 32] {
        from_hex(KEY).unwrap()
    }

    #[test]
    fn a_signed_list_names_the_package() {
        let package = read(SIGNED, &key(), "windows-x64").unwrap().unwrap();
        assert_eq!((package.version.to_string().as_str(), package.name.as_str()), ("9.8.7", "Cartlift-v9.8.7-windows-x64.zip"));
        assert_eq!((package.size, package.sha256), (1234, [0xAA; 32]));
        assert_eq!(read(SIGNED, &key(), "linux-x64").unwrap().unwrap().sha256, [0xBB; 32]);
    }

    #[test]
    fn nothing_else_is_believed() {
        let untrusted = |list: &[u8]| matches!(read(list, &key(), "windows-x64"), Err(Trouble::Untrusted));
        let changed = |at: usize| {
            let mut list = SIGNED.to_vec();
            list[at] ^= 1;
            list
        };
        for at in [0, 127, 128, 129, SIGNED.len() - 1] {
            assert!(untrusted(&changed(at)), "{at}");
        }
        assert!(untrusted(b"") && untrusted(b"<!DOCTYPE html>\n<html>") && untrusted(&SIGNED[..200]));
        assert!(untrusted(&[SIGNED, &vec![b' '; LARGEST_LIST as usize]].concat()));
        assert!(matches!(read(SIGNED, &[7; 32], "windows-x64"), Err(Trouble::Untrusted)));
    }

    /// What the scripts of the release make has to be what is read here.
    #[test]
    #[ignore = "needs a list from .github/sign-updates.sh in CARTLIFT_UPDATE_LIST, and its key in CARTLIFT_UPDATE_KEY_FILE"]
    fn a_list_of_the_release_is_believed() {
        let file = |name| std::fs::read(std::env::var_os(name).unwrap()).unwrap();
        let key = from_hex(String::from_utf8(file("CARTLIFT_UPDATE_KEY_FILE")).unwrap().trim()).unwrap();
        let list = file("CARTLIFT_UPDATE_LIST");
        for system in ["windows-x64", "linux-x64"] {
            assert!(read(&list, &key, system).unwrap().is_some(), "{system}");
        }
    }

    #[test]
    fn a_system_that_is_not_listed_has_no_update() {
        assert!(matches!(read(SIGNED, &key(), "haiku-x64"), Ok(None)));
    }

    #[test]
    fn signed_nonsense_is_refused_and_what_is_new_is_ignored() {
        let with = |version: &str, name: &str, size: &str, sha256: &str| {
            let json = format!(
                r#"{{"version":"{version}","new":[1],"files":{{"future-x64":{{"what":"ever"}},"x":{{"name":"{name}","size":{size},"sha256":"{sha256}","more":1}}}}}}"#
            );
            parse(json.as_bytes(), "x")
        };
        let hash = "0a".repeat(32);
        assert!(matches!(with("1.2.3", "Cartlift-x.zip", "5", &hash), Ok(Some(_))));
        let wrong = [
            with("1.2", "Cartlift-x.zip", "5", &hash),
            with("1.2.3", "Other-x.zip", "5", &hash),
            with("1.2.3", "Cartlift-/x.zip", "5", &hash),
            with("1.2.3", r"Cartlift-\\x.zip", "5", &hash),
            with("1.2.3", "Cartlift-/../x.zip", "5", &hash),
            with("1.2.3", "Cartlift-x:y.zip", "5", &hash),
            with("1.2.3", "Cartlift-x.zip", "0", &hash),
            with("1.2.3", "Cartlift-x.zip", "-1", &hash),
            with("1.2.3", "Cartlift-x.zip", "209715201", &hash),
            with("1.2.3", "Cartlift-x.zip", "5", &hash[1..]),
            with("1.2.3", "Cartlift-x.zip", "5", &"zz".repeat(32)),
        ];
        for (number, result) in wrong.into_iter().enumerate() {
            assert!(matches!(result, Err(Trouble::Untrusted)), "{number}");
        }
    }
}
