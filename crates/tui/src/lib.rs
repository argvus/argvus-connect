//! Terminal interface of ARGVUS Connect.
//!
//! Same status, actions and rules as the GTK window (both come from
//! `argvus-connect-client`), drawn with the shared ARGVUS Ratatui chrome.

mod app;
mod draw;
mod form;

use app::{App, Flow};
use argvus_connect_client::ClientWorker;
use argvus_connect_core::texts::Texts;
use argvus_theme::LiveTheme;
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use crossterm::event::{self, Event, KeyEventKind};
use std::time::Duration;

/// How long the loop waits for a key before it checks the daemon events.
const TICK: Duration = Duration::from_millis(100);

/// Runs the TUI until the user quits.
pub fn run() -> std::io::Result<()> {
  let texts = Texts::load();
  // The loop polls the event queue every tick, so the worker needs no wake-up.
  let (worker, events) = ClientWorker::spawn(|| {})?;
  let mut app = App::new(texts, worker);
  let mut theme = LiveTheme::default();
  install_panic_hook();
  let mut guard = TerminalGuard::new()?;
  let mut redraw = true;
  loop {
    while let Ok(event) = events.try_recv() {
      app.apply(event);
      redraw = true;
    }
    redraw |= theme.refresh();
    if redraw {
      guard
        .terminal_mut()
        .draw(|frame| draw::draw(frame, &app, &theme))?;
      redraw = false;
    }
    if !event::poll(TICK)? {
      continue;
    }
    let flow = match event::read()? {
      Event::Key(key) if key.kind != KeyEventKind::Release => app.key(key),
      Event::Paste(text) => {
        app.paste(&text);
        Flow::Continue
      }
      Event::Resize(..) => Flow::Continue,
      _ => continue,
    };
    if flow == Flow::Quit {
      return Ok(());
    }
    redraw = true;
  }
}
