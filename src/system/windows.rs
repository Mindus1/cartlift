use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows_sys::Win32::UI::Shell::{FOLDERID_Documents, SHGetKnownFolderPath};
use windows_sys::w;

/// `ERROR_DISK_FULL` and `ERROR_HANDLE_DISK_FULL`.
pub const DISK_FULL: &[i32] = &[112, 39];
/// `ERROR_SHARING_VIOLATION` and `ERROR_LOCK_VIOLATION`.
pub const IN_USE: &[i32] = &[32, 33];
pub const NOT_ENOUGH_MEMORY: i32 = 8;

/// Free bytes for the user on the disk of a folder that exists.
pub fn free_space(folder: &Path) -> Option<u64> {
    let wide: Vec<u16> = folder.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0;
    // SAFETY: the path ends in a zero, and the numbers that aren't wanted may be null.
    let done = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) };
    (done != 0).then_some(free)
}

/// Where Windows keeps documents, which the user may have moved.
pub fn results_folder() -> PathBuf {
    let mut raw = std::ptr::null_mut();
    // SAFETY: Windows gives a string that ends in a zero, or nothing. It has to be freed in both cases.
    let found = unsafe {
        let result = SHGetKnownFolderPath(&FOLDERID_Documents, 0, std::ptr::null_mut(), &mut raw);
        let length = if result == 0 { (0..).take_while(|i| *raw.add(*i) != 0).count() } else { 0 };
        let path = (length > 0).then(|| OsString::from_wide(std::slice::from_raw_parts(raw, length)));
        CoTaskMemFree(raw.cast());
        path
    };
    found.map(PathBuf::from).unwrap_or_else(|| std::env::home_dir().unwrap_or_default().join("Documents"))
}

pub fn settings_folder() -> PathBuf {
    std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default().join("Cartlift")
}

/// Where `prod.keys` usually is, the likeliest place first.
pub fn key_folders() -> Vec<PathBuf> {
    let beside_exe = std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.to_path_buf()));
    let in_profile = std::env::var_os("USERPROFILE").map(|home| Path::new(&home).join(".switch"));
    let in_app_data = std::env::var_os("APPDATA").map(|data| Path::new(&data).join("eden").join("keys"));
    [beside_exe, in_profile, in_app_data].into_iter().flatten().collect()
}

/// The language of Windows itself, not the one of its dates and numbers.
pub fn language() -> String {
    let mut names = [0u16; 512];
    let (mut count, mut length) = (0, names.len() as u32);
    // SAFETY: the buffer is as long as it says. Without success it stays zero.
    unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, names.as_mut_ptr(), &mut length) };
    let first = names.split(|unit| *unit == 0).next().unwrap_or_default();
    String::from_utf16_lossy(first)
}

/// "Text size" in the accessibility settings of Windows, from 1.0 to 2.25.
pub fn text_scale() -> f32 {
    let (mut percent, mut size) = (100u32, size_of::<u32>() as u32);
    // SAFETY: Windows writes one number, for which there is room.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Accessibility"),
            w!("TextScaleFactor"),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&raw mut percent).cast(),
            &raw mut size,
        )
    };
    if read == ERROR_SUCCESS { percent.clamp(100, 225) as f32 / 100. } else { 1. }
}
