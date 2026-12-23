//! NX through nxformat, which runs in this process.

use super::error::{Error, Result};
use super::monitor::Monitor;
use crate::system::DISK_FULL;
use nxformat_packer::cli;
use nxformat_packer::{CancellationToken, IntegrityPolicy, WriterError, WriterErrorKind, WriterOptions, inspect_archive};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

/// Unpacks everything into a folder that doesn't exist yet.
pub fn unpack(archive: &Path, folder: &Path, monitor: &Monitor) -> Result<()> {
    command(&["extract", text(archive)?, text(folder)?, "--no-restore", "--frontend"], monitor)
}

/// Makes an NX out of a NUP. `target` must not exist yet.
pub fn pack(nup: &Path, target: &Path, for_switch_2: bool, monitor: &Monitor) -> Result<()> {
    let platform = if for_switch_2 { "switch2" } else { "switch1" };
    command(&["pack-nup", text(nup)?, text(target)?, "--platform", platform, "--no-trail", "--frontend"], monitor)
}

/// Reads everything again and compares it with the checksums inside.
pub fn verify(archive: &Path, monitor: &Monitor) -> Result<()> {
    let options = WriterOptions::default();
    let token = options.cancellation.clone();
    watched(monitor, &token, &AtomicU64::new(0), &AtomicU64::new(0), || {
        inspect_archive(archive, &options, IntegrityPolicy::Strict).map(drop).map_err(own_error)
    })
}

fn text(path: &Path) -> Result<&str> {
    path.to_str().ok_or(Error::Unsupported("path that isn't text".into()))
}

fn command(arguments: &[&str], monitor: &Monitor) -> Result<()> {
    let token = CancellationToken::default();
    let (total, done) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicU64::new(0)));
    let (total_in_sink, done_in_sink) = (total.clone(), done.clone());
    let sink = Arc::new(move |_: bool, line: &str| match line.split_once('\t') {
        // Each line is what comes on top of the lines before.
        Some(("@TOTAL", size)) => _ = total_in_sink.fetch_add(size.parse().unwrap_or(0), Ordering::Relaxed),
        Some(("@PROGRESS", size)) => done_in_sink.store(size.parse().unwrap_or(0), Ordering::Relaxed),
        _ => {}
    });
    let arguments = arguments.iter().map(|argument| argument.to_string()).collect();
    watched(monitor, &token, &total, &done, || {
        cli::run(arguments, Some(sink), Some(token.clone())).map_err(|error| match error.downcast::<WriterError>() {
            Ok(error) => own_error(*error),
            Err(error) => own_message(error.to_string()),
        })
    })
}

/// Runs `work` while another thread hands on progress and cancellation.
fn watched(
    monitor: &Monitor,
    token: &CancellationToken,
    total: &AtomicU64,
    done: &AtomicU64,
    work: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let is_finished = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let watcher = scope.spawn(|| {
            while !is_finished.load(Ordering::Acquire) {
                if monitor.is_cancelled() {
                    token.cancel();
                }
                let total = total.load(Ordering::Relaxed);
                if total > 0 {
                    monitor.grow_stage(total);
                    monitor.set_stage_done(done.load(Ordering::Relaxed));
                }
                std::thread::park_timeout(Duration::from_millis(100));
            }
        });
        // Also after a panic, or the watcher would never end.
        let _end = Finished { flag: &is_finished, watcher: watcher.thread() };
        let result = work();
        if result.is_err() { monitor.check().and(result) } else { result }
    })
}

struct Finished<'a> {
    flag: &'a AtomicBool,
    watcher: &'a std::thread::Thread,
}

impl Drop for Finished<'_> {
    fn drop(&mut self) {
        self.flag.store(true, Ordering::Release);
        self.watcher.unpark();
    }
}

fn own_error(error: WriterError) -> Error {
    match error.kind() {
        WriterErrorKind::Cancelled => Error::Cancelled,
        _ => own_message(error.message().to_owned()),
    }
}

/// Errors of the system only come as text, so their numbers have to be found in it.
fn own_message(message: String) -> Error {
    if DISK_FULL.iter().any(|number| message.contains(&format!("(os error {number})"))) {
        Error::DiskFull
    } else {
        Error::Nxformat(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    #[test]
    fn a_full_disk_is_recognized_in_the_text_of_nxformat() {
        let is_full = |number: i32| matches!(own_message(format!("write: x (os error {number})")), Error::DiskFull);
        assert_eq!([is_full(112), is_full(39)], [cfg!(windows); 2]);
        assert_eq!(is_full(28), cfg!(unix));
        assert!(!is_full(5) && !is_full(128) && !is_full(2));
    }

    #[test]
    fn a_panic_inside_does_not_hang() {
        let (monitor, none) = (Monitor::default(), AtomicU64::new(0));
        let work = || watched(&monitor, &CancellationToken::default(), &none, &none, || panic!("as a test"));
        assert!(catch_unwind(AssertUnwindSafe(work)).is_err());
    }
}
