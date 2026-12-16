//! Google Drive API v3 client.

use crate::endpoints::Endpoints;
use crate::http::{
  excerpt, is_quota_body, is_rate_limit_body, is_retryable, network_error, retry_after,
};
use crate::tokens::{Credentials, TokenSource};
use argvus_connect_core::model::{Change, ChangeBatch, EntryKind, RemoteEntry, RemoteId};
use argvus_connect_core::provider::{CloudProvider, ProviderError};
use reqwest::StatusCode;
use reqwest::blocking::{Client, RequestBuilder, Response};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::time::Duration;

/// File fields requested in listings, change feeds and write answers.
pub(crate) const FILE_FIELDS: &str =
  "id,name,mimeType,parents,size,md5Checksum,headRevisionId,modifiedTime,webViewLink,trashed";
pub(crate) const FOLDER_MIME_TYPE: &str = "application/vnd.google-apps.folder";
/// Prefix of Google-native types (Docs, Sheets, shortcuts…) that have no bytes to download.
const NATIVE_MIME_PREFIX: &str = "application/vnd.google-apps.";
const PAGE_SIZE: &str = "1000";
const MAXIMUM_ATTEMPTS: u32 = 4;
const FIRST_BACKOFF: Duration = Duration::from_secs(1);
/// A block download may take a while on a slow link.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(300);

/// Whether [`DriveProvider::send`] may send a request again by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Retry {
  /// Rate limits, server errors and timeouts are retried with backoff.
  Transient,
  /// Only a rejected access token is retried. Upload parts use this: after a
  /// failure they ask the session how much arrived instead of resending blindly.
  AuthorizationOnly,
}

pub struct DriveProvider {
  http: Client,
  endpoints: Endpoints,
  tokens: TokenSource,
}

impl DriveProvider {
  pub fn new(http: Client, endpoints: Endpoints, credentials: Credentials) -> Self {
    Self {
      tokens: TokenSource::new(http.clone(), endpoints.clone(), credentials),
      http,
      endpoints,
    }
  }

  /// Reuses the access token of a sign-in that just finished.
  pub fn with_access_token(self, access_token: String, expires_in: Duration) -> Self {
    self.tokens.seed(access_token, expires_in);
    self
  }

  pub(crate) fn url(&self, path: &str) -> String {
    format!("{}/{path}", self.endpoints.drive)
  }

  pub(crate) fn upload_url(&self, path: &str) -> String {
    format!("{}/{path}", self.endpoints.upload)
  }

  /// Sends a request built by `build`, with authorization and retries.
  ///
  /// A 401 refreshes the access token once; rate limits and server errors are
  /// retried with exponential backoff, honouring `Retry-After`.
  pub(crate) fn send(
    &self,
    build: impl Fn(&Client) -> RequestBuilder,
  ) -> Result<Response, ProviderError> {
    self.send_with(Retry::Transient, build)
  }

  /// [`Self::send`] with an explicit retry policy.
  ///
  /// 308 counts as an answer: a resumable upload session uses it for "part
  /// received, send the next one".
  pub(crate) fn send_with(
    &self,
    retry: Retry,
    build: impl Fn(&Client) -> RequestBuilder,
  ) -> Result<Response, ProviderError> {
    let mut backoff = FIRST_BACKOFF;
    let mut refreshed = false;
    for attempt in 1..=MAXIMUM_ATTEMPTS {
      let token = self.tokens.access_token()?;
      let last_attempt = attempt == MAXIMUM_ATTEMPTS || retry == Retry::AuthorizationOnly;
      let response = match build(&self.http).bearer_auth(token).send() {
        Ok(response) => response,
        Err(error) if !last_attempt && (error.is_timeout() || error.is_connect()) => {
          log::debug!("retrying after network error: {error}");
          std::thread::sleep(backoff);
          backoff *= 2;
          continue;
        }
        Err(error) => return Err(network_error(error)),
      };
      let status = response.status();
      if status.is_success()
        || status == StatusCode::RANGE_NOT_SATISFIABLE
        || status == StatusCode::PERMANENT_REDIRECT
      {
        return Ok(response);
      }
      if status == StatusCode::UNAUTHORIZED {
        if refreshed {
          return Err(ProviderError::Unauthorized);
        }
        refreshed = true;
        self.tokens.invalidate();
        continue;
      }
      let wait = retry_after(&response).unwrap_or(backoff);
      let body = response.text().unwrap_or_default();
      let rate_limited = status == StatusCode::FORBIDDEN && is_rate_limit_body(&body);
      if (is_retryable(status) || rate_limited) && !last_attempt {
        log::debug!("retrying Drive request after {status}");
        std::thread::sleep(wait);
        backoff *= 2;
        continue;
      }
      return Err(match status {
        StatusCode::NOT_FOUND => ProviderError::NotFound(excerpt(&body)),
        StatusCode::TOO_MANY_REQUESTS => ProviderError::RateLimited,
        _ if rate_limited => ProviderError::RateLimited,
        StatusCode::FORBIDDEN if is_quota_body(&body) => ProviderError::QuotaExceeded,
        _ => ProviderError::Protocol(format!("Drive API {status}: {}", excerpt(&body))),
      });
    }
    Err(ProviderError::RateLimited)
  }

  pub(crate) fn get_json<T: DeserializeOwned>(
    &self,
    path: &str,
    query: &[(&str, &str)],
  ) -> Result<T, ProviderError> {
    let url = self.url(path);
    let response = self.send(|http| http.get(&url).query(query))?;
    let body = response.bytes().map_err(network_error)?;
    serde_json::from_slice(&body)
      .map_err(|error| ProviderError::Protocol(format!("{path}: {error}")))
  }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DriveFile {
  id: String,
  #[serde(default)]
  name: String,
  #[serde(default)]
  mime_type: String,
  #[serde(default)]
  parents: Vec<String>,
  /// int64 values are strings in the Drive JSON.
  size: Option<String>,
  md5_checksum: Option<String>,
  head_revision_id: Option<String>,
  modified_time: Option<String>,
  web_view_link: Option<String>,
  #[serde(default)]
  trashed: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileList {
  next_page_token: Option<String>,
  #[serde(default)]
  files: Vec<DriveFile>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DriveChange {
  #[serde(default)]
  removed: bool,
  file_id: Option<String>,
  file: Option<DriveFile>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChangeList {
  next_page_token: Option<String>,
  new_start_page_token: Option<String>,
  #[serde(default)]
  changes: Vec<DriveChange>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StartPageToken {
  start_page_token: String,
}

#[derive(Deserialize)]
struct FileId {
  id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct About {
  user: AboutUser,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AboutUser {
  email_address: String,
}

/// Converts a Drive file to the shared model, or `None` for entries that
/// cannot be shown (trashed, or a native document without a link).
pub(crate) fn to_entry(file: DriveFile) -> Option<RemoteEntry> {
  if file.trashed {
    return None;
  }
  let kind = if file.mime_type == FOLDER_MIME_TYPE {
    EntryKind::Folder
  } else if file.mime_type.starts_with(NATIVE_MIME_PREFIX) {
    EntryKind::Link {
      url: file.web_view_link?,
    }
  } else {
    let revision = file
      .md5_checksum
      .or(file.head_revision_id)
      .or_else(|| file.modified_time.clone())
      .unwrap_or_default();
    EntryKind::File {
      size: file
        .size
        .as_deref()
        .and_then(|size| size.parse().ok())
        .unwrap_or(0),
      revision,
    }
  };
  let modified_unix = file
    .modified_time
    .as_deref()
    .and_then(|time| chrono::DateTime::parse_from_rfc3339(time).ok())
    .map_or(0, |time| time.timestamp());
  Some(RemoteEntry {
    id: RemoteId(file.id),
    name: file.name,
    // Drive gives a file one parent since 2020; older multi-parent files keep the first.
    parent: file.parents.into_iter().next().map(RemoteId),
    kind,
    modified_unix,
  })
}

impl CloudProvider for DriveProvider {
  fn account_name(&self) -> Result<String, ProviderError> {
    let about: About = self.get_json("about", &[("fields", "user(emailAddress)")])?;
    Ok(about.user.email_address)
  }

  fn root_id(&self) -> Result<RemoteId, ProviderError> {
    let root: FileId = self.get_json("files/root", &[("fields", "id")])?;
    Ok(RemoteId(root.id))
  }

  fn list_all(&self) -> Result<Vec<RemoteEntry>, ProviderError> {
    let fields = format!("nextPageToken,files({FILE_FIELDS})");
    let mut entries = Vec::new();
    let mut page_token: Option<String> = None;
    loop {
      let mut query = vec![
        ("q", "trashed = false"),
        ("spaces", "drive"),
        ("pageSize", PAGE_SIZE),
        ("fields", fields.as_str()),
      ];
      if let Some(token) = page_token.as_deref() {
        query.push(("pageToken", token));
      }
      let page: FileList = self.get_json("files", &query)?;
      entries.extend(page.files.into_iter().filter_map(to_entry));
      match page.next_page_token {
        Some(token) => page_token = Some(token),
        None => return Ok(entries),
      }
    }
  }

  fn start_change_token(&self) -> Result<String, ProviderError> {
    let token: StartPageToken = self.get_json("changes/startPageToken", &[])?;
    Ok(token.start_page_token)
  }

  fn changes_since(&self, token: &str) -> Result<ChangeBatch, ProviderError> {
    let fields =
      format!("nextPageToken,newStartPageToken,changes(removed,fileId,file({FILE_FIELDS}))");
    let mut changes = Vec::new();
    let mut page_token = token.to_owned();
    loop {
      let page: ChangeList = self.get_json(
        "changes",
        &[
          ("pageToken", page_token.as_str()),
          ("spaces", "drive"),
          ("pageSize", PAGE_SIZE),
          ("includeRemoved", "true"),
          ("fields", fields.as_str()),
        ],
      )?;
      for change in page.changes {
        let Some(file_id) = change
          .file_id
          .or_else(|| change.file.as_ref().map(|file| file.id.clone()))
        else {
          continue;
        };
        let entry = if change.removed {
          None
        } else {
          change.file.and_then(to_entry)
        };
        changes.push(match entry {
          Some(entry) => Change::Upsert(entry),
          None => Change::Removed(RemoteId(file_id)),
        });
      }
      // Drive sends nextPageToken while more pages follow, and newStartPageToken
      // on the last page only.
      match (page.next_page_token, page.new_start_page_token) {
        (Some(next), _) => page_token = next,
        (None, Some(next_token)) => {
          return Ok(ChangeBatch {
            changes,
            next_token,
          });
        }
        (None, None) => {
          return Err(ProviderError::Protocol(
            "change page without a next token".to_owned(),
          ));
        }
      }
    }
  }

  fn read_range(&self, id: &RemoteId, offset: u64, length: u64) -> Result<Vec<u8>, ProviderError> {
    if length == 0 {
      return Ok(Vec::new());
    }
    let url = self.url(&format!("files/{}", id.as_str()));
    let last_byte = offset + length - 1;
    let response = self.send(|http| {
      http
        .get(&url)
        .query(&[("alt", "media")])
        .header(
          reqwest::header::RANGE,
          format!("bytes={offset}-{last_byte}"),
        )
        .timeout(DOWNLOAD_TIMEOUT)
    })?;
    let status = response.status();
    if status == StatusCode::RANGE_NOT_SATISFIABLE {
      return Ok(Vec::new());
    }
    let body = response.bytes().map_err(network_error)?;
    if status == StatusCode::PARTIAL_CONTENT {
      return Ok(body.to_vec());
    }
    // A server that ignores Range sends the whole file; keep the asked part.
    let start = usize::try_from(offset)
      .unwrap_or(usize::MAX)
      .min(body.len());
    let end = usize::try_from(offset + length)
      .unwrap_or(usize::MAX)
      .min(body.len());
    Ok(body[start..end].to_vec())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn drive_file(json: &str) -> DriveFile {
    serde_json::from_str(json).expect("drive file")
  }

  #[test]
  fn maps_regular_files_with_checksum_revision() {
    let entry = to_entry(drive_file(
      r#"{"id":"1","name":"a.pdf","mimeType":"application/pdf","parents":["root"],
          "size":"1234","md5Checksum":"abc","modifiedTime":"2024-05-01T10:00:00.000Z"}"#,
    ))
    .expect("entry");
    assert_eq!(
      entry.kind,
      EntryKind::File {
        size: 1234,
        revision: "abc".to_owned()
      }
    );
    assert_eq!(entry.parent, Some(RemoteId::from("root")));
    assert_eq!(entry.modified_unix, 1_714_557_600);
  }

  #[test]
  fn maps_folders_native_documents_and_trash() {
    let folder = to_entry(drive_file(
      r#"{"id":"f","name":"F","mimeType":"application/vnd.google-apps.folder"}"#,
    ))
    .expect("folder");
    assert_eq!(folder.kind, EntryKind::Folder);

    let document = to_entry(drive_file(
      r#"{"id":"d","name":"D","mimeType":"application/vnd.google-apps.document",
          "webViewLink":"https://docs.google.com/document/d/d/edit"}"#,
    ))
    .expect("document");
    assert!(matches!(document.kind, EntryKind::Link { .. }));

    assert!(
      to_entry(drive_file(
        r#"{"id":"n","name":"N","mimeType":"application/vnd.google-apps.form"}"#
      ))
      .is_none(),
      "native document without a link"
    );
    assert!(
      to_entry(drive_file(
        r#"{"id":"t","name":"T","mimeType":"text/plain","trashed":true}"#
      ))
      .is_none()
    );
  }
}
