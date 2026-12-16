//! Google Drive provider of ARGVUS Connect.
//!
//! - [`oauth`]: the OAuth 2.0 authorization code flow for desktop apps, with
//!   PKCE and a loopback redirect, as Google recommends for native clients.
//! - [`secrets`]: the refresh token, kept in the Secret Service keyring.
//! - [`drive`]: the Drive API v3 client that implements
//!   [`argvus_connect_core::provider::CloudProvider`] and, in `writes`,
//!   [`argvus_connect_core::provider::CloudWriter`].
//!
//! The sign-in asks for the full `drive` scope, the only one that lets the
//! mount rename, move and trash files that ARGVUS Connect did not create.

pub mod drive;
mod endpoints;
mod http;
pub mod oauth;
pub mod secrets;
mod tokens;
mod writes;

pub use drive::DriveProvider;
pub use endpoints::Endpoints;
pub use http::http_client;
pub use tokens::Credentials;

/// The OAuth scope ARGVUS Connect asks for: read and write access to the drive.
pub const DRIVE_SCOPE: &str = "https://www.googleapis.com/auth/drive";

/// Whether a space-separated list of granted scopes allows changing the drive.
///
/// Google lets the user untick a permission on the consent page, so the
/// granted list can be shorter than the requested one.
pub fn grants_write_access(granted_scopes: &str) -> bool {
  granted_scopes
    .split_whitespace()
    .any(|scope| scope == DRIVE_SCOPE)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn only_the_full_drive_scope_allows_writing() {
    assert!(grants_write_access(
      "openid https://www.googleapis.com/auth/drive"
    ));
    assert!(!grants_write_access(
      "https://www.googleapis.com/auth/drive.readonly"
    ));
    assert!(!grants_write_access(""));
  }
}
