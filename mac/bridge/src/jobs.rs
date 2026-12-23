//! A job that runs, and what became of it.

use crate::{Note, Tone, lock};
use cartlift::engine::error::Error;
use cartlift::engine::job::{Job, Outcome};
use cartlift::engine::monitor::{Entry, Monitor, Problem};
use cartlift::texts::Texts;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// More would push the page away. The log has them all.
const SHOWN_PROBLEMS: usize = 3;

#[derive(uniffi::Record, Clone, Debug)]
pub struct JobProgress {
    pub step: String,
    /// From 0 to 1.
    pub fraction: f64,
    pub is_cancelling: bool,
    /// How long the log is.
    pub log_length: u32,
    /// Nothing while it runs.
    pub end: Option<JobEnd>,
}

/// How it ended for one of the files.
#[derive(uniffi::Record, Clone, Debug)]
pub struct FileEnd {
    pub path: String,
    pub note: Note,
}

#[derive(uniffi::Record, Clone, Debug)]
pub struct JobEnd {
    pub note: Note,
    /// The first ones.
    pub problems: Vec<String>,
    /// How many more there are.
    pub hidden_problems: Option<String>,
    /// The file or folder to show in the Finder, if there is one.
    pub show: Option<String>,
    pub files: Vec<FileEnd>,
}

#[derive(uniffi::Object)]
pub struct RunningJob {
    monitor: Arc<Monitor>,
    thread: Mutex<Option<JoinHandle<Outcome>>>,
    end: Mutex<Option<JobEnd>>,
    folder: PathBuf,
    /// Each file with its result, for jobs that make one of each.
    results: Vec<(PathBuf, PathBuf)>,
    is_extracting: bool,
    texts: &'static Texts,
}

#[uniffi::export]
impl RunningJob {
    pub fn progress(&self) -> JobProgress {
        let end = self.end();
        let report = self.monitor.report();
        let is_cancelling = self.monitor.is_cancelled();
        JobProgress {
            step: match &report.step {
                _ if is_cancelling => self.texts.cancelling.into(),
                Some(step) => self.texts.step(step),
                None => self.texts.starting.into(),
            },
            // Not finished before it is finished.
            fraction: f64::from(self.monitor.progress()).min(if end.is_some() { 1.0 } else { 0.99 }),
            is_cancelling,
            log_length: report.log.len() as u32,
            end,
        }
    }

    /// The lines of the log from a position on.
    pub fn log(&self, from: u32) -> Vec<Note> {
        let report = self.monitor.report();
        let lines = report.log.get(from as usize..).unwrap_or_default().iter();
        let line = |entry: &Entry| match entry {
            Entry::Step(step) => Note::new(Tone::Neutral, self.texts.step(step)),
            Entry::Wrote(path) => Note::new(Tone::Good, (self.texts.wrote)(&path.display().to_string())),
            Entry::Problem(problem) => Note::new(Tone::Warning, self.problem(problem)),
        };
        lines.map(line).collect()
    }

    pub fn cancel(&self) {
        self.monitor.cancel();
    }
}

impl RunningJob {
    pub(crate) fn start(
        job: Job,
        folder: PathBuf,
        results: Vec<(PathBuf, PathBuf)>,
        is_extracting: bool,
        texts: &'static Texts,
    ) -> Arc<Self> {
        let monitor = Arc::new(Monitor::default());
        let thread = std::thread::spawn({
            let monitor = monitor.clone();
            move || job.run(&monitor)
        });
        Arc::new(Self { monitor, thread: Mutex::new(Some(thread)), end: Mutex::default(), folder, results, is_extracting, texts })
    }

    fn end(&self) -> Option<JobEnd> {
        let mut end = lock(&self.end);
        let mut thread = lock(&self.thread);
        if thread.as_ref().is_some_and(JoinHandle::is_finished) {
            // `Job::run` catches panics itself.
            let outcome = thread.take().map(|thread| thread.join().unwrap_or(Outcome::Failed(Error::Internal)));
            *end = outcome.map(|outcome| self.summary(&outcome));
        }
        end.clone()
    }

    fn summary(&self, outcome: &Outcome) -> JobEnd {
        let texts = self.texts;
        let report = self.monitor.report();
        let note = match outcome {
            Outcome::Done => Note::new(Tone::Good, texts.done),
            Outcome::DoneWithProblems => Note::new(Tone::Warning, (texts.done_with_problems)(report.problems)),
            Outcome::Failed(error) => Note::new(Tone::Bad, (texts.failed)(&self.error(error))),
            Outcome::Cancelled if self.is_extracting => Note::new(Tone::Neutral, texts.cancelled_extract),
            Outcome::Cancelled => Note::new(Tone::Neutral, texts.cancelled),
        };
        let hidden = report.problems.saturating_sub(SHOWN_PROBLEMS);
        let show = match &report.results[..] {
            [only] => Some(only),
            _ if !report.results.is_empty() || self.monitor.has_left_files() => Some(&self.folder),
            _ => None,
        };
        let files = self.results.iter().filter_map(|(input, result)| {
            let note = if report.results.contains(result) {
                Note::new(Tone::Good, texts.done)
            } else {
                let problem = report.log.iter().find_map(|entry| match entry {
                    Entry::Problem(problem) if problem.input.as_ref() == Some(input) => Some(problem),
                    _ => None,
                })?;
                Note::new(Tone::Bad, self.error(&problem.error))
            };
            Some(FileEnd { path: input.display().to_string(), note })
        });
        JobEnd {
            note,
            problems: report.first_problems().take(SHOWN_PROBLEMS).map(|problem| self.problem(problem)).collect(),
            hidden_problems: (hidden > 0).then(|| (texts.more_problems)(hidden)),
            show: show.map(|path| path.display().to_string()),
            files: files.collect(),
        }
    }

    /// The file comes first, then what is wrong with it.
    fn problem(&self, problem: &Problem) -> String {
        format!("{}: {}", problem.file, self.error(&problem.error))
    }

    /// macOS asks the user about some folders, who may have said no.
    fn error(&self, error: &Error) -> String {
        match error {
            Error::OutputFolder { reason, .. } if matches!(&**reason, Error::Io(io) if io.kind() == ErrorKind::PermissionDenied) => {
                self.texts.mac.access.into()
            }
            error => self.texts.error(error),
        }
    }
}
