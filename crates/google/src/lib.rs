//! Google Drive provider of ARGVUS Connect.
//!
//! - [`oauth`]: the OAuth 2.0 authorization code flow for desktop apps, with
//!   PKCE and a loopback redirect, as Google recommends for native clients.
//! - [`secrets`]: the refresh token, kept in the Secret Service keyring.
//! - [`drive`]: the Drive API v3 client that implements
//!   [`argvus_connect_core::provider::CloudProvider`].
//!
//! Only the `drive.readonly` scope is requested: the mount is read-only.

pub mod drive;
mod endpoints;
mod http;
pub mod oauth;
pub mod secrets;
mod tokens;

pub use drive::DriveProvider;
pub use endpoints::Endpoints;
pub use http::http_client;
pub use tokens::Credentials;

/// The only OAuth scope ARGVUS Connect asks for.
pub const DRIVE_READONLY_SCOPE: &str = "https://www.googleapis.com/auth/drive.readonly";
