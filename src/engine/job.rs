//! Running one job from its beginning to its end, whatever happens in between.

use super::convert::Convert;
use super::error::{Error, Result};
use super::extract::Extract;
use super::keys::KeySet;
use super::lower::Lower;
use super::monitor::Monitor;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyFiles {
    pub prod: PathBuf,
    pub title: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub enum Work {
    Extract(Extract),
    Convert(Convert),
    Lower(Lower),
}

#[derive(Clone, Debug)]
pub struct Job {
    pub keys: Option<KeyFiles>,
    pub work: Work,
}

#[derive(Debug)]
pub enum Outcome {
    Done,
    DoneWithProblems,
    Failed(Error),
    Cancelled,
}

impl Job {
    /// Works until the end. Meant for a thread of its own.
    pub fn run(&self, monitor: &Monitor) -> Outcome {
        // Files in progress are removed while a panic unwinds, so a bug costs no more than this job.
        let result = catch_unwind(AssertUnwindSafe(|| self.work(monitor))).unwrap_or(Err(Error::Internal));
        let (results, problems) = {
            let report = monitor.report();
            (report.results.len(), report.problems)
        };
        match result {
            Err(Error::Cancelled) => Outcome::Cancelled,
            Err(error) => Outcome::Failed(error),
            Ok(()) if results == 0 => Outcome::Failed(Error::NothingWritten),
            Ok(()) if problems > 0 => Outcome::DoneWithProblems,
            Ok(()) => Outcome::Done,
        }
    }

    fn work(&self, monitor: &Monitor) -> Result<()> {
        // Some work needs no keys. What does will say that there are none.
        let keys = self.keys.as_ref().and_then(|files| KeySet::load(&files.prod, files.title.as_deref()).ok());
        match &self.work {
            Work::Extract(extract) => extract.run(keys.as_ref(), monitor),
            Work::Convert(convert) => convert.run(keys.as_ref(), monitor),
            Work::Lower(lower) => lower.run(keys.as_ref(), monitor),
        }
    }
}
