//! Converting between containers.

mod folder;
mod nup;
mod package;

pub use folder::is_extracted_game;
pub use package::{Hashing, check_id, in_order, nca_name};

use super::error::{Error, Result};
use super::input::{FileKind, file_kind};
use super::keys::KeySet;
use super::monitor::Monitor;
use super::nup::Contents;
use super::output::check_space;
use super::paths::{display_name, is_inside, result_paths, without_repetition};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Nsp,
    Nsz { level: i32 },
    Nup,
    Nx,
}

impl Target {
    pub fn ending(self) -> &'static str {
        match self {
            Target::Nsp => ".nsp",
            Target::Nsz { .. } => ".nsz",
            Target::Nup => ".nup",
            Target::Nx => ".nx",
        }
    }

    /// Whether the target can be made from this file or folder.
    pub fn check(self, input: &Path) -> Result<()> {
        let fits = if input.is_dir() {
            matches!(self, Target::Nup | Target::Nx) && is_extracted_game(input)
        } else {
            match file_kind(input)? {
                FileKind::Package => {
                    super::package::Package::open(input)?;
                    matches!(self, Target::Nsp | Target::Nsz { .. })
                }
                FileKind::Nup => self == Target::Nx,
                FileKind::Nx => self == Target::Nup,
            }
        };
        if fits { Ok(()) } else { Err(Error::WrongInput) }
    }
}

#[derive(Clone, Debug)]
pub struct Convert {
    /// Files or folders.
    pub inputs: Vec<PathBuf>,
    pub folder: PathBuf,
    pub target: Target,
}

/// What will become of an input.
#[derive(Debug)]
pub struct Preview {
    pub input: PathBuf,
    pub result: PathBuf,
    /// There is a file with that name already.
    pub replaces: bool,
    /// Why it can't be done.
    pub trouble: Option<Error>,
}

impl Preview {
    pub fn new((input, result): (PathBuf, PathBuf), check: impl Fn(&Path) -> Result<()>) -> Self {
        Self { replaces: result.exists(), trouble: check(&input).err(), input, result }
    }
}

/// What one input needs.
struct Plan {
    /// Work, in bytes.
    weight: u64,
    /// Bytes on the disk, as far as they are certain.
    space: u64,
    /// What was found in a folder.
    packages: Vec<Contents>,
}

impl Convert {
    /// Where the result of each input goes. Repeated inputs are left out.
    pub fn results(&self) -> Vec<(PathBuf, PathBuf)> {
        let inputs = without_repetition(&self.inputs);
        let results = result_paths(&inputs, &self.folder, self.target.ending());
        inputs.into_iter().zip(results).collect()
    }

    /// Looks at every input without writing anything.
    pub fn preview(&self) -> Vec<Preview> {
        let check = |input: &Path| {
            self.target.check(input)?;
            let is_inside = input.is_dir() && is_inside(&self.folder, input);
            if is_inside { Err(Error::OutputInsideInput) } else { Ok(()) }
        };
        self.results().into_iter().map(|pair| Preview::new(pair, check)).collect()
    }

    pub fn run(&self, keys: Option<&KeySet>, monitor: &Monitor) -> Result<()> {
        if self.inputs.iter().any(|input| input.is_dir() && is_inside(&self.folder, input)) {
            return Err(Error::OutputInsideInput);
        }
        std::fs::create_dir_all(&self.folder)?;
        let mut work = Vec::new();
        for (input, result) in self.results() {
            monitor.check()?;
            let plan = self.target.check(&input).and_then(|()| self.plan(&input, keys, monitor));
            if let Some(plan) = monitor.attempt(&display_name(&input), plan)? {
                work.push((input, result, plan));
            }
        }
        check_space(&self.folder, work.iter().map(|(.., plan)| plan.space).sum())?;
        monitor.plan(work.iter().map(|(.., plan)| plan.weight).sum());
        for (input, result, plan) in work {
            let converted = self.convert(&input, &result, &plan, keys, monitor);
            if monitor.attempt(&display_name(&input), converted)?.is_some() {
                monitor.wrote(result);
            }
        }
        Ok(())
    }

    fn plan(&self, input: &Path, keys: Option<&KeySet>, monitor: &Monitor) -> Result<Plan> {
        match self.target {
            Target::Nsp | Target::Nsz { .. } => package::plan(input, self.target, keys),
            Target::Nup | Target::Nx => nup::plan(input, self.target, monitor),
        }
    }

    fn convert(&self, input: &Path, result: &Path, plan: &Plan, keys: Option<&KeySet>, monitor: &Monitor) -> Result<()> {
        match self.target {
            Target::Nsp => package::to_nsp(input, result, monitor),
            Target::Nsz { level } => package::to_nsz(input, result, level, keys.ok_or(Error::NoKeys)?, monitor),
            Target::Nup => nup::to_nup(input, result, plan, monitor),
            Target::Nx => nup::to_nx(input, result, plan, monitor),
        }
    }
}

#[cfg(test)]
mod tests;
