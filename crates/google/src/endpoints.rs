//! Google service URLs.

use std::env;

const AUTHORIZATION_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const DRIVE_URL: &str = "https://www.googleapis.com/drive/v3";
const UPLOAD_URL: &str = "https://www.googleapis.com/upload/drive/v3";

/// Developer overrides, so the daemon can run against a local fake server.
const AUTHORIZATION_URL_VARIABLE: &str = "ARGVUS_CONNECT_GOOGLE_AUTH_URL";
const TOKEN_URL_VARIABLE: &str = "ARGVUS_CONNECT_GOOGLE_TOKEN_URL";
const DRIVE_URL_VARIABLE: &str = "ARGVUS_CONNECT_GOOGLE_DRIVE_URL";
const UPLOAD_URL_VARIABLE: &str = "ARGVUS_CONNECT_GOOGLE_UPLOAD_URL";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoints {
  pub authorization: String,
  pub token: String,
  /// Drive API v3 base URL, without a trailing slash.
  pub drive: String,
  /// Drive API v3 upload URL, without a trailing slash.
  pub upload: String,
}

impl Endpoints {
  pub fn google() -> Self {
    Self {
      authorization: AUTHORIZATION_URL.to_owned(),
      token: TOKEN_URL.to_owned(),
      drive: DRIVE_URL.to_owned(),
      upload: UPLOAD_URL.to_owned(),
    }
  }

  /// Google's URLs, unless the developer variables point elsewhere.
  pub fn from_environment() -> Self {
    let read = |name: &str, default: String| {
      env::var(name)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or(default)
    };
    let google = Self::google();
    Self {
      authorization: read(AUTHORIZATION_URL_VARIABLE, google.authorization),
      token: read(TOKEN_URL_VARIABLE, google.token),
      drive: read(DRIVE_URL_VARIABLE, google.drive)
        .trim_end_matches('/')
        .to_owned(),
      upload: read(UPLOAD_URL_VARIABLE, google.upload)
        .trim_end_matches('/')
        .to_owned(),
    }
  }
}
