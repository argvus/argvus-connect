//! The OAuth client file downloaded from the Google Cloud console.
//!
//! For a "Desktop app" client, Google offers a JSON file like:
//!
//! ```json
//! {"installed": {"client_id": "….apps.googleusercontent.com", "client_secret": "…", …}}
//! ```

use serde::Deserialize;
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum CredentialsError {
  #[error("cannot read {path}: {source}")]
  Read {
    path: String,
    source: std::io::Error,
  },
  #[error("{0} is not an OAuth client file of a Desktop app")]
  Invalid(String),
}

#[derive(Deserialize)]
struct ClientFile {
  installed: Option<ClientEntry>,
}

#[derive(Deserialize)]
struct ClientEntry {
  client_id: String,
  client_secret: String,
}

/// Reads the client ID and secret from a client file.
pub fn read_client_file(path: &Path) -> Result<(String, String), CredentialsError> {
  let display = path.display().to_string();
  let contents = std::fs::read_to_string(path).map_err(|source| CredentialsError::Read {
    path: display.clone(),
    source,
  })?;
  let file: ClientFile =
    serde_json::from_str(&contents).map_err(|_| CredentialsError::Invalid(display.clone()))?;
  // Only "installed" (Desktop app) clients may use the loopback redirect.
  let entry = file.installed.ok_or(CredentialsError::Invalid(display))?;
  Ok((entry.client_id, entry.client_secret))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn reads_desktop_clients_and_rejects_web_clients() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let desktop = directory.path().join("desktop.json");
    std::fs::write(
      &desktop,
      r#"{"installed":{"client_id":"id.apps.googleusercontent.com","client_secret":"s","redirect_uris":["http://localhost"]}}"#,
    )
    .expect("write");
    assert_eq!(
      read_client_file(&desktop).expect("desktop client"),
      ("id.apps.googleusercontent.com".to_owned(), "s".to_owned())
    );

    let web = directory.path().join("web.json");
    std::fs::write(&web, r#"{"web":{"client_id":"x","client_secret":"y"}}"#).expect("write");
    assert!(matches!(
      read_client_file(&web),
      Err(CredentialsError::Invalid(_))
    ));
  }
}
