//! Everything that works on packages. It doesn't know the window.

pub mod compressor;
pub mod contents;
pub mod control;
pub mod convert;
pub mod crypto;
pub mod error;
pub mod extract;
pub mod firmware;
pub mod input;
pub mod job;
pub mod keys;
pub mod lower;
pub mod monitor;
pub mod nca;
pub mod ncz;
pub mod npdm;
pub mod nup;
pub mod nx;
pub mod output;
pub mod package;
pub mod paths;
pub mod scan;
pub mod stream;
pub mod titles;
pub mod tree;

#[cfg(any(test, feature = "fixture"))]
pub mod fixture;

use libhac::ReadAt;
use std::sync::Arc;

/// Bytes that can be read at any position, from several threads.
pub type Source = Arc<dyn ReadAt + Send + Sync>;
