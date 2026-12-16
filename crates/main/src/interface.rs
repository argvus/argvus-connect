//! Which interface opens when no `--gui` or `--tui` is given.
//!
//! With ARGVUS installed, Control Center > Appearance > Application Style >
//! Application Interfaces keeps the choice at [`INTERFACE_POINTER`], as it does
//! for the other ARGVUS applications. It is read through `argvus config`, so
//! ARGVUS Connect never depends on the layout of the ARGVUS configuration.

use std::process::{Command, Stdio};

/// JSON pointer of the preference in the ARGVUS configuration.
const INTERFACE_POINTER: &str = "/appearance/application_interfaces/connect";

/// Pointer of the ARGVUS window mode; `floating` allows no terminal applications.
const WINDOW_MODE_POINTER: &str = "/hyprland/window_mode";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interface {
  Window,
  Terminal,
}

/// What the choice depends on.
#[derive(Debug, Clone, Copy)]
pub struct Request {
  pub gui: bool,
  pub tui: bool,
  pub has_display: bool,
}

/// The interface to open. ARGVUS is asked only when the flags and the
/// display leave the choice open.
pub fn choose(request: Request) -> Interface {
  decide(request, || {
    let preference = argvus_value(INTERFACE_POINTER)?;
    let floating = argvus_value(WINDOW_MODE_POINTER).as_deref() == Some("floating");
    Some(preference == "tui" && !floating)
  })
}

/// `prefers_terminal` gives `None` without ARGVUS, `Some(true)` when the
/// terminal interface is chosen and the window mode allows it.
fn decide(request: Request, prefers_terminal: impl FnOnce() -> Option<bool>) -> Interface {
  if request.tui {
    return Interface::Terminal;
  }
  if request.gui {
    return Interface::Window;
  }
  // Over SSH or on a text console the window cannot open.
  if !request.has_display {
    return Interface::Terminal;
  }
  match prefers_terminal() {
    Some(true) => Interface::Terminal,
    Some(false) | None => Interface::Window,
  }
}

/// The value ARGVUS uses at `pointer`, defaults included; `None` when ARGVUS
/// is missing or fails.
fn argvus_value(pointer: &str) -> Option<String> {
  let output = Command::new("argvus")
    .args(["config", "get", pointer, "--effective", "--raw"])
    .stdin(Stdio::null())
    .stderr(Stdio::null())
    .output()
    .ok()?;
  output
    .status
    .success()
    .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

#[cfg(test)]
mod tests {
  use super::*;

  const ON_DESKTOP: Request = Request {
    gui: false,
    tui: false,
    has_display: true,
  };

  #[test]
  fn flags_win_without_asking_argvus() {
    let ask = || -> Option<bool> { panic!("ARGVUS must not be asked") };
    let tui = Request {
      tui: true,
      ..ON_DESKTOP
    };
    let gui = Request {
      gui: true,
      ..ON_DESKTOP
    };
    assert_eq!(decide(tui, ask), Interface::Terminal);
    assert_eq!(decide(gui, ask), Interface::Window);
  }

  #[test]
  fn without_a_display_the_terminal_opens() {
    let console = Request {
      has_display: false,
      ..ON_DESKTOP
    };
    assert_eq!(decide(console, || Some(false)), Interface::Terminal);
  }

  #[test]
  fn on_the_desktop_the_argvus_choice_decides() {
    assert_eq!(decide(ON_DESKTOP, || Some(true)), Interface::Terminal);
    assert_eq!(decide(ON_DESKTOP, || Some(false)), Interface::Window);
    assert_eq!(decide(ON_DESKTOP, || None), Interface::Window);
  }
}
