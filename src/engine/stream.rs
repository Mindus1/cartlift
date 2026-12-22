//! Copying in steps that a cancelled job can end.

use super::Source;
use super::error::Result;
use super::monitor::Monitor;
use libhac::ReadAt;
use std::io::{Read, Write};

/// How much is worked on between two looks at whether the job was cancelled.
pub const STEP: usize = 1 << 20;

/// Reads a range of a source from its beginning to its end.
pub struct RangeReader {
    source: Source,
    at: u64,
    end: u64,
}

impl RangeReader {
    pub fn new(source: Source, range: std::ops::Range<u64>) -> Self {
        Self { source, at: range.start, end: range.end }
    }

    pub fn whole(source: Source) -> Result<Self> {
        let end = source.size()?;
        Ok(Self::new(source, 0..end))
    }
}

impl Read for RangeReader {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let length = (self.end.saturating_sub(self.at)).min(buffer.len() as u64) as usize;
        self.source.read_at(self.at, &mut buffer[..length]).map_err(super::error::Error::from)?;
        self.at += length as u64;
        Ok(length)
    }
}

/// Fills the buffer as far as the reader goes.
pub fn fill(reader: &mut dyn Read, buffer: &mut [u8]) -> Result<usize> {
    let mut done = 0;
    while done < buffer.len() {
        match reader.read(&mut buffer[done..]) {
            Ok(0) => break,
            Ok(length) => done += length,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(done)
}

/// Hands the rest of a reader on in steps, counts it and gives its length.
pub fn in_steps(reader: &mut dyn Read, monitor: &Monitor, mut each: impl FnMut(&mut [u8]) -> Result<()>) -> Result<u64> {
    let mut buffer = vec![0; STEP];
    let mut total = 0;
    loop {
        let length = fill(reader, &mut buffer)?;
        if length == 0 {
            return Ok(total);
        }
        each(&mut buffer[..length])?;
        total += length as u64;
        monitor.advance(length as u64)?;
    }
}

pub fn copy(reader: &mut dyn Read, writer: &mut dyn Write, monitor: &Monitor) -> Result<u64> {
    in_steps(reader, monitor, |bytes| Ok(writer.write_all(bytes)?))
}
