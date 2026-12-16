//! SIGTERM and SIGINT end the daemon through the controller, which unmounts first.

use crate::controller::Command;
use signal_hook::consts::{SIGINT, SIGTERM};
use signal_hook::iterator::Signals;
use std::sync::mpsc::Sender;

pub fn forward_to(commands: Sender<Command>) -> std::io::Result<()> {
  let mut signals = Signals::new([SIGTERM, SIGINT])?;
  std::thread::Builder::new()
    .name("signals".to_owned())
    .spawn(move || {
      if let Some(signal) = signals.forever().next() {
        log::info!("received signal {signal}; shutting down");
        // The controller is gone only when the daemon is already exiting.
        let _ = commands.send(Command::Shutdown);
      }
    })?;
  Ok(())
}
