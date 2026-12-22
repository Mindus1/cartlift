//! Extracting games, updates and DLC from any number of files.

mod game;

use super::error::Result;
use super::input::{self, Input};
use super::keys::KeySet;
use super::monitor::{Monitor, Step};
use super::nx;
use super::paths::{display_name, free_name, stem, without_repetition};
use super::tree::Inputs;
use game::{Game, Member};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// What the user wants to have.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Parts {
    pub exefs: bool,
    pub romfs: bool,
    pub control: bool,
    pub dlc: bool,
}

impl Parts {
    pub const ALL: Self = Self { exefs: true, romfs: true, control: true, dlc: true };
}

#[derive(Clone, Debug)]
pub struct Extract {
    pub files: Vec<PathBuf>,
    pub folder: PathBuf,
    pub parts: Parts,
    /// What `info.txt` calls name, publisher, version and title ID.
    pub labels: [&'static str; 4],
    /// Languages of the game's name, best first.
    pub languages: &'static [&'static str],
}

impl Extract {
    pub fn run(&self, keys: Option<&KeySet>, monitor: &Monitor) -> Result<()> {
        let mut inputs = Vec::new();
        for path in without_repetition(&self.files) {
            monitor.check()?;
            let name = display_name(&path);
            monitor.step(Step::Reading(name.clone()));
            if let Some(mut input) = monitor.attempt(&name, input::open(&path, keys))? {
                if let Input::Package(package) = &mut input {
                    std::mem::take(&mut package.troubles).into_iter().for_each(|error| monitor.problem(&name, error));
                }
                inputs.push((path, name, input));
            }
        }
        let games = group(&inputs);
        let protected = Inputs::new(self.files.iter().map(PathBuf::as_path));
        let nx_files: Vec<&Path> =
            inputs.iter().filter(|(.., input)| matches!(input, Input::Nx)).map(|(path, ..)| path.as_path()).collect();
        let nx_size = |path: &Path| std::fs::metadata(path).map_or(1, |meta| meta.len());
        let games: Vec<Game> = games.into_iter().map(|(id, members)| Game::new(self, keys, id, members, &protected)).collect();
        monitor.plan(games.iter().map(Game::weight).sum::<u64>() + nx_files.iter().map(|path| nx_size(path)).sum::<u64>());

        super::output::create_folder(&self.folder)?;
        for game in games {
            let title = format!("{:016X}", game.id);
            let written = monitor.attempt(&title, game.extract(monitor))?;
            if written.is_some_and(|files| files > 0) {
                monitor.wrote(game.folder());
            }
        }
        for path in nx_files {
            let _stage = monitor.stage(nx_size(path), nx_size(path));
            let name = display_name(path);
            monitor.step(Step::Unpacking(name.clone()));
            monitor.attempt(&name, self.unpack_nx(path, monitor))?;
        }
        Ok(())
    }

    fn unpack_nx(&self, path: &Path, monitor: &Monitor) -> Result<()> {
        let folder = self.folder.join(free_name(&stem(path), "", |name| !self.folder.join(name).exists()));
        nx::unpack(path, &folder, monitor)?;
        monitor.wrote(folder);
        Ok(())
    }
}

type Opened = (PathBuf, String, Input);

/// All titles of a game, whatever file they are in.
fn group(inputs: &[Opened]) -> BTreeMap<u64, Vec<Member<'_>>> {
    let mut games: BTreeMap<u64, Vec<Member>> = BTreeMap::new();
    for (_, file, input) in inputs {
        match input {
            Input::Package(package) => {
                for title in &package.titles {
                    games.entry(title.game).or_default().push(Member::Package { file, package, title });
                }
            }
            Input::Nup(nup) => {
                for package in &nup.packages {
                    games.entry(package.game).or_default().push(Member::Nup { file, nup, package });
                }
            }
            Input::Nx => {}
        }
    }
    games
}

#[cfg(test)]
mod tests;
