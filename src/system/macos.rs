use objc2_foundation::{NSArray, NSNumber, NSURL, NSURLVolumeAvailableCapacityForImportantUsageKey};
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
    // Drives that aren't Apple's say 0 to the first question, however empty they are.
    space_that_macos_can_make(folder).filter(|free| *free > 0).or_else(|| space_that_is_empty(folder))
}

/// With what macOS would throw away to make room.
fn space_that_macos_can_make(folder: &Path) -> Option<u64> {
    let url = NSURL::from_directory_path(folder)?;
    // SAFETY: the system defines this name.
    let key = unsafe { NSURLVolumeAvailableCapacityForImportantUsageKey };
    let values = url.resourceValuesForKeys_error(&NSArray::from_slice(&[key])).ok()?;
    let free = values.objectForKey(key)?.downcast::<NSNumber>().ok()?.longLongValue();
    u64::try_from(free).ok()
}

fn space_that_is_empty(folder: &Path) -> Option<u64> {
    let path = CString::new(folder.as_os_str().as_bytes()).ok()?;
    // SAFETY: the struct is only numbers and characters, and the path ends in a zero.
    unsafe {
        let mut disk: libc::statfs = std::mem::zeroed();
        (libc::statfs(path.as_ptr(), &mut disk) == 0).then(|| disk.f_bavail.saturating_mul(disk.f_bsize.into()))
    }
}

/// The documents are often in iCloud, where nobody wants tens of gigabytes of game data.
pub fn results_folder() -> PathBuf {
    home().join("Downloads")
}

pub fn settings_folder() -> PathBuf {
    home().join("Library/Application Support/Cartlift")
}

/// Where `prod.keys` usually is, the likeliest place first.
pub fn key_folders() -> Vec<PathBuf> {
    [".switch", "Library/Application Support/eden/keys", ".local/share/eden/keys"].map(|folder| home().join(folder)).into()
}

/// macOS chooses the language for each app, and only the app is told.
pub fn language() -> String {
    String::new()
}

fn home() -> PathBuf {
    std::env::home_dir().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs a drive that isn't Apple's, named by CARTLIFT_VOLUME"]
    fn space_is_known_on_foreign_drives() {
        let volume = std::env::var_os("CARTLIFT_VOLUME").expect("CARTLIFT_VOLUME names a drive");
        assert!(free_space(Path::new(&volume)).is_some_and(|free| free > 0));
    }
}
