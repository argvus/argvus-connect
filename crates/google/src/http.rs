//! HTTP client and error mapping shared by the OAuth and Drive calls.

use argvus_connect_core::provider::ProviderError;
use reqwest::StatusCode;
use reqwest::blocking::{Client, Response};
use std::time::Duration;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
/// Default timeout of one request. Block downloads set a longer one.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
const USER_AGENT: &str = concat!("argvus-connect/", env!("CARGO_PKG_VERSION"));
/// Longest part of an error body kept in a message; enough for Google's JSON errors.
const ERROR_BODY_LIMIT: usize = 300;

/// The blocking client used for every Google request.
pub fn http_client() -> Result<Client, ProviderError> {
  Client::builder()
    .connect_timeout(CONNECT_TIMEOUT)
    .timeout(REQUEST_TIMEOUT)
    .user_agent(USER_AGENT)
    .build()
    .map_err(|error| ProviderError::Network(error.to_string()))
}

pub(crate) fn network_error(error: reqwest::Error) -> ProviderError {
  ProviderError::Network(error.to_string())
}

/// Whether the status asks the client to wait and try again.
pub(crate) fn is_retryable(status: StatusCode) -> bool {
  status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
}

/// Google reports per-user rate limits as 403 with a reason in the body.
pub(crate) fn is_rate_limit_body(body: &str) -> bool {
  body.contains("rateLimitExceeded") || body.contains("userRateLimitExceeded")
}

/// Google reports a full drive as 403 with this reason.
pub(crate) fn is_quota_body(body: &str) -> bool {
  body.contains("storageQuotaExceeded")
}

/// Seconds from the `Retry-After` header, when the server sent one.
pub(crate) fn retry_after(response: &Response) -> Option<Duration> {
  response
    .headers()
    .get(reqwest::header::RETRY_AFTER)
    .and_then(|value| value.to_str().ok())
    .and_then(|value| value.trim().parse::<u64>().ok())
    .map(Duration::from_secs)
}

/// A short, single-line excerpt of an error body for logs and messages.
pub(crate) fn excerpt(body: &str) -> String {
  let single_line: String = body.split_whitespace().collect::<Vec<_>>().join(" ");
  let mut end = single_line.len().min(ERROR_BODY_LIMIT);
  while !single_line.is_char_boundary(end) {
    end -= 1;
  }
  single_line[..end].to_owned()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn excerpt_is_single_line_and_bounded() {
    let body = format!("{{\n  \"error\": \"{}\"\n}}", "é".repeat(400));
    let short = excerpt(&body);
    assert!(!short.contains('\n'));
    assert!(short.len() <= ERROR_BODY_LIMIT);
  }

  #[test]
  fn classifies_retryable_statuses() {
    assert!(is_retryable(StatusCode::TOO_MANY_REQUESTS));
    assert!(is_retryable(StatusCode::SERVICE_UNAVAILABLE));
    assert!(!is_retryable(StatusCode::NOT_FOUND));
    assert!(is_rate_limit_body(r#"{"reason": "userRateLimitExceeded"}"#));
  }
}
