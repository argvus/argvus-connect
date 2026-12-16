//! Short-lived access tokens derived from the stored refresh token.

use crate::endpoints::Endpoints;
use crate::oauth::refresh_access_token;
use argvus_connect_core::config::GoogleClient;
use argvus_connect_core::provider::ProviderError;
use reqwest::blocking::Client;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Refresh this long before Google's expiry, so a token never expires mid-request.
const EXPIRY_MARGIN: Duration = Duration::from_secs(60);

/// What is needed to obtain access tokens without the user.
#[derive(Debug, Clone)]
pub struct Credentials {
  pub client: GoogleClient,
  pub refresh_token: String,
}

#[derive(Debug, Clone)]
struct AccessToken {
  value: String,
  refresh_at: Instant,
}

pub(crate) struct TokenSource {
  http: Client,
  endpoints: Endpoints,
  credentials: Credentials,
  cached: Mutex<Option<AccessToken>>,
}

impl TokenSource {
  pub(crate) fn new(http: Client, endpoints: Endpoints, credentials: Credentials) -> Self {
    Self {
      http,
      endpoints,
      credentials,
      cached: Mutex::new(None),
    }
  }

  /// Seeds the cache with the token of a sign-in that just finished.
  pub(crate) fn seed(&self, value: String, expires_in: Duration) {
    *self.cached() = Some(AccessToken {
      value,
      refresh_at: Instant::now() + expires_in.saturating_sub(EXPIRY_MARGIN),
    });
  }

  /// A valid access token, refreshed when the cached one is about to expire.
  pub(crate) fn access_token(&self) -> Result<String, ProviderError> {
    if let Some(token) = self.cached().as_ref()
      && Instant::now() < token.refresh_at
    {
      return Ok(token.value.clone());
    }
    // The refresh request runs without the lock; two threads that refresh at
    // the same time both get valid tokens, and the later one is kept.
    let (value, expires_in) = refresh_access_token(
      &self.http,
      &self.endpoints,
      &self.credentials.client,
      &self.credentials.refresh_token,
    )?;
    self.seed(value.clone(), expires_in);
    Ok(value)
  }

  /// Drops the cached token after the API rejected it.
  pub(crate) fn invalidate(&self) {
    *self.cached() = None;
  }

  fn cached(&self) -> MutexGuard<'_, Option<AccessToken>> {
    self.cached.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
