#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_os = "macos"))]
fn main() {
    // An update asks this before it takes the place of the old version.
    if std::env::args().nth(1).is_some_and(|argument| argument == "--version") {
        println!("Cartlift {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    cartlift::window::run();
}

/// The Mac app is made in `mac/` and only uses the library.
#[cfg(target_os = "macos")]
fn main() {}
