//! What differs between Windows, Linux and macOS.

#[cfg(windows)]
#[path = "windows.rs"]
mod here;
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod here;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod here;

/// The Mac app has a window of its own, whose text macOS scales itself.
#[cfg(not(target_os = "macos"))]
pub use here::text_scale;
/// The numbers that this system gives its errors. The same number means something else on another one.
pub use here::{DISK_FULL, IN_USE, NOT_ENOUGH_MEMORY};
pub use here::{free_space, key_folders, language, results_folder, settings_folder};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_folder_is_a_whole_path() {
        let folders = [vec![results_folder(), settings_folder()], key_folders()].concat();
        assert!(folders.iter().all(|folder| folder.is_absolute()), "{folders:?}");
        assert!(folders.len() > 3);
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn text_is_never_smaller_than_usual() {
        assert!((1. ..=2.25).contains(&text_scale()));
    }
}
