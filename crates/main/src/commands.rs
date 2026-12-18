//! The subcommands and the choice of interface.

use crate::Command;
use argvus_connect_client::{
  AccountState, ClientError, DaemonClient, Problem, StatusView, desktop, read_client_file,
};
use argvus_connect_core::texts::Texts;
use std::io::IsTerminal;
use std::process::ExitCode;

/// Window class of the terminal that hosts the TUI when it starts outside one.
/// The desktop entry's TUI action uses the same class.
const TUI_WINDOW_CLASS: &str = "argvus-connect-tui";

pub fn has_display() -> bool {
  ["WAYLAND_DISPLAY", "DISPLAY"]
    .iter()
    .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
}

pub fn gui() -> ExitCode {
  // One window: an open one is focused, and Hyprland switches to its workspace.
  if argvus_single_instance::focus_existing(argvus_single_instance::Target::Class(
    argvus_connect_core::APPLICATION_ID,
  )) {
    return ExitCode::SUCCESS;
  }
  argvus_connect_gtk::run()
}

pub fn tui() -> ExitCode {
  let texts = Texts::load();
  if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
    return match argvus_connect_tui::run() {
      Ok(()) => ExitCode::SUCCESS,
      Err(error) => fail(&texts.tr("error.terminal"), &error.to_string()),
    };
  }
  // Started from a menu or a key binding: open a terminal window through the
  // ARGVUS terminal wrapper, which picks the configured terminal backend.
  let Ok(executable) = std::env::current_exe() else {
    return fail(&texts.tr("error.tui_needs_terminal"), "");
  };
  // One terminal window: an open one is focused instead of starting another.
  let mut command = std::process::Command::new("argvus");
  command
    .args([
      "tui-terminal",
      "--class",
      TUI_WINDOW_CLASS,
      "--title",
      "ARGVUS Connect",
      "--profile",
      "tui-app",
      "--",
    ])
    .arg(executable)
    .arg("--tui");
  match argvus_single_instance::spawn_once(
    "connect-tui",
    argvus_single_instance::Target::Class(TUI_WINDOW_CLASS),
    &mut command,
  ) {
    Ok(argvus_single_instance::Spawned::Started(Some(status))) if !status.success() => {
      ExitCode::FAILURE
    }
    Ok(_) => ExitCode::SUCCESS,
    Err(error) => fail(&texts.tr("error.tui_needs_terminal"), &error.to_string()),
  }
}

pub fn run(command: Command) -> ExitCode {
  let texts = Texts::load();
  match execute(command, &texts) {
    Ok(code) => code,
    Err(error) => fail(&texts.tr(error.message_key()), &error.to_string()),
  }
}

fn execute(command: Command, texts: &Texts) -> Result<ExitCode, ClientError> {
  let daemon = DaemonClient::connect()?;
  match command {
    Command::Status { json } => {
      let status = daemon.status()?;
      if json {
        // Status only holds strings and integers, which always serialize.
        println!(
          "{}",
          serde_json::to_string_pretty(&status).unwrap_or_default()
        );
      } else {
        print_status(&status, texts);
      }
      return Ok(ExitCode::SUCCESS);
    }
    Command::Configure {
      client_id,
      client_secret,
      credentials_file,
    } => {
      let (id, secret) = match (client_id, client_secret, credentials_file) {
        (Some(id), Some(secret), _) => (id, secret),
        (_, _, Some(path)) => match read_client_file(&path) {
          Ok(pair) => pair,
          Err(error) => {
            return Ok(fail(
              &texts.tr("configure.file_invalid"),
              &error.to_string(),
            ));
          }
        },
        // clap requires one of the two forms.
        _ => return Ok(ExitCode::from(2)),
      };
      daemon.configure(&id, &secret)?;
    }
    Command::Login => return login(&daemon, texts),
    Command::Logout => daemon.logout()?,
    Command::Mount => daemon.mount()?,
    Command::Unmount => daemon.unmount()?,
    Command::Sync => daemon.sync_now()?,
    Command::ClearCache => daemon.clear_cache()?,
  }
  println!("{}", StatusView::new(&daemon.status()?, texts).headline);
  Ok(ExitCode::SUCCESS)
}

/// Starts the sign-in, opens the browser and waits until the daemon reports
/// the result (it gives up by itself after five minutes).
fn login(daemon: &DaemonClient, texts: &Texts) -> Result<ExitCode, ClientError> {
  // Subscribed first: the result may arrive before `begin_login` returns here.
  let changes = daemon.status_changes()?;
  let url = daemon.begin_login()?;
  println!("{}", texts.tr("cli.open_url"));
  println!("{url}");
  if has_display()
    && let Err(error) = desktop::open(&url)
  {
    log::warn!("cannot open the browser: {error}");
  }
  let mut outcome = ExitCode::FAILURE;
  changes.watch(|status| match status.account {
    AccountState::SigningIn => true,
    AccountState::SignedIn => {
      println!("{}", StatusView::new(&status, texts).headline);
      outcome = ExitCode::SUCCESS;
      false
    }
    AccountState::SignedOut | AccountState::NotConfigured => {
      // A sign-in cancelled from another interface carries no problem.
      if status.problem != Problem::None {
        let view = StatusView::new(&status, texts);
        eprintln!("{}", view.problem.unwrap_or(view.headline));
      }
      false
    }
  })?;
  Ok(outcome)
}

fn print_status(status: &argvus_connect_client::Status, texts: &Texts) {
  let view = StatusView::new(status, texts);
  println!("{}", view.headline);
  let width = view
    .rows()
    .map(|row| row.label.chars().count())
    .max()
    .unwrap_or(0);
  for row in view.rows() {
    println!("  {:width$}  {}", row.label, row.value);
    if let Some(detail) = &row.detail {
      println!("  {:width$}  {detail}", "");
    }
  }
  if let Some(problem) = view.problem {
    println!();
    println!("{problem}");
  }
}

fn fail(message: &str, detail: &str) -> ExitCode {
  eprintln!("argvus-connect: {message}");
  if !detail.is_empty() {
    eprintln!("  {detail}");
  }
  ExitCode::FAILURE
}
