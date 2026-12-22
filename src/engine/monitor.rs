//! What a running job tells about itself, and how it is stopped.

use super::error::{Error, Result};
use super::paths::display_name;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// What a job is doing right now.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Step {
    Reading(String),
    Unpacking(String),
    Extracting(String),
    Copying(String),
    Compressing(String),
    Packing(String),
    Verifying(String),
}

/// Something that went wrong with one part.
#[derive(Debug)]
pub struct Problem {
    /// The file it is about.
    pub file: String,
    /// One of the files that the user gave, if it is about a whole one.
    pub input: Option<PathBuf>,
    pub error: Error,
}

#[derive(Debug)]
pub enum Entry {
    Step(Step),
    Wrote(PathBuf),
    Problem(Problem),
}

/// A drive that is gone makes every one of 200,000 files fail. Nobody reads more than this.
const LONGEST_LOG: usize = 2000;
/// The rest of the log is for problems.
const MOST_STEPS: usize = LONGEST_LOG / 2;

#[derive(Default)]
pub struct Report {
    pub step: Option<Step>,
    pub log: Vec<Entry>,
    /// All of them, even those that the log has no room for.
    pub problems: usize,
    /// Files and folders that are there now because of the job.
    pub results: Vec<PathBuf>,
}

impl Report {
    fn note(&mut self, entry: Entry) {
        let limit = if matches!(entry, Entry::Problem(_)) { LONGEST_LOG } else { MOST_STEPS };
        if self.log.len() < limit {
            self.log.push(entry);
        }
    }

    pub fn first_problems(&self) -> impl Iterator<Item = &Problem> {
        self.log.iter().filter_map(|entry| match entry {
            Entry::Problem(problem) => Some(problem),
            _ => None,
        })
    }
}

/// Shared between the thread of the job and the window.
#[derive(Default)]
pub struct Monitor {
    cancelled: AtomicBool,
    has_left_files: AtomicBool,
    report: Mutex<Report>,
    /// Weights: of the whole job, of what is finished, of the stage that runs.
    whole: AtomicU64,
    finished: AtomicU64,
    stage: AtomicU64,
    /// Units inside the stage.
    stage_size: AtomicU64,
    stage_done: AtomicU64,
}

impl Monitor {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    pub fn check(&self) -> Result<()> {
        if self.is_cancelled() { Err(Error::Cancelled) } else { Ok(()) }
    }

    pub fn report(&self) -> MutexGuard<'_, Report> {
        self.report.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn step(&self, step: Step) {
        let mut report = self.report();
        report.note(Entry::Step(step.clone()));
        report.step = Some(step);
    }

    pub fn problem(&self, file: impl Into<String>, error: Error) {
        self.note_problem(Problem { file: file.into(), input: None, error });
    }

    fn note_problem(&self, problem: Problem) {
        let Problem { file, input, error } = problem;
        let mut report = self.report();
        // One missing key is in the way of the program and of the data. Once is enough.
        let is_repeated = matches!(report.log.last(), Some(Entry::Problem(last))
            if last.file == file && format!("{:?}", last.error) == format!("{error:?}"));
        if is_repeated {
            return;
        }
        report.problems += 1;
        report.note(Entry::Problem(Problem { file, input, error }));
    }

    pub fn wrote(&self, path: PathBuf) {
        let mut report = self.report();
        report.note(Entry::Wrote(path.clone()));
        report.results.push(path);
    }

    /// Notes a failed part and goes on, unless nothing after it can work either.
    pub fn attempt<T>(&self, file: &str, result: Result<T>) -> Result<Option<T>> {
        match result {
            Ok(value) => Ok(Some(value)),
            Err(error) if error.stops_the_job() => Err(error),
            Err(error) => {
                self.problem(file, error);
                Ok(None)
            }
        }
    }

    /// The same for a whole file that the user gave.
    pub fn attempt_input<T>(&self, input: &Path, result: Result<T>) -> Result<Option<T>> {
        match result {
            Err(error) if !error.stops_the_job() => {
                self.note_problem(Problem { file: display_name(input), input: Some(input.to_path_buf()), error });
                Ok(None)
            }
            other => other.map(Some),
        }
    }

    /// Notes that files are on the disk now, even if the job doesn't come to its end.
    pub fn left_files(&self) {
        self.has_left_files.store(true, Ordering::Relaxed);
    }

    pub fn has_left_files(&self) -> bool {
        self.has_left_files.load(Ordering::Relaxed)
    }

    /// How much work the whole job is, in any unit.
    pub fn plan(&self, whole: u64) {
        self.whole.store(whole, Ordering::Relaxed);
    }

    /// Begins a part of the plan. `size` is what `advance` counts up to.
    pub fn stage(&self, weight: u64, size: u64) -> Stage<'_> {
        self.stage_done.store(0, Ordering::Relaxed);
        self.stage_size.store(size.max(1), Ordering::Relaxed);
        self.stage.store(weight, Ordering::Relaxed);
        Stage { monitor: self, weight }
    }

    /// Counts work inside the stage and says if the job was cancelled.
    pub fn advance(&self, amount: u64) -> Result<()> {
        self.stage_done.fetch_add(amount, Ordering::Relaxed);
        self.check()
    }

    /// For work that has to be done once more.
    pub fn take_back(&self, amount: u64) {
        self.stage_done.fetch_sub(amount, Ordering::Relaxed);
    }

    pub fn set_stage_done(&self, done: u64) {
        self.stage_done.store(done, Ordering::Relaxed);
    }

    pub fn grow_stage(&self, size: u64) {
        self.stage_size.store(size.max(1), Ordering::Relaxed);
    }

    /// From 0 to 1, over the whole job.
    pub fn progress(&self) -> f32 {
        let load = |value: &AtomicU64| value.load(Ordering::Relaxed) as f64;
        let in_stage = (load(&self.stage_done) / load(&self.stage_size).max(1.0)).min(1.0);
        let done = load(&self.finished) + load(&self.stage) * in_stage;
        (done / load(&self.whole).max(1.0)).min(1.0) as f32
    }
}

/// Counts as finished when it is dropped, also after an error.
pub struct Stage<'a> {
    monitor: &'a Monitor,
    weight: u64,
}

impl Drop for Stage<'_> {
    fn drop(&mut self) {
        self.monitor.stage.store(0, Ordering::Relaxed);
        self.monitor.finished.fetch_add(self.weight, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_covers_the_whole_job() {
        let monitor = Monitor::default();
        assert_eq!(monitor.progress(), 0.0);
        monitor.plan(200);
        {
            let _stage = monitor.stage(100, 10);
            monitor.advance(5).unwrap();
            assert_eq!(monitor.progress(), 0.25);
            monitor.advance(50).unwrap();
            assert_eq!(monitor.progress(), 0.5);
        }
        let _stage = monitor.stage(100, 0);
        assert_eq!(monitor.progress(), 0.5);
    }

    #[test]
    fn a_failed_part_is_noted_and_a_full_disk_stops() {
        let monitor = Monitor::default();
        assert!(matches!(monitor.attempt("a", Err::<(), _>(Error::Unreadable)), Ok(None)));
        assert!(matches!(monitor.attempt("b", Err::<(), _>(Error::DiskFull)), Err(Error::DiskFull)));
        assert_eq!(monitor.report().problems, 1);
        monitor.cancel();
        assert!(matches!(monitor.advance(1), Err(Error::Cancelled)));
    }

    #[test]
    fn the_same_problem_is_told_once() {
        let monitor = Monitor::default();
        monitor.problem("a", Error::MissingKey("x".into()));
        monitor.problem("a", Error::MissingKey("x".into()));
        monitor.problem("a", Error::MissingKey("y".into()));
        monitor.problem("b", Error::MissingKey("y".into()));
        assert_eq!(monitor.report().problems, 3);
    }

    #[test]
    fn a_long_log_has_room_for_problems() {
        let monitor = Monitor::default();
        (0..LONGEST_LOG).for_each(|i| monitor.step(Step::Copying(i.to_string())));
        monitor.problem("late", Error::Unreadable);
        assert_eq!(monitor.report().first_problems().next().unwrap().file, "late");
    }

    #[test]
    fn the_log_stays_readable() {
        let monitor = Monitor::default();
        (0..LONGEST_LOG + 5).for_each(|i| monitor.problem(i.to_string(), Error::Unreadable));
        assert_eq!(monitor.report().problems, LONGEST_LOG + 5);
        assert_eq!(monitor.report().log.len(), LONGEST_LOG);
    }
}
