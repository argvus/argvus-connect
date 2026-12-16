//! The client ID form: three single-line fields.

/// The fields in focus order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
  /// Path of the JSON file from the Google Cloud console (optional).
  File,
  ClientId,
  ClientSecret,
}

impl Field {
  pub const ALL: [Self; 3] = [Self::File, Self::ClientId, Self::ClientSecret];

  pub fn label_key(self) -> &'static str {
    match self {
      Self::File => "configure.client_file",
      Self::ClientId => "configure.client_id",
      Self::ClientSecret => "configure.client_secret",
    }
  }
}

#[derive(Debug, Default)]
pub struct Form {
  pub file: String,
  pub client_id: String,
  pub client_secret: String,
  focus: usize,
  /// Translated error shown under the fields.
  pub error: Option<String>,
}

impl Form {
  pub fn focused(&self) -> Field {
    Field::ALL[self.focus]
  }

  pub fn next(&mut self) {
    self.focus = (self.focus + 1) % Field::ALL.len();
  }

  pub fn previous(&mut self) {
    self.focus = (self.focus + Field::ALL.len() - 1) % Field::ALL.len();
  }

  pub fn focus(&mut self, field: Field) {
    self.focus = Field::ALL
      .iter()
      .position(|item| *item == field)
      .unwrap_or(0);
  }

  pub fn value(&self, field: Field) -> &str {
    match field {
      Field::File => &self.file,
      Field::ClientId => &self.client_id,
      Field::ClientSecret => &self.client_secret,
    }
  }

  fn value_mut(&mut self) -> &mut String {
    match self.focused() {
      Field::File => &mut self.file,
      Field::ClientId => &mut self.client_id,
      Field::ClientSecret => &mut self.client_secret,
    }
  }

  /// Types text into the focused field. Line breaks from a paste are dropped,
  /// since every field is a single line.
  pub fn insert(&mut self, text: &str) {
    let field = self.value_mut();
    field.extend(text.chars().filter(|character| !character.is_control()));
  }

  pub fn backspace(&mut self) {
    self.value_mut().pop();
  }

  pub fn clear_field(&mut self) {
    self.value_mut().clear();
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn focus_wraps_and_pastes_stay_on_one_line() {
    let mut form = Form::default();
    assert_eq!(form.focused(), Field::File);
    form.previous();
    assert_eq!(form.focused(), Field::ClientSecret);
    form.next();
    form.next();
    assert_eq!(form.focused(), Field::ClientId);
    form.insert("abc\n.apps\tx");
    form.backspace();
    assert_eq!(form.client_id, "abc.apps");
    form.clear_field();
    assert!(form.client_id.is_empty());
  }
}
