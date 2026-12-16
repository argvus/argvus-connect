//! OAuth 2.0 for desktop apps: authorization code with PKCE and a loopback redirect.
//!
//! 1. [`PendingLogin::start`] binds `127.0.0.1` on a free port and builds the
//!    consent URL with a random `state` and an S256 code challenge.
//! 2. The interface opens the URL in the browser; Google redirects the browser
//!    to the loopback port with the authorization code.
//! 3. [`PendingLogin::wait_for_code`] accepts that request, checks `state` and
//!    answers the browser with a short page.
//! 4. [`exchange_code`] trades the code and the PKCE verifier for tokens.

use crate::endpoints::Endpoints;
use crate::http::{excerpt, network_error};
use argvus_connect_core::config::GoogleClient;
use argvus_connect_core::provider::ProviderError;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use reqwest::Url;
use reqwest::blocking::Client;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::{self, BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// How often the waiting loop checks for a connection and for cancellation.
const ACCEPT_POLL: Duration = Duration::from_millis(100);
/// A browser that connected must send its request quickly.
const CALLBACK_READ_TIMEOUT: Duration = Duration::from_secs(10);
/// Longest request line accepted on the loopback port.
const MAXIMUM_REQUEST_LINE: usize = 8 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum LoginError {
  #[error("cannot listen for the browser redirect: {0}")]
  Listen(io::Error),
  #[error("the sign-in was not completed in time")]
  TimedOut,
  #[error("the sign-in was cancelled")]
  Cancelled,
  /// The user refused consent, or Google refused the client.
  #[error("Google refused the authorization: {0}")]
  Denied(String),
  /// The redirect did not carry the `state` of this login: possibly a forged request.
  #[error("the browser redirect did not match this sign-in")]
  StateMismatch,
  #[error(transparent)]
  Provider(#[from] ProviderError),
}

/// Texts of the page the browser shows after the redirect, already translated.
#[derive(Debug, Clone)]
pub struct CallbackPage {
  pub success_title: String,
  pub success_message: String,
  pub failure_title: String,
  pub failure_message: String,
}

/// Authorization code and the data needed to redeem it.
#[derive(Debug)]
pub struct AuthorizationCode {
  code: String,
  verifier: String,
  redirect_uri: String,
}

/// Tokens returned by a successful exchange.
#[derive(Debug, Clone)]
pub struct TokenGrant {
  pub access_token: String,
  pub expires_in: Duration,
  pub refresh_token: String,
  /// Whether the user granted the permission to change the drive.
  pub writable: bool,
}

/// A sign-in waiting for the browser.
pub struct PendingLogin {
  listener: TcpListener,
  verifier: String,
  state: String,
  redirect_uri: String,
  authorization_url: String,
  cancelled: Arc<AtomicBool>,
}

impl PendingLogin {
  pub fn start(client: &GoogleClient, endpoints: &Endpoints) -> Result<Self, LoginError> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(LoginError::Listen)?;
    let port = listener.local_addr().map_err(LoginError::Listen)?.port();
    listener.set_nonblocking(true).map_err(LoginError::Listen)?;
    let redirect_uri = format!("http://127.0.0.1:{port}");
    let verifier = random_token(64)?;
    let state = random_token(32)?;
    let authorization_url = Url::parse_with_params(
      &endpoints.authorization,
      [
        ("client_id", client.client_id.as_str()),
        ("redirect_uri", redirect_uri.as_str()),
        ("response_type", "code"),
        ("scope", crate::DRIVE_SCOPE),
        ("code_challenge", code_challenge(&verifier).as_str()),
        ("code_challenge_method", "S256"),
        ("state", state.as_str()),
        // Offline access returns a refresh token; consent makes Google send a
        // new one even when the account authorized this client before.
        ("access_type", "offline"),
        ("prompt", "consent"),
      ],
    )
    .map_err(|error| ProviderError::Protocol(format!("authorization URL: {error}")))?
    .to_string();
    Ok(Self {
      listener,
      verifier,
      state,
      redirect_uri,
      authorization_url,
      cancelled: Arc::new(AtomicBool::new(false)),
    })
  }

  pub fn authorization_url(&self) -> &str {
    &self.authorization_url
  }

  /// A flag that makes [`Self::wait_for_code`] return [`LoginError::Cancelled`].
  pub fn cancellation(&self) -> Arc<AtomicBool> {
    Arc::clone(&self.cancelled)
  }

  /// Waits for the browser redirect and returns the authorization code.
  pub fn wait_for_code(
    self,
    timeout: Duration,
    page: &CallbackPage,
  ) -> Result<AuthorizationCode, LoginError> {
    let deadline = Instant::now() + timeout;
    loop {
      if self.cancelled.load(Ordering::SeqCst) {
        return Err(LoginError::Cancelled);
      }
      if Instant::now() >= deadline {
        return Err(LoginError::TimedOut);
      }
      let stream = match self.listener.accept() {
        Ok((stream, _)) => stream,
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
          std::thread::sleep(ACCEPT_POLL);
          continue;
        }
        Err(error) => return Err(LoginError::Listen(error)),
      };
      // Browsers also ask for /favicon.ico and may open speculative
      // connections; only a request with a code or an error ends the wait.
      if let Some(outcome) = self.handle_connection(stream, page) {
        return outcome;
      }
    }
  }

  fn handle_connection(
    &self,
    stream: TcpStream,
    page: &CallbackPage,
  ) -> Option<Result<AuthorizationCode, LoginError>> {
    let mut stream = stream;
    let target = read_request_target(&stream).ok()?;
    let outcome = parse_callback(&target, &self.state)?;
    let (title, message) = match &outcome {
      Ok(_) => (&page.success_title, &page.success_message),
      Err(_) => (&page.failure_title, &page.failure_message),
    };
    // The browser page is a courtesy: failing to send it changes nothing.
    let _ = stream.write_all(callback_response(title, message).as_bytes());
    Some(outcome.map(|code| AuthorizationCode {
      code,
      verifier: self.verifier.clone(),
      redirect_uri: self.redirect_uri.clone(),
    }))
  }
}

#[derive(Deserialize)]
struct TokenResponse {
  access_token: String,
  expires_in: u64,
  refresh_token: Option<String>,
  /// Granted scopes, space-separated. RFC 6749 lets the server leave it out
  /// when it granted exactly what was asked.
  scope: Option<String>,
}

#[derive(Deserialize)]
struct TokenErrorResponse {
  error: String,
}

/// Redeems the authorization code for an access and a refresh token.
pub fn exchange_code(
  http: &Client,
  endpoints: &Endpoints,
  client: &GoogleClient,
  code: AuthorizationCode,
) -> Result<TokenGrant, LoginError> {
  let response = http
    .post(&endpoints.token)
    .form(&[
      ("code", code.code.as_str()),
      ("client_id", client.client_id.as_str()),
      ("client_secret", client.client_secret.as_str()),
      ("redirect_uri", code.redirect_uri.as_str()),
      ("grant_type", "authorization_code"),
      ("code_verifier", code.verifier.as_str()),
    ])
    .send()
    .map_err(network_error)?;
  let token: TokenResponse = read_token_response(response)?;
  let refresh_token = token
    .refresh_token
    .ok_or_else(|| ProviderError::Protocol("the token response has no refresh token".to_owned()))?;
  let writable = token
    .scope
    .as_deref()
    .is_none_or(crate::grants_write_access);
  Ok(TokenGrant {
    access_token: token.access_token,
    expires_in: Duration::from_secs(token.expires_in),
    refresh_token,
    writable,
  })
}

/// Requests a new access token with the refresh token.
pub(crate) fn refresh_access_token(
  http: &Client,
  endpoints: &Endpoints,
  client: &GoogleClient,
  refresh_token: &str,
) -> Result<(String, Duration), ProviderError> {
  let response = http
    .post(&endpoints.token)
    .form(&[
      ("client_id", client.client_id.as_str()),
      ("client_secret", client.client_secret.as_str()),
      ("refresh_token", refresh_token),
      ("grant_type", "refresh_token"),
    ])
    .send()
    .map_err(network_error)?;
  match read_token_response::<TokenResponse>(response) {
    Ok(token) => Ok((token.access_token, Duration::from_secs(token.expires_in))),
    Err(LoginError::Denied(_)) => Err(ProviderError::Unauthorized),
    Err(LoginError::Provider(error)) => Err(error),
    Err(other) => Err(ProviderError::Protocol(other.to_string())),
  }
}

fn read_token_response<T: serde::de::DeserializeOwned>(
  response: reqwest::blocking::Response,
) -> Result<T, LoginError> {
  let status = response.status();
  let body = response.text().map_err(network_error)?;
  if status.is_success() {
    return serde_json::from_str(&body)
      .map_err(|error| ProviderError::Protocol(format!("token response: {error}")).into());
  }
  // invalid_grant (revoked or expired grant) and invalid_client (wrong client
  // credentials) are answers about the authorization, not transport failures.
  match serde_json::from_str::<TokenErrorResponse>(&body) {
    Ok(error) if error.error == "invalid_grant" || error.error == "invalid_client" => {
      Err(LoginError::Denied(error.error))
    }
    _ => {
      Err(ProviderError::Protocol(format!("token endpoint {status}: {}", excerpt(&body))).into())
    }
  }
}

/// RFC 7636 S256 challenge: BASE64URL(SHA256(verifier)).
fn code_challenge(verifier: &str) -> String {
  URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// Unguessable URL-safe token from `bytes` random bytes.
fn random_token(bytes: usize) -> Result<String, LoginError> {
  let mut buffer = vec![0; bytes];
  getrandom::fill(&mut buffer)
    .map_err(|error| LoginError::Listen(io::Error::other(error.to_string())))?;
  Ok(URL_SAFE_NO_PAD.encode(buffer))
}

/// Reads the request line of an HTTP request and returns its target (`/?code=…`).
fn read_request_target(stream: &TcpStream) -> io::Result<String> {
  stream.set_nonblocking(false)?;
  stream.set_read_timeout(Some(CALLBACK_READ_TIMEOUT))?;
  let mut line = String::new();
  // Bounded, so a client that never sends a newline cannot grow the buffer.
  BufReader::new(io::Read::take(stream, MAXIMUM_REQUEST_LINE as u64)).read_line(&mut line)?;
  let mut parts = line.split_whitespace();
  match (parts.next(), parts.next()) {
    (Some("GET"), Some(target)) => Ok(target.to_owned()),
    _ => Err(io::Error::new(
      io::ErrorKind::InvalidData,
      "not a GET request",
    )),
  }
}

/// The outcome carried by a redirect target, or `None` for unrelated requests.
fn parse_callback(target: &str, expected_state: &str) -> Option<Result<String, LoginError>> {
  let url = Url::parse("http://127.0.0.1").ok()?.join(target).ok()?;
  if url.path() != "/" {
    return None;
  }
  let mut code = None;
  let mut state = None;
  let mut error = None;
  for (key, value) in url.query_pairs() {
    match key.as_ref() {
      "code" => code = Some(value.into_owned()),
      "state" => state = Some(value.into_owned()),
      "error" => error = Some(value.into_owned()),
      _ => {}
    }
  }
  if code.is_none() && error.is_none() {
    return None;
  }
  if state.as_deref() != Some(expected_state) {
    return Some(Err(LoginError::StateMismatch));
  }
  match (code, error) {
    (_, Some(error)) => Some(Err(LoginError::Denied(error))),
    (Some(code), None) => Some(Ok(code)),
    (None, None) => None,
  }
}

fn callback_response(title: &str, message: &str) -> String {
  let body = format!(
    "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>{title}</title></head>\
     <body style=\"font-family: sans-serif; margin: 3em;\"><h1>{title}</h1><p>{message}</p></body></html>",
    title = escape_html(title),
    message = escape_html(message),
  );
  format!(
    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
    body.len()
  )
}

fn escape_html(text: &str) -> String {
  text
    .replace('&', "&amp;")
    .replace('<', "&lt;")
    .replace('>', "&gt;")
    .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn code_challenge_matches_rfc_7636_example() {
    assert_eq!(
      code_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
      "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    );
  }

  #[test]
  fn accepts_only_the_expected_state() {
    assert!(matches!(
      parse_callback("/?state=s1&code=4%2Fabc", "s1"),
      Some(Ok(code)) if code == "4/abc"
    ));
    assert!(matches!(
      parse_callback("/?state=other&code=x", "s1"),
      Some(Err(LoginError::StateMismatch))
    ));
    assert!(matches!(
      parse_callback("/?state=s1&error=access_denied", "s1"),
      Some(Err(LoginError::Denied(reason))) if reason == "access_denied"
    ));
    assert!(parse_callback("/favicon.ico", "s1").is_none());
    assert!(parse_callback("/?unrelated=1", "s1").is_none());
  }

  #[test]
  fn authorization_url_carries_pkce_and_offline_access() {
    let client = GoogleClient {
      client_id: "id".to_owned(),
      client_secret: "secret".to_owned(),
    };
    let login = PendingLogin::start(&client, &Endpoints::google()).expect("start");
    let url = Url::parse(login.authorization_url()).expect("url");
    let query: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();

    assert_eq!(query["client_id"], "id");
    assert_eq!(query["code_challenge_method"], "S256");
    assert_eq!(query["code_challenge"], code_challenge(&login.verifier));
    assert_eq!(query["access_type"], "offline");
    assert_eq!(query["scope"], crate::DRIVE_SCOPE);
    assert!(query["redirect_uri"].starts_with("http://127.0.0.1:"));
    assert!(
      !query.contains_key("client_secret"),
      "the secret never goes to the browser"
    );
  }

  #[test]
  fn callback_page_escapes_text() {
    let response = callback_response("<b>", "a & b");
    assert!(response.contains("&lt;b&gt;"));
    assert!(response.contains("a &amp; b"));
  }
}
