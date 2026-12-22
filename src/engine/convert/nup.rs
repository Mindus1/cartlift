//! Between folders, NUP and NX.

use super::super::error::{Error, Result};
use super::super::monitor::{Monitor, Step};
use super::super::npdm;
use super::super::nup::{Contents, Nup, NupWriter};
use super::super::nx;
use super::super::output::TemporaryFolder;
use super::super::paths::display_name;
use super::folder::read_folder;
use super::{Plan, Target};
use std::io::Read;
use std::path::Path;

const LARGEST_NPDM: u64 = 1 << 20;

pub fn plan(input: &Path, target: Target, monitor: &Monitor) -> Result<Plan> {
    if !input.is_dir() {
        let size = std::fs::metadata(input)?.len();
        return Ok(Plan { weight: size, space: size / 4, packages: Vec::new() });
    }
    let packages = read_folder(input, monitor)?;
    let size = size_of(&packages);
    // An NX goes through a NUP that isn't compressed.
    let space = if target == Target::Nx { size } else { size / 4 };
    Ok(Plan { weight: size, space, packages })
}

fn size_of(packages: &[Contents]) -> u64 {
    packages.iter().flat_map(|package| &package.files).map(|file| file.size).sum()
}

fn work_folder(result: &Path) -> Result<TemporaryFolder> {
    TemporaryFolder::create(result.parent().ok_or(Error::Internal)?)
}

pub fn to_nup(input: &Path, result: &Path, plan: &Plan, monitor: &Monitor) -> Result<()> {
    let name = display_name(input);
    let weight = plan.weight;
    if !plan.packages.is_empty() {
        return write_nup(&plan.packages, &name, result, true, weight, monitor);
    }
    let folder = work_folder(result)?;
    let unpacked = folder.path().join("nx");
    monitor.step(Step::Unpacking(name.clone()));
    let stage = monitor.stage(weight / 2, 0);
    nx::unpack(input, &unpacked, monitor)?;
    drop(stage);
    write_nup(&read_folder(&unpacked, monitor)?, &name, result, true, weight - weight / 2, monitor)
}

fn write_nup(packages: &[Contents], name: &str, result: &Path, compress: bool, weight: u64, monitor: &Monitor) -> Result<()> {
    monitor.step(Step::Packing(name.to_owned()));
    let _stage = monitor.stage(weight, size_of(packages));
    NupWriter::write(result, packages, compress, monitor)
}

pub fn to_nx(input: &Path, result: &Path, plan: &Plan, monitor: &Monitor) -> Result<()> {
    let folder = work_folder(result)?;
    let name = display_name(input);
    let weight = plan.weight;
    let mut left = weight;
    let mut share = |part: u64| {
        left -= weight / part;
        weight / part
    };
    // nxformat refuses many programs for the Switch 2 in a folder, but takes them from a NUP.
    let packed = folder.path().join("nup");
    let nup = if !plan.packages.is_empty() {
        write_nup(&plan.packages, &name, &packed, false, share(4), monitor)?;
        packed.as_path()
    } else {
        input
    };
    let unfinished = folder.path().join("nx");
    let verify_weight = share(8);
    monitor.step(Step::Packing(name.clone()));
    let stage = monitor.stage(left, 0);
    nx::pack(nup, &unfinished, is_for_switch_2(&Nup::open(nup)?)?, monitor)?;
    drop(stage);
    monitor.step(Step::Verifying(name));
    let _stage = monitor.stage(verify_weight, 0);
    nx::verify(&unfinished, monitor)?;
    monitor.check()?;
    Ok(std::fs::rename(unfinished, result)?)
}

/// A NUP doesn't say which console it is for, but its programs do.
fn is_for_switch_2(nup: &Nup) -> Result<bool> {
    for package in &nup.packages {
        if package.game >> 56 == 0x04 {
            return Ok(true);
        }
        let program = package.files.iter().find(|file| file.path == "exefs/main.npdm" && file.size <= LARGEST_NPDM);
        if let Some(file) = program {
            let mut bytes = Vec::new();
            nup.reader(file)?.read_to_end(&mut bytes)?;
            if npdm::is_for_switch_2(&bytes) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
