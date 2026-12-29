//! Archive engine for Mero Packer.
//!
//! Formats are read through pure-Rust implementations:
//! - RAR 1.3 - 7.x via `rars`
//! - 7z via `sevenz-rust2`
//! - zip via `zip`
//! - tar and its compressed variants via `tar` plus the codec crates
//!
//! Nothing here touches the UI. The Tauri layer calls these functions.

mod create;
mod error;
mod extract;
mod format;
mod listing;
mod read;
mod remove;
mod repair;
mod test;

pub use create::{create, CreateFormat, CreateOptions};
pub use error::{Error, Result};
pub use extract::{extract, ExtractOptions};
pub use format::ArchiveFormat;
pub use listing::{info, list, ArchiveInfo, Entry};
pub use read::{read_entry, EntryData};
pub use remove::remove;
pub use repair::{repair, RepairReport};
pub use test::{test, TestReport};
