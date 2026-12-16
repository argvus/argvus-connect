//! `argvus-connect`: the window, the TUI and the command line of ARGVUS Connect.

mod commands;
mod interface;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
  name = "argvus-connect",
  version,
  about = "Google Drive on the Linux desktop, mounted as a folder"
)]
struct Cli {
  /// Open the GTK window. Without --gui or --tui, the interface chosen in
  /// the ARGVUS Control Center opens (the window by default).
  #[arg(long, conflicts_with = "tui")]
  gui: bool,
  /// Open the terminal interface.
  #[arg(long)]
  tui: bool,
  #[command(subcommand)]
  command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
  /// Show the account, mount and synchronization state.
  Status {
    /// Print the status as JSON.
    #[arg(long)]
    json: bool,
  },
  /// Set the OAuth client (type "Desktop app") created in the Google Cloud console.
  Configure {
    #[arg(long, requires = "client_secret", conflicts_with = "credentials_file")]
    client_id: Option<String>,
    #[arg(long, requires = "client_id")]
    client_secret: Option<String>,
    /// The client JSON file downloaded from the Google Cloud console.
    #[arg(long, value_name = "FILE", required_unless_present = "client_id")]
    credentials_file: Option<PathBuf>,
  },
  /// Sign in to Google Drive in the browser and wait for it to finish.
  Login,
  /// Sign out: unmount, forget the authorization and clear the cache.
  Logout,
  /// Mount Google Drive.
  Mount,
  /// Unmount Google Drive.
  Unmount,
  /// Check Google Drive for changes now.
  Sync,
  /// Remove the downloaded file blocks.
  ClearCache,
}

fn main() -> ExitCode {
  env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
  let cli = Cli::parse();
  if let Some(command) = cli.command {
    return commands::run(command);
  }
  match interface::choose(interface::Request {
    gui: cli.gui,
    tui: cli.tui,
    has_display: commands::has_display(),
  }) {
    interface::Interface::Window => commands::gui(),
    interface::Interface::Terminal => commands::tui(),
  }
}
