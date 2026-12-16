//! The state an interface keeps between daemon events.

use crate::actions::{Action, available_actions};
use crate::worker::{ClientEvent, ClientRequest};
use argvus_connect_core::texts::Texts;
use argvus_connect_ipc::Status;

/// A message for the user below the status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
  pub text: String,
  /// Technical detail, for a tooltip or a second line.
  pub detail: String,
  pub is_error: bool,
}

/// What the interface should do after an event, beyond redrawing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
  /// Open the sign-in page in the browser.
  OpenUrl(String),
  /// The configuration was saved; leave the form.
  Configured,
}

#[derive(Default)]
pub struct Session {
  status: Option<Status>,
  autostart: Option<bool>,
  notice: Option<Notice>,
  busy: Option<ClientRequest>,
}

impl Session {
  pub fn status(&self) -> Option<&Status> {
    self.status.as_ref()
  }

  pub fn notice(&self) -> Option<&Notice> {
    self.notice.as_ref()
  }

  /// The request still running, if any. Interfaces show it as busy.
  pub fn busy(&self) -> Option<&ClientRequest> {
    self.busy.as_ref()
  }

  /// The actions to offer. None before the first status arrives.
  pub fn actions(&self) -> Vec<Action> {
    self
      .status
      .as_ref()
      .map(|status| available_actions(status, self.autostart))
      .unwrap_or_default()
  }

  /// Records a request the interface just sent.
  pub fn started(&mut self, request: &ClientRequest) {
    if *request != ClientRequest::Refresh {
      self.busy = Some(request.clone());
      self.notice = None;
    }
  }

  pub fn apply(&mut self, event: ClientEvent, texts: &Texts) -> Option<Effect> {
    match event {
      ClientEvent::Status(status) => {
        self.status = Some(status);
        None
      }
      ClientEvent::Autostart(enabled) => {
        self.autostart = enabled;
        None
      }
      ClientEvent::SignInUrl(url) => Some(Effect::OpenUrl(url)),
      ClientEvent::Done(request) => {
        self.finish(&request);
        matches!(request, ClientRequest::Configure { .. }).then_some(Effect::Configured)
      }
      ClientEvent::Failed {
        request,
        message_key,
        detail,
      } => {
        self.finish(&request);
        self.notice = Some(Notice {
          text: texts.tr(message_key),
          detail,
          is_error: true,
        });
        None
      }
    }
  }

  /// Shows an error that did not come from the daemon (a file that cannot be read).
  pub fn report(&mut self, text: String, detail: String) {
    self.notice = Some(Notice {
      text,
      detail,
      is_error: true,
    });
  }

  fn finish(&mut self, request: &ClientRequest) {
    if self.busy.as_ref() == Some(request) {
      self.busy = None;
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_failure_ends_the_busy_state_and_explains_it() {
    let texts = Texts::load();
    let mut session = Session::default();
    session.started(&ClientRequest::Mount);
    assert_eq!(session.busy(), Some(&ClientRequest::Mount));
    let effect = session.apply(
      ClientEvent::Failed {
        request: ClientRequest::Mount,
        message_key: "error.mount_busy",
        detail: "busy".to_owned(),
      },
      &texts,
    );
    assert_eq!(effect, None);
    assert_eq!(session.busy(), None);
    assert!(session.notice().is_some_and(|notice| notice.is_error));
  }

  #[test]
  fn a_saved_configuration_closes_the_form() {
    let texts = Texts::load();
    let mut session = Session::default();
    let request = ClientRequest::Configure {
      client_id: "id".to_owned(),
      client_secret: "secret".to_owned(),
    };
    session.started(&request);
    assert_eq!(
      session.apply(ClientEvent::Done(request), &texts),
      Some(Effect::Configured)
    );
    assert_eq!(
      session.apply(ClientEvent::SignInUrl("https://x".to_owned()), &texts),
      Some(Effect::OpenUrl("https://x".to_owned()))
    );
  }
}
