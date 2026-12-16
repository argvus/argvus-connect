//! State and keys of the TUI.

use crate::form::{Field, Form};
use argvus_connect_client::{
  Action, ClientEvent, ClientRequest, ClientWorker, Effect, Intent, Session, desktop,
  read_client_file,
};
use argvus_connect_core::texts::Texts;
use argvus_tui::confirm::{ConfirmOutcome, ConfirmState};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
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
  /// Selected row of the action list.
  pub selected: usize,
}

impl App {
  pub fn new(texts: Texts, worker: ClientWorker) -> Self {
    Self {
      texts,
      worker,
      session: Session::default(),
      screen: Screen::Main,
      selected: 0,
    }
  }

  pub fn actions(&self) -> Vec<Action> {
    self.session.actions()
  }

  pub fn apply(&mut self, event: ClientEvent) {
    let selected = self.actions().get(self.selected).copied();
    match self.session.apply(event, &self.texts) {
      Some(Effect::OpenUrl(url)) => self.open(&url),
      Some(Effect::Configured) => self.screen = Screen::Main,
      None => {}
    }
    // Keep the same action selected while the list changes around it.
    let actions = self.actions();
    self.selected = selected
      .and_then(|action| actions.iter().position(|offered| *offered == action))
      .unwrap_or(0)
      .min(actions.len().saturating_sub(1));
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
    let count = self.actions().len();
    match code {
      KeyCode::Esc | KeyCode::Char('q') => return Flow::Quit,
      KeyCode::Up | KeyCode::Char('k') => self.selected = self.selected.saturating_sub(1),
      KeyCode::Down | KeyCode::Char('j') => {
        self.selected = (self.selected + 1).min(count.saturating_sub(1));
      }
      KeyCode::Home => self.selected = 0,
      KeyCode::End => self.selected = count.saturating_sub(1),
      KeyCode::F(5) | KeyCode::Char('r') => self.send(ClientRequest::Refresh),
      KeyCode::Enter => {
        if let Some(action) = self.actions().get(self.selected).copied() {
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
