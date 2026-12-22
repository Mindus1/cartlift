//! The dialogs of the system for files and folders. They run beside the window, which goes on working.

use gpui_kit::{App, AppContext as _, Context, Window};
use rfd::{AsyncFileDialog, FileHandle};
use std::path::{Path, PathBuf};

pub const PACKAGES: &[&str] = &["nsp", "nsz", "xci", "xcz"];
pub const ALL_FILES: &[&str] = &["nsp", "nsz", "xci", "xcz", "nup", "nx"];

pub enum Wanted<'a> {
    Files { filter: &'a str, endings: &'a [&'a str] },
    File { filter: &'a str, endings: &'a [&'a str] },
    Folders,
    Folder,
}

/// Asks the user and hands on what was chosen, if anything was.
pub fn pick<T: 'static>(
    wanted: Wanted,
    start_in: Option<&Path>,
    window: &mut Window,
    cx: &mut Context<T>,
    then: impl FnOnce(&mut T, Vec<PathBuf>, &mut Context<T>) + 'static,
) {
    let mut dialog = AsyncFileDialog::new().set_parent(window);
    if let Some(folder) = start_in {
        dialog = dialog.set_directory(folder);
    }
    let paths = |files: Vec<FileHandle>| files.iter().map(|file| file.path().to_path_buf()).collect::<Vec<_>>();
    let chosen: std::pin::Pin<Box<dyn Future<Output = Vec<PathBuf>> + Send>> = match wanted {
        Wanted::Files { filter, endings } => {
            let picked = dialog.add_filter(filter, &for_dialog(endings)).pick_files();
            Box::pin(async move { picked.await.map(paths).unwrap_or_default() })
        }
        Wanted::File { filter, endings } => {
            let picked = dialog.add_filter(filter, &for_dialog(endings)).pick_file();
            Box::pin(async move { picked.await.map(|file| paths(vec![file])).unwrap_or_default() })
        }
        Wanted::Folders => {
            let picked = dialog.pick_folders();
            Box::pin(async move { picked.await.map(paths).unwrap_or_default() })
        }
        Wanted::Folder => {
            let picked = dialog.pick_folder();
            Box::pin(async move { picked.await.map(|file| paths(vec![file])).unwrap_or_default() })
        }
    };
    cx.spawn(async move |this, cx| {
        let chosen = chosen.await;
        if !chosen.is_empty() {
            let _ = this.update(cx, |this, cx| then(this, chosen, cx));
        }
    })
    .detach();
}

/// The dialogs of Linux hide `GAME.NSP` when they are asked for `nsp`.
fn for_dialog(endings: &[&str]) -> Vec<String> {
    let capitals = endings.iter().map(|ending| ending.to_uppercase()).filter(|_| cfg!(target_os = "linux"));
    endings.iter().map(|ending| (*ending).to_owned()).chain(capitals).collect()
}

/// Asks the disk about free space without waiting for it.
pub fn free_space(folder: PathBuf, cx: &App) -> gpui_kit::Task<Option<u64>> {
    cx.background_spawn(async move { crate::engine::output::free_space(&folder) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endings_in_capitals_are_offered_where_the_dialog_tells_them_apart() {
        let expected: &[&str] = if cfg!(target_os = "linux") { &["nsp", "nx", "NSP", "NX"] } else { &["nsp", "nx"] };
        assert_eq!(for_dialog(&["nsp", "nx"]), expected);
    }
}
