//! Everything that works on packages. It doesn't know the window.

pub mod crypto;
pub mod error;
pub mod firmware;
pub mod keys;
pub mod nca;

#[cfg(test)]
pub mod fixture;

use libhac::ReadAt;
use std::sync::Arc;

/// Bytes that can be read at any position, from several threads.
pub type Source = Arc<dyn ReadAt + Send + Sync>;
