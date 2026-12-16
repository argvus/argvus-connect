//! Disk cache of remote file content.
//!
//! Files are read in fixed-size blocks. Each block is stored once under a key
//! derived from the file ID and its revision, so a new revision never serves
//! stale bytes. When the cache grows past its limit, the least recently used
//! blocks are removed.

mod blocks;
mod reader;

pub use blocks::{BLOCK_SIZE, BlockCache, CacheUsage};
pub use reader::BlockReader;
