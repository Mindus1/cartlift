//! One zstd stream made by several threads, which a cancelled job doesn't have to wait for.

use super::error::{Error, Result};
use super::monitor::Monitor;
use std::io::Write;
use zstd::zstd_safe::zstd_sys::ZSTD_EndDirective;
use zstd::zstd_safe::{CCtx, CParameter, InBuffer, OutBuffer, get_error_name};

/// `ENOMEM` everywhere but on Windows.
const ERROR_NOT_ENOUGH_MEMORY: i32 = if cfg!(windows) { 8 } else { 12 };
const OUTPUT_SIZE: usize = 1 << 20;
/// The usual size at level 18. Higher levels would have half a gigabyte waiting for each thread.
const LARGEST_JOB: u32 = 32 << 20;

pub struct Compressor {
    /// Always there until it is dropped.
    context: Option<CCtx<'static>>,
    output: Vec<u8>,
    is_finished: bool,
}

impl Compressor {
    /// For exactly `size` bytes.
    pub fn new(level: i32, size: u64) -> Result<Self> {
        let mut context = CCtx::try_create().ok_or(Error::Internal)?;
        let parameters = [CParameter::CompressionLevel(level), CParameter::NbWorkers(workers(level)), CParameter::JobSize(LARGEST_JOB)];
        for parameter in parameters {
            context.set_parameter(parameter).map_err(own_error)?;
        }
        context.set_pledged_src_size(Some(size)).map_err(own_error)?;
        Ok(Self { context: Some(context), output: Vec::with_capacity(OUTPUT_SIZE), is_finished: false })
    }

    /// Takes all of `bytes` and writes what is ready.
    pub fn feed(&mut self, bytes: &[u8], writer: &mut dyn Write, monitor: &Monitor) -> Result<()> {
        let mut input = InBuffer::around(bytes);
        while input.pos < bytes.len() {
            self.step(&mut input, ZSTD_EndDirective::ZSTD_e_continue, writer, monitor)?;
        }
        Ok(())
    }

    /// Writes the rest.
    pub fn finish(mut self, writer: &mut dyn Write, monitor: &Monitor) -> Result<()> {
        while self.step(&mut InBuffer::around(&[]), ZSTD_EndDirective::ZSTD_e_end, writer, monitor)? > 0 {}
        self.is_finished = true;
        Ok(())
    }

    /// Gives an idea of how much is left to be written.
    fn step(&mut self, input: &mut InBuffer, end: ZSTD_EndDirective, writer: &mut dyn Write, monitor: &Monitor) -> Result<usize> {
        let context = self.context.as_mut().ok_or(Error::Internal)?;
        self.output.clear();
        let left = context.compress_stream2(&mut OutBuffer::around(&mut self.output), input, end).map_err(own_error)?;
        // What waits for a thread isn't done yet.
        monitor.set_stage_done(context.get_frame_progression().consumed);
        writer.write_all(&self.output)?;
        monitor.check()?;
        Ok(left)
    }
}

impl Drop for Compressor {
    fn drop(&mut self) {
        // The threads finish what they have begun, and that can take many seconds. Nobody needs to wait.
        if let Some(context) = self.context.take().filter(|_| !self.is_finished) {
            std::thread::spawn(move || drop(context));
        }
    }
}

/// The highest levels need more than half a gigabyte for each thread.
fn workers(level: i32) -> u32 {
    let threads = std::thread::available_parallelism().map_or(1, |count| count.get() as u32);
    if level >= 20 { threads.min(4) } else { threads }
}

fn own_error(code: usize) -> Error {
    if get_error_name(code).contains("memory") {
        std::io::Error::from_raw_os_error(ERROR_NOT_ENOUGH_MEMORY).into()
    } else {
        Error::Internal
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_number_for_too_little_memory_is_the_one_of_this_system() {
        assert_eq!(std::io::Error::from_raw_os_error(ERROR_NOT_ENOUGH_MEMORY).kind(), std::io::ErrorKind::OutOfMemory);
    }

    fn noise(size: usize) -> Vec<u8> {
        let mut state = 1u32;
        let next = || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            (state % 23) as u8
        };
        std::iter::repeat_with(next).take(size).collect()
    }

    #[test]
    fn it_can_be_read_again_and_counts_what_it_did() {
        let data = noise(3 << 20);
        let monitor = Monitor::default();
        monitor.plan(1);
        let _stage = monitor.stage(1, data.len() as u64);
        let mut out = Vec::new();
        let mut compressor = Compressor::new(3, data.len() as u64).unwrap();
        data.chunks(1 << 18).for_each(|part| compressor.feed(part, &mut out, &monitor).unwrap());
        compressor.finish(&mut out, &monitor).unwrap();
        assert!(zstd::decode_all(&out[..]).unwrap() == data);
        assert_eq!(monitor.progress(), 1.0);
    }

    #[test]
    fn cancelling_does_not_wait_for_the_threads() {
        let data = noise(24 << 20);
        let monitor = Monitor::default();
        monitor.plan(1);
        let _stage = monitor.stage(1, data.len() as u64);
        let mut compressor = Compressor::new(19, data.len() as u64).unwrap();
        compressor.feed(&data, &mut std::io::sink(), &monitor).unwrap();
        monitor.cancel();
        assert!(matches!(compressor.finish(&mut std::io::sink(), &monitor), Err(Error::Cancelled)));
        // Most of it was still waiting for a thread.
        assert!(monitor.progress() < 0.9, "{}", monitor.progress());
    }
}
