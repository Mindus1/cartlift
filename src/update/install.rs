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

/// The file that would be replaced. Nothing if there is none that is surely ours.
pub fn program() -> Option<PathBuf> {
    let running = std::env::current_exe().ok()?;
    let program = if cfg!(target_os = "linux") {
        let folder = |name| std::fs::canonicalize(std::env::var_os(name)?).ok();
        app_image(&running, &folder("APPDIR")?, folder("APPIMAGE")?)?
    } else {
        running
    };
    // Whoever starts the old version because the new one doesn't work still needs it.
    (program.file_name()? != OLD).then_some(program)
}

/// Programs that an AppImage starts inherit its variables, so they may be about another one.
fn app_image(running: &Path, unpacked: &Path, image: PathBuf) -> Option<PathBuf> {
    running.starts_with(unpacked).then_some(image)
}

/// Fetches a package, tries it out and puts it in the place of `program`. The old one stays if anything fails.
/// `progress` says whether to go on. After a no, `program` isn't touched any more.
pub fn install(source: &Source, package: &Package, program: &Path, progress: &(dyn Fn(f32) -> bool + Sync)) -> Result<(), Trouble> {
    // Whether that is allowed is known before anything is fetched.
    let folder = program.parent().and_then(|folder| TemporaryFolder::create(folder).ok()).ok_or(Trouble::NoAccess)?;
    let new = unpack(&source.fetch(package, folder.path(), progress)?, folder.path())?;
    try_out(&new, PATIENCE).map_err(|_| Trouble::DoesNotStart)?;
    // After a power cut it has to be there, because the old one is removed soon.
    std::fs::OpenOptions::new().write(true).open(&new)?.sync_all()?;
    if !progress(1.0) {
        return Err(Trouble::Cancelled);
    }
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
    // It can't open a path with letters that the old code page of Windows lacks, but it can work in such a folder.
    command
        .arg("-xf")
        .arg(package.file_name().unwrap_or_default())
        .current_dir(folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if !command.creation_flags(CREATE_NO_WINDOW).status()?.success() {
        return Err(Trouble::DoesNotStart);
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
    const ACCESS_DENIED: i32 = 5;
    const SHARING_VIOLATION: i32 = 32;
    let is_held = |error: &io::Error| cfg!(windows) && matches!(error.raw_os_error(), Some(ACCESS_DENIED | SHARING_VIOLATION));
    for _ in 0..15 {
        match std::fs::rename(from, to) {
            Err(error) if is_held(&error) => std::thread::sleep(Duration::from_millis(100)),
            other => return other,
        }
    }
    std::fs::rename(from, to)
}

/// `new` gets the name of `program`, whatever the user called it.
fn swap(new: &Path, program: &Path) -> io::Result<()> {
    let old = program.with_file_name(OLD);
    // With a second name for the old one, its first name is never without a program. Windows doesn't replace a
    // program that is running, so there and on disks without second names it takes two steps.
    if cfg!(unix) && replace_at_once(new, program, &old).is_ok() {
        return Ok(());
    }
    rename_patiently(program, &old)?;
    let result = rename_patiently(new, program);
    if result.is_err() {
        rename_patiently(&old, program)?;
    }
    result
}

fn replace_at_once(new: &Path, program: &Path, old: &Path) -> io::Result<()> {
    if !new.is_file() {
        return Err(io::ErrorKind::NotFound.into());
    }
    if old.is_file() {
        std::fs::remove_file(old)?;
    }
    std::fs::hard_link(program, old)?;
    if let Err(error) = std::fs::rename(new, program) {
        std::fs::remove_file(old)?;
        return Err(error);
    }
    // So that the new name survives a power cut, too. The swap itself has worked.
    if let Some(folder) = program.parent() {
        let _ = std::fs::File::open(folder).and_then(|folder| folder.sync_all());
    }
    Ok(())
}

/// Removes what the last update left. If that isn't possible, the next start tries again.
pub fn remove_old(program: &Path) {
    let old = program.with_file_name(OLD);
    if old != program && old.is_file() {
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
        let mut tar = Command::new(tar());
        let made = tar.args(["-a", "-cf", "../Cartlift-x.zip", "Cartlift-x"]).current_dir(folder.join("make")).status();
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

    fn installed(name: &str, works: bool, goes_on: fn(f32) -> bool) -> (Folder, PathBuf, Result<(), Trouble>) {
        let (folder, server) = (fixture::folder(name), Server::start());
        let (file, data) = package_file(&folder, works);
        let version = Version::parse("9.0.0").unwrap();
        let package = Package { version, name: file.clone(), size: data.len() as u64, sha256: Sha256::digest(&data).into() };
        server.put(&format!("/v9.0.0/{file}"), Answer::File(data));
        let program = folder.write("Cartlift mine", "old");
        let result = install(&Source::at(&server.address, [0; 32]), &package, &program, &goes_on);
        (folder, program, result)
    }

    #[test]
    fn a_package_becomes_the_program() {
        let (folder, program, result) = installed("install 日本語 Игры", true, |_| true);
        result.unwrap();
        assert_eq!(folder.names(), ["Cartlift mine", OLD]);
        assert_ne!(std::fs::read(&program).unwrap(), b"old");
        try_out(&program, PATIENCE).unwrap();
    }

    #[test]
    fn a_program_that_does_not_start_replaces_nothing() {
        let (folder, _, result) = installed("install-broken", false, |_| true);
        assert!(matches!(result, Err(Trouble::DoesNotStart)), "{result:?}");
        assert_eq!(folder.files(), [("Cartlift mine".into(), b"old".to_vec())]);
    }

    #[test]
    fn after_a_no_the_program_is_not_touched() {
        static ASKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        // The last question comes after the trial start, right before the swap.
        let until_the_swap = |part: f32| part < 1.0 || ASKED.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0;
        let (folder, _, result) = installed("install-cancelled", true, until_the_swap);
        assert!(matches!(result, Err(Trouble::Cancelled)), "{result:?}");
        assert_eq!(folder.files(), [("Cartlift mine".into(), b"old".to_vec())]);
    }

    #[test]
    fn the_way_back_does_not_remove_itself() {
        let folder = fixture::folder("way-back");
        let program = folder.write(OLD, "old");
        remove_old(&program);
        assert_eq!(folder.names(), [OLD]);
    }

    #[test]
    fn variables_of_another_app_image_are_not_ours() {
        let image = PathBuf::from("/home/me/Editor.AppImage");
        let of = |running: &str| app_image(Path::new(running), Path::new("/tmp/.mount_Editor"), image.clone());
        assert_eq!(of("/tmp/.mount_Editor/usr/bin/Cartlift"), Some(image.clone()));
        assert_eq!(of("/home/me/cartlift/target/release/Cartlift"), None);
        assert_eq!(of("/tmp/.mount_Editor2/Cartlift"), None);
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
        let result = install(&Source::at(&server.address, [0; 32]), &package, &folder.join("missing/Cartlift.exe"), &|_| true);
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
