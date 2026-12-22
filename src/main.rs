#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_os = "macos"))]
fn main() {
    cartlift::window::run();
}

/// The Mac app is made in `mac/` and only uses the library.
#[cfg(target_os = "macos")]
fn main() {}
