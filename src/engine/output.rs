//! Files and folders that are only there when they are complete.

use super::error::{Error, Result};
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Tries names that only this program would use until `create` makes something new.
fn create_unique<T>(folder: &Path, create: impl Fn(&Path) -> std::io::Result<T>) -> std::io::Result<(PathBuf, T)> {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    loop {
        let number = COUNT.fetch_add(1, Ordering::Relaxed);
        let path = folder.join(format!("~cartlift-{:x}-{number:x}.tmp", std::process::id()));
        match create(&path) {
            Ok(created) => return Ok((path, created)),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
}

/// A file under a temporary name. It gets its real one with `finish` and is gone without it.
pub struct NewFile {
    file: Option<File>,
    temporary: PathBuf,
    target: PathBuf,
}

impl NewFile {
    /// The folder of `target` has to exist.
    pub fn create(target: &Path) -> Result<Self> {
        let folder = target.parent().ok_or(Error::Internal)?;
        let create = |path: &Path| OpenOptions::new().read(true).write(true).create_new(true).open(path);
        let (temporary, file) = create_unique(folder, create)?;
        Ok(Self { file: Some(file), temporary, target: target.to_path_buf() })
    }

    pub fn file(&mut self) -> &mut File {
        self.file.as_mut().expect("only `finish` takes it")
    }

    /// Takes the place of an older file of that name.
    pub fn finish(mut self) -> Result<()> {
        drop(self.file.take());
        fs::rename(&self.temporary, &self.target)?;
        self.temporary.clear();
        Ok(())
    }
}

impl Write for NewFile {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.file().write(bytes)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.file().flush()
    }
}

impl Seek for NewFile {
    fn seek(&mut self, position: SeekFrom) -> std::io::Result<u64> {
        self.file().seek(position)
    }
}

impl Drop for NewFile {
    fn drop(&mut self) {
        if !self.temporary.as_os_str().is_empty() {
            drop(self.file.take());
            let _ = fs::remove_file(&self.temporary);
        }
    }
}

/// A folder for work in progress, gone with everything in it when it is dropped.
pub struct TemporaryFolder(PathBuf);

impl TemporaryFolder {
    pub fn create(folder: &Path) -> Result<Self> {
        Ok(Self(create_unique(folder, |path| fs::create_dir(path))?.0))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TemporaryFolder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Makes the folder for results and tries whether it can be written to. An error names it.
pub fn create_folder(folder: &Path) -> Result<()> {
    // A folder that is there already may still be closed to us. macOS asks the user, who may have said no.
    let tried = fs::create_dir_all(folder).map_err(Error::from).and_then(|()| TemporaryFolder::create(folder).map(drop));
    tried.map_err(|error| match error {
        Error::DiskFull => Error::DiskFull,
        reason => Error::OutputFolder { path: folder.display().to_string(), reason: Box::new(reason) },
    })
}

/// Free bytes for the user on the disk of `path`, of which the end may not exist yet.
pub fn free_space(path: &Path) -> Option<u64> {
    crate::system::free_space(path.ancestors().find(|folder| folder.is_dir())?)
}

/// Fails if `needed` bytes certainly don't fit.
pub fn check_space(folder: &Path, needed: u64) -> Result<()> {
    match free_space(folder) {
        Some(free) if free < needed => Err(Error::NotEnoughSpace { needed, free }),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::fixture;

    #[test]
    fn a_result_replaces_the_old_one_only_when_it_is_complete() {
        let folder = fixture::folder("new-file");
        let target = folder.write("result", "old");
        let mut unfinished = NewFile::create(&target).unwrap();
        unfinished.write_all(b"half").unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"old");
        drop(unfinished);
        assert_eq!(folder.names(), ["result"]);
        let mut finished = NewFile::create(&target).unwrap();
        finished.write_all(b"new").unwrap();
        finished.finish().unwrap();
        assert_eq!(folder.files(), [("result".into(), b"new".to_vec())]);
    }

    #[test]
    fn existing_files_with_a_temporary_name_are_left_alone() {
        let folder = fixture::folder("foreign");
        let foreign = folder.write("foreign.tmp", "a download");
        let tries = AtomicU64::new(0);
        let create = |path: &Path| {
            let path = if tries.fetch_add(1, Ordering::Relaxed) == 0 { &foreign } else { path };
            OpenOptions::new().write(true).create_new(true).open(path)
        };
        let (path, _) = create_unique(&folder, create).unwrap();
        assert_ne!(path, foreign);
        assert_eq!(fs::read(&foreign).unwrap(), b"a download");
    }

    #[test]
    fn temporary_folders_take_their_content_along() {
        let folder = fixture::folder("temporary");
        let temporary = TemporaryFolder::create(&folder).unwrap();
        fs::write(temporary.path().join("file"), "x").unwrap();
        drop(temporary);
        assert!(folder.names().is_empty() && fs::read_dir(&*folder).unwrap().next().is_none());
    }

    #[test]
    fn a_folder_that_cannot_be_made_is_named() {
        let folder = fixture::folder("no-folder");
        let file = folder.write("file", "x");
        let Err(Error::OutputFolder { path, .. }) = create_folder(&file.join("below")) else { panic!("a file has no folders") };
        assert!(Path::new(&path).ends_with(Path::new("file").join("below")));
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_written_to_is_named_before_any_work() {
        use std::os::unix::fs::PermissionsExt;
        let folder = fixture::folder("closed");
        let closed = folder.join("closed");
        fs::create_dir(&closed).unwrap();
        fs::set_permissions(&closed, fs::Permissions::from_mode(0o555)).unwrap();
        // The administrator may write everywhere, and some tests run as one.
        if fs::write(closed.join("try"), "x").is_err() {
            assert!(matches!(create_folder(&closed), Err(Error::OutputFolder { .. })));
        }
        create_folder(&folder.join("open")).unwrap();
        assert!(folder.names().iter().all(|name| !name.contains("~cartlift")));
    }

    #[test]
    fn space_is_known_for_folders_that_do_not_exist_yet() {
        let folder = fixture::folder("space");
        assert!(free_space(&folder.join("a/b/c")).unwrap() > 0);
        assert!(check_space(&folder, 1).is_ok());
        assert!(matches!(check_space(&folder, u64::MAX), Err(Error::NotEnoughSpace { .. })));
    }
}
