//! State and keys of the TUI.

use crate::form::{Field, Form};
use argvus_connect_client::{
  Action, ActionGrid, ClientEvent, ClientRequest, ClientWorker, Direction, Effect, Intent, Session,
  desktop, read_client_file,
};
use argvus_connect_core::texts::Texts;
use argvus_tui::confirm::{ConfirmOutcome, ConfirmState};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::cell::Cell;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
  Continue,
  Quit,
}

pub enum Screen {
  Main,
  Configure(Form),
  Confirm(Action, ConfirmState),
}

pub struct App {
  pub texts: Texts,
  worker: ClientWorker,
  pub session: Session,
  pub screen: Screen,
  /// The chosen card. It stays chosen while the offered actions change
  /// around it; when it is no longer offered the first card is.
  selected: Option<Action>,
  /// Cards a row in the last frame drawn, so that the arrows move the way the
  /// grid looks.
  columns: Cell<usize>,
  /// Rows of the main screen scrolled away above the top.
  scroll: Cell<u16>,
}

impl App {
  pub fn new(texts: Texts, worker: ClientWorker) -> Self {
    Self {
      texts,
      worker,
      session: Session::default(),
      screen: Screen::Main,
      selected: None,
      columns: Cell::new(2),
      scroll: Cell::new(0),
    }
  }

  /// The scroll of a content `content` rows high in a view `view` rows high
  /// that keeps `chosen` (rows of the chosen card) in sight. It moves only
  /// as far as needed, so the screen does not jump while choosing.
  pub fn scroll_to(&self, chosen: Option<ratatui::layout::Rect>, view: u16, content: u16) -> u16 {
    let mut scroll = self.scroll.get().min(content.saturating_sub(view));
    if let Some(card) = chosen {
      let bottom = card.y + card.height;
      if bottom > scroll + view {
        scroll = bottom - view;
      }
      if card.y < scroll {
        scroll = card.y;
      }
    }
    self.scroll.set(scroll);
    scroll
  }

  /// The cards of the current status, with `columns` cards a row.
  pub fn grid(&self, columns: usize) -> ActionGrid {
    self.columns.set(columns);
    ActionGrid::new(&self.session.actions(), columns)
  }

  /// The highlighted card in `grid`.
  pub fn selected(&self, grid: &ActionGrid) -> Option<Action> {
    self
      .selected
      .filter(|action| grid.contains(*action))
      .or_else(|| grid.first())
  }

  pub fn apply(&mut self, event: ClientEvent) {
    match self.session.apply(event, &self.texts) {
      Some(Effect::OpenUrl(url)) => self.open(&url),
      Some(Effect::Configured) => self.screen = Screen::Main,
      None => {}
    }
  }

  pub fn key(&mut self, key: KeyEvent) -> Flow {
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
      return Flow::Quit;
    }
    match &mut self.screen {
      Screen::Main => return self.main_key(key.code),
      Screen::Configure(form) => {
        if let Some(next) = form_key(form, key, &self.texts) {
          match next {
            FormResult::Cancel => self.screen = Screen::Main,
            FormResult::Save(request) => self.send(request),
          }
        }
      }
      Screen::Confirm(action, state) => match state.handle(key.code) {
        ConfirmOutcome::Pending => {}
        ConfirmOutcome::Cancelled => self.screen = Screen::Main,
        ConfirmOutcome::Confirmed => {
          let action = *action;
          self.screen = Screen::Main;
          self.run(action);
        }
      },
    }
    Flow::Continue
  }

  pub fn paste(&mut self, text: &str) {
    if let Screen::Configure(form) = &mut self.screen {
      form.insert(text);
    }
  }

  fn main_key(&mut self, code: KeyCode) -> Flow {
    let grid = self.grid(self.columns.get());
    let current = self.selected(&grid);
    let direction = match code {
      KeyCode::Up | KeyCode::Char('k') => Some(Direction::Up),
      KeyCode::Down | KeyCode::Char('j') => Some(Direction::Down),
      KeyCode::Left | KeyCode::Char('h') => Some(Direction::Left),
      KeyCode::Right | KeyCode::Char('l') => Some(Direction::Right),
      _ => None,
    };
    if let (Some(direction), Some(current)) = (direction, current) {
      self.selected = Some(grid.step(current, direction));
      return Flow::Continue;
    }
    match code {
      KeyCode::Esc | KeyCode::Char('q') => return Flow::Quit,
      KeyCode::Home => self.selected = grid.first(),
      KeyCode::End => self.selected = grid.last(),
      KeyCode::F(5) | KeyCode::Char('r') => self.send(ClientRequest::Refresh),
      KeyCode::Enter => {
        if let Some(action) = current {
          self.selected = Some(action);
          self.choose(action);
        }
      }
      _ => {}
    }
    Flow::Continue
  }

  fn choose(&mut self, action: Action) {
    if action.needs_confirmation() {
      self.screen = Screen::Confirm(action, ConfirmState::new());
    } else {
      self.run(action);
    }
  }

  fn run(&mut self, action: Action) {
    let Some(status) = self.session.status().cloned() else {
      return;
    };
    match action.intent(&status) {
      Intent::Request(request) => self.send(request),
      Intent::Configure => self.screen = Screen::Configure(Form::default()),
      Intent::OpenUrl(url) => self.open(&url),
      Intent::OpenFolder(path) => self.open(&path),
    }
  }

  fn send(&mut self, request: ClientRequest) {
    self.session.started(&request);
    self.worker.send(request);
  }

  /// Opens a URL or folder. Without a graphical session this fails; the
  /// sign-in URL stays on screen to be copied into a browser elsewhere.
  fn open(&mut self, target: &str) {
    if target.is_empty() {
      return;
    }
    if let Err(error) = desktop::open(target) {
      log::warn!("cannot open {target}: {error}");
    }
  }
}

enum FormResult {
  Cancel,
  Save(ClientRequest),
}

fn form_key(form: &mut Form, key: KeyEvent, texts: &Texts) -> Option<FormResult> {
  let control = key.modifiers.contains(KeyModifiers::CONTROL);
  match key.code {
    KeyCode::Esc => return Some(FormResult::Cancel),
    KeyCode::Tab | KeyCode::Down => form.next(),
    KeyCode::BackTab | KeyCode::Up => form.previous(),
    KeyCode::Backspace => form.backspace(),
    KeyCode::Char('u') if control => form.clear_field(),
    KeyCode::Char(character) if !control => form.insert(&character.to_string()),
    KeyCode::Enter if form.focused() == Field::File => import(form, texts),
    KeyCode::Enter => {
      let client_id = form.client_id.trim().to_owned();
      let client_secret = form.client_secret.trim().to_owned();
      if client_id.is_empty() || client_secret.is_empty() {
        form.error = Some(texts.tr("configure.missing"));
        return None;
      }
      form.error = None;
      return Some(FormResult::Save(ClientRequest::Configure {
        client_id,
        client_secret,
      }));
    }
    _ => {}
  }
  None
}

/// Fills the ID and secret from the client file named in the first field.
fn import(form: &mut Form, texts: &Texts) {
  let path = expand_home(form.file.trim());
  match read_client_file(&path) {
    Ok((client_id, client_secret)) => {
      form.client_id = client_id;
      form.client_secret = client_secret;
      form.error = None;
      form.focus(Field::ClientSecret);
    }
    Err(error) => {
      log::warn!("{error}");
      form.error = Some(texts.tr("configure.file_invalid"));
    }
  }
}

/// `~/Downloads/client.json` → `$HOME/Downloads/client.json`.
fn expand_home(path: &str) -> PathBuf {
  match (path.strip_prefix("~/"), std::env::var_os("HOME")) {
    (Some(rest), Some(home)) => Path::new(&home).join(rest),
    _ => PathBuf::from(path),
  }
}
