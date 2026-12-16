//! FUSE3 view of the remote drive.
//!
//! The filesystem answers from the current [`TreeHandle`] tree and reads file
//! content through the [`BlockReader`]. With [`WriteAccess`] it also creates
//! files and folders, renames, moves and trashes entries through the
//! provider. Mounting goes through `fusermount3`, so no privileges are needed.

mod filesystem;
mod mount;
#[cfg(test)]
mod test_drive;
mod upload;
mod writes;

pub use filesystem::DriveFs;
pub use mount::{
  MountError, MountHandle, cleanup_stale_mount, is_mount_point, is_stale_mount, mount,
};
pub use writes::{FailureReport, WriteAccess};

// Re-exported so the daemon names one crate for everything about the mount.
pub use argvus_connect_cache::BlockReader;
pub use argvus_connect_sync::{LocalChanges, TreeHandle};
