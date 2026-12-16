//! Read-only FUSE3 view of the remote drive.
//!
//! The filesystem answers from the current [`TreeHandle`] tree and reads file
//! content through the [`BlockReader`]. Mounting goes through `fusermount3`, so
//! no privileges are needed.

mod filesystem;
mod mount;

pub use filesystem::DriveFs;
pub use mount::{
  MountError, MountHandle, cleanup_stale_mount, is_mount_point, is_stale_mount, mount,
};

// Re-exported so the daemon names one crate for everything about the mount.
pub use argvus_connect_cache::BlockReader;
pub use argvus_connect_sync::TreeHandle;
