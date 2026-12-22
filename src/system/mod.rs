//! What differs between Windows, Linux and macOS, and nothing else does.

#[cfg(windows)]
#[path = "windows.rs"]
mod here;
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod here;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod here;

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
}
