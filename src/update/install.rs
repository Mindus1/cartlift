//! Putting a new version in the place of the running one.

use super::{Package, Source, Trouble};
use crate::engine::output::TemporaryFolder;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Beside the program, until the new one has shown its window.
const OLD: &str = "~cartlift-old.tmp";

const PATIENCE: Duration = Duration::from_secs(30);

/// The file that would be replaced. Nothing if there is none, like for an AppImage that was unpacked.
pub fn program() -> Option<PathBuf> {
    if cfg!(target_os = "linux") {
        // A link to it stays a link.
        std::env::var_os("APPIMAGE").and_then(|file| std::fs::canonicalize(file).ok())
    } else {
        std::env::current_exe().ok()
    }
}

/// Fetches a package, tries it out and puts it in the place of `program`. The old one stays if anything fails.
pub fn install(source: &Source, package: &Package, program: &Path, progress: &(dyn Fn(f32) + Sync)) -> Result<(), Trouble> {
    // Whether that is allowed is known before anything is fetched.
    let folder = program.parent().and_then(|folder| TemporaryFolder::create(folder).ok()).ok_or(Trouble::NoAccess)?;
    let new = unpack(&source.fetch(package, folder.path(), progress)?, folder.path())?;
    try_out(&new, PATIENCE).map_err(|_| Trouble::DoesNotStart)?;
    swap(&new, program).map_err(|error| if error.kind() == io::ErrorKind::PermissionDenied { Trouble::NoAccess } else { error.into() })
}

/// The one of Windows, whatever else is called like that.
#[cfg(windows)]
fn tar() -> PathBuf {
    PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into())).join(r"System32\tar.exe")
}

/// The program inside of a package.
#[cfg(windows)]
fn unpack(package: &Path, folder: &Path) -> Result<PathBuf, Trouble> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut command = Command::new(tar());
    command.arg("-xf").arg(package).arg("-C").arg(folder).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    if !command.creation_flags(CREATE_NO_WINDOW).status()?.success() {
        return Err(Trouble::Untrusted);
    }
    Ok(package.with_extension("").join("Cartlift.exe"))
}

/// An AppImage is the program itself.
#[cfg(target_os = "linux")]
fn unpack(package: &Path, _: &Path) -> Result<PathBuf, Trouble> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(package, std::fs::Permissions::from_mode(0o755))?;
    Ok(package.to_path_buf())
}

/// Starts the new program once, so that one that this system can't run doesn't replace one that works.
fn try_out(program: &Path, patience: Duration) -> io::Result<()> {
    let mut command = Command::new(program);
    command.arg("--version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    // They are about the AppImage that is running now.
    ["APPIMAGE", "APPDIR", "ARGV0", "OWD"].iter().for_each(|name| _ = command.env_remove(name));
    let mut running = command.spawn()?;
    let end = Instant::now() + patience;
    loop {
        match running.try_wait()? {
            Some(status) if status.success() => return Ok(()),
            Some(status) => return Err(io::Error::other(format!("the new version ends with {status}"))),
            None if Instant::now() < end => std::thread::sleep(Duration::from_millis(50)),
            None => {
                running.kill()?;
                running.wait()?;
                return Err(io::Error::new(io::ErrorKind::TimedOut, "the new version doesn't end"));
            }
        }
    }
}

/// Virus scanners like to hold a program that was just started for the first time.
fn rename_patiently(from: &Path, to: &Path) -> io::Result<()> {
    for _ in 0..20 {
        match std::fs::rename(from, to) {
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => std::thread::sleep(Duration::from_millis(100)),
            other => return other,
        }
    }
    std::fs::rename(from, to)
}

/// `new` gets the name of `program`, whatever the user called it.
fn swap(new: &Path, program: &Path) -> io::Result<()> {
    let old = program.with_file_name(OLD);
    // A running program can't be overwritten on Windows, but it can get another name.
    std::fs::rename(program, &old)?;
    let result = rename_patiently(new, program);
    if result.is_err() {
        std::fs::rename(&old, program)?;
    }
    result
}

/// Removes what the last update left. If that isn't possible, the next start tries again.
pub fn remove_old(program: &Path) {
    let old = program.with_file_name(OLD);
    if old.is_file() {
        let _ = std::fs::remove_file(old);
    }
}

#[cfg(test)]
mod tests {
    use super::super::Version;
    use super::super::server::{Answer, Server};
    use super::*;
    use crate::engine::fixture::{self, Folder};
    use sha2::{Digest, Sha256};

    #[test]
    fn the_new_program_takes_the_name_of_the_old_one() {
        let folder = fixture::folder("swap");
        let program = folder.write("Mein Cärtlift (1).exe", "old");
        swap(&folder.write("new/Cartlift.exe", "new"), &program).unwrap();
        assert_eq!(std::fs::read(&program).unwrap(), b"new");
        assert_eq!(std::fs::read(folder.join(OLD)).unwrap(), b"old");
        remove_old(&program);
        assert_eq!(folder.names(), ["Mein Cärtlift (1).exe"]);
        remove_old(&program);
    }

    #[test]
    fn a_swap_that_fails_leaves_the_old_program() {
        let folder = fixture::folder("swap-fails");
        let program = folder.write("Cartlift.exe", "old");
        assert!(swap(&folder.join("missing"), &program).is_err());
        assert_eq!(folder.files(), [("Cartlift.exe".into(), b"old".to_vec())]);
    }

    /// A package in which the program is a system tool that knows `--version`, or one that doesn't.
    #[cfg(windows)]
    fn package_file(folder: &Folder, works: bool) -> (String, Vec<u8>) {
        let tool =
            PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32").join(if works { "tar.exe" } else { "whoami.exe" });
        folder.write("make/Cartlift-x/LICENSE", "x");
        folder.write("make/Cartlift-x/Cartlift.exe", std::fs::read(tool).unwrap());
        let zip = folder.join("Cartlift-x.zip");
        let made = Command::new(tar()).args(["-a", "-cf"]).arg(&zip).arg("-C").arg(folder.join("make")).arg("Cartlift-x").status();
        assert!(made.unwrap().success());
        let data = std::fs::read(&zip).unwrap();
        std::fs::remove_dir_all(folder.join("make")).unwrap();
        std::fs::remove_file(zip).unwrap();
        ("Cartlift-x.zip".into(), data)
    }

    #[cfg(unix)]
    fn package_file(_: &Folder, works: bool) -> (String, Vec<u8>) {
        ("Cartlift-x.AppImage".into(), format!("#!/bin/sh\n[ \"$1\" = --version ] || exit 7\nexit {}\n", u8::from(!works)).into())
    }

    fn installed(name: &str, works: bool) -> (Folder, PathBuf, Result<(), Trouble>) {
        let (folder, server) = (fixture::folder(name), Server::start());
        let (file, data) = package_file(&folder, works);
        let version = Version::parse("9.0.0").unwrap();
        let package = Package { version, name: file.clone(), size: data.len() as u64, sha256: Sha256::digest(&data).into() };
        server.put(&format!("/v9.0.0/{file}"), Answer::File(data));
        let program = folder.write("Cartlift mine", "old");
        let result = install(&Source::at(&server.address, [0; 32]), &package, &program, &|_| {});
        (folder, program, result)
    }

    #[test]
    fn a_package_becomes_the_program() {
        let (folder, program, result) = installed("install", true);
        result.unwrap();
        assert_eq!(folder.names(), ["Cartlift mine", OLD]);
        assert_ne!(std::fs::read(&program).unwrap(), b"old");
        try_out(&program, PATIENCE).unwrap();
    }

    #[test]
    fn a_program_that_does_not_start_replaces_nothing() {
        let (folder, _, result) = installed("install-broken", false);
        assert!(matches!(result, Err(Trouble::DoesNotStart)), "{result:?}");
        assert_eq!(folder.files(), [("Cartlift mine".into(), b"old".to_vec())]);
    }

    #[cfg(unix)]
    #[test]
    fn a_program_that_does_not_end_is_stopped() {
        use std::os::unix::fs::PermissionsExt;
        let folder = fixture::folder("endless-program");
        let program = folder.write("program", "#!/bin/sh\nexec sleep 60\n");
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let start = Instant::now();
        assert!(try_out(&program, Duration::from_millis(300)).is_err());
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn without_the_right_to_write_nothing_is_fetched() {
        let (folder, server) = (fixture::folder("no-access"), Server::start());
        let package = Package { version: Version::own(), name: "Cartlift-x".into(), size: 1, sha256: [0; 32] };
        let result = install(&Source::at(&server.address, [0; 32]), &package, &folder.join("missing/Cartlift.exe"), &|_| {});
        assert!(matches!(result, Err(Trouble::NoAccess)));
        assert_eq!(server.asked(), 0);
    }

    #[cfg(windows)]
    #[test]
    fn a_running_program_can_be_replaced() {
        let folder = fixture::folder("swap-running");
        let ping = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join(r"System32\PING.EXE");
        let program = folder.write("Cartlift.exe", std::fs::read(ping).unwrap());
        let mut running = Command::new(&program).args(["-n", "30", "127.0.0.1"]).stdout(Stdio::null()).spawn().unwrap();
        let swapped = swap(&folder.write("new.exe", "new"), &program);
        let is_running = running.try_wait().unwrap().is_none();
        remove_old(&program);
        let old_is_there = folder.join(OLD).exists();
        running.kill().unwrap();
        running.wait().unwrap();
        swapped.unwrap();
        assert!(is_running && old_is_there);
        assert_eq!(std::fs::read(&program).unwrap(), b"new");
    }
}
