//! ARGVUS Connect daemon.
//!
//! Owns `org.argvus.Connect1` on the session bus and runs three kinds of
//! threads:
//!
//! - the zbus dispatcher, which turns method calls into [`controller::Command`]s;
//! - the controller, the only thread that changes the account, the mount and
//!   the configuration;
//! - helper threads for slow work (keyring access, sign-in, synchronization),
//!   which report back to the controller with commands.

mod board;
mod controller;
mod login;
mod service;
mod sync_worker;
mod termination;

use argvus_connect_core::paths::{Paths, PathsError};
use argvus_connect_ipc::{BUS_NAME, OBJECT_PATH};
use board::StatusBoard;
use controller::Controller;
use service::ConnectService;
use std::process::ExitCode;
use std::sync::{Arc, mpsc};

#[derive(Debug, thiserror::Error)]
enum DaemonError {
  #[error(transparent)]
  Paths(#[from] PathsError),
  #[error("cannot register on the session bus: {0}")]
  Bus(#[from] zbus::Error),
  #[error("cannot watch termination signals: {0}")]
  Signals(std::io::Error),
}

fn main() -> ExitCode {
  env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
  match run() {
    Ok(()) => ExitCode::SUCCESS,
    Err(error) => {
      log::error!("{error}");
      ExitCode::FAILURE
    }
  }
}

fn run() -> Result<(), DaemonError> {
  let paths = Paths::from_environment()?;
  let (commands, inbox) = mpsc::channel();
  let board = Arc::new(StatusBoard::default());
  let service = ConnectService::new(commands.clone(), Arc::clone(&board));

  // The object is served before the name is requested, so a client started
  // by D-Bus activation never sees the name without the object.
  let connection = zbus::blocking::connection::Builder::session()?
    .serve_at(OBJECT_PATH, service)?
    .name(BUS_NAME)?
    .build()?;
  board.attach(
    connection
      .object_server()
      .interface::<_, ConnectService>(OBJECT_PATH)?,
  );
  termination::forward_to(commands.clone()).map_err(DaemonError::Signals)?;
  log::info!("serving {BUS_NAME}");

  Controller::new(paths, board, commands, inbox).run();
  Ok(())
}
