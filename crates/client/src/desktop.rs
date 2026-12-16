//! Opening folders and web pages with the user's default applications.

use std::ffi::OsStr;
use std::process::{Command, Stdio};

/// Opens `target` (a path or a URL) with `xdg-open`, without waiting for it.
pub fn open(target: impl AsRef<OsStr>) -> std::io::Result<()> {
  let mut child = Command::new("xdg-open")
    .arg(target)
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()?;
  // xdg-open exits once the handler started; reap it so no zombie stays behind.
  std::thread::spawn(move || {
    let _ = child.wait();
  });
  Ok(())
}
