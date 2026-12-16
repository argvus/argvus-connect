//! Changes to the drive: folders, resumable uploads, renames, moves and trash.
//!
//! Uploads use the resumable protocol: a session is opened with the metadata,
//! then the content goes in parts. After a failed part the session tells how
//! many bytes it kept, and sending continues from there.

use crate::drive::{DriveFile, DriveProvider, FILE_FIELDS, FOLDER_MIME_TYPE, Retry, to_entry};
use crate::http::network_error;
use argvus_connect_core::model::{RemoteEntry, RemoteId};
use argvus_connect_core::provider::{
  CloudWriter, MetadataChange, ProviderError, StorageQuota, UploadSession, UploadTarget,
};
use chrono::{DateTime, SecondsFormat};
use reqwest::StatusCode;
use reqwest::blocking::Response;
use reqwest::header::{CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, LOCATION};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::time::Duration;

const JSON_CONTENT_TYPE: &str = "application/json; charset=UTF-8";
/// One upload part may take a while on a slow link.
const UPLOAD_TIMEOUT: Duration = Duration::from_secs(300);
/// Tries for one part, counting the ones that resume after asking the session.
const MAXIMUM_PART_ATTEMPTS: u32 = 4;
const FIRST_PART_BACKOFF: Duration = Duration::from_secs(1);

/// What the session answered to a part or to a status query.
enum PartOutcome {
  /// Bytes `0..received` arrived; the session waits for the rest.
  Incomplete {
    received: u64,
  },
  Finished(RemoteEntry),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct About {
  storage_quota: Quota,
}

/// int64 values are strings in the Drive JSON; `limit` is missing without a limit.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Quota {
  limit: Option<String>,
  usage: Option<String>,
}

impl DriveProvider {
  fn send_json(
    &self,
    method: reqwest::Method,
    url: &str,
    query: &[(&str, &str)],
    body: &Value,
  ) -> Result<Response, ProviderError> {
    let body = body.to_string();
    self.send(|http| {
      http
        .request(method.clone(), url)
        .query(query)
        .header(CONTENT_TYPE, JSON_CONTENT_TYPE)
        .body(body.clone())
    })
  }

  /// Sends `data` at `offset` once, without retrying anything but the token.
  fn put_part(
    &self,
    session: &UploadSession,
    offset: u64,
    data: &[u8],
    total: Option<u64>,
  ) -> Result<PartOutcome, ProviderError> {
    let range = content_range(offset, data.len() as u64, total);
    let response = self.send_with(Retry::AuthorizationOnly, |http| {
      http
        .put(&session.0)
        .header(CONTENT_RANGE, range.clone())
        .header(CONTENT_LENGTH, data.len())
        .body(data.to_vec())
        .timeout(UPLOAD_TIMEOUT)
    })?;
    part_outcome(response)
  }

  /// Asks the session how many bytes it kept.
  fn query_part(
    &self,
    session: &UploadSession,
    total: Option<u64>,
  ) -> Result<PartOutcome, ProviderError> {
    let range = match total {
      Some(total) => format!("bytes */{total}"),
      None => "bytes */*".to_owned(),
    };
    let response = self.send(|http| {
      http
        .put(&session.0)
        .header(CONTENT_RANGE, range.clone())
        .header(CONTENT_LENGTH, 0)
    })?;
    part_outcome(response)
  }
}

impl CloudWriter for DriveProvider {
  fn create_folder(&self, parent: &RemoteId, name: &str) -> Result<RemoteEntry, ProviderError> {
    let body = json!({
      "name": name,
      "mimeType": FOLDER_MIME_TYPE,
      "parents": [parent.as_str()],
    });
    let response = self.send_json(
      reqwest::Method::POST,
      &self.url("files"),
      &[("fields", FILE_FIELDS)],
      &body,
    )?;
    read_entry(response)
  }

  fn start_upload(
    &self,
    target: &UploadTarget,
    modified_unix: Option<i64>,
  ) -> Result<UploadSession, ProviderError> {
    let mut metadata = Map::new();
    if let Some(time) = modified_unix.and_then(rfc3339) {
      metadata.insert("modifiedTime".to_owned(), Value::String(time));
    }
    let query = [("uploadType", "resumable"), ("fields", FILE_FIELDS)];
    let response = match target {
      UploadTarget::New { parent, name } => {
        metadata.insert("name".to_owned(), Value::String(name.clone()));
        metadata.insert("parents".to_owned(), json!([parent.as_str()]));
        self.send_json(
          reqwest::Method::POST,
          &self.upload_url("files"),
          &query,
          &Value::Object(metadata),
        )?
      }
      UploadTarget::Replace { id } => self.send_json(
        reqwest::Method::PATCH,
        &self.upload_url(&format!("files/{}", id.as_str())),
        &query,
        &Value::Object(metadata),
      )?,
    };
    response
      .headers()
      .get(LOCATION)
      .and_then(|value| value.to_str().ok())
      .map(|location| UploadSession(location.to_owned()))
      .ok_or_else(|| ProviderError::Protocol("the upload session has no address".to_owned()))
  }

  fn upload_part(
    &self,
    session: &UploadSession,
    offset: u64,
    data: &[u8],
    total: Option<u64>,
  ) -> Result<Option<RemoteEntry>, ProviderError> {
    let end = offset + data.len() as u64;
    let mut sent_from = offset;
    let mut backoff = FIRST_PART_BACKOFF;
    for attempt in 1..=MAXIMUM_PART_ATTEMPTS {
      let skip = usize::try_from(sent_from - offset).unwrap_or(usize::MAX);
      let outcome = match self.put_part(session, sent_from, &data[skip..], total) {
        Ok(outcome) => outcome,
        Err(error) if attempt < MAXIMUM_PART_ATTEMPTS && is_resumable(&error) => {
          log::debug!("upload part failed ({error}); asking the session");
          std::thread::sleep(backoff);
          backoff *= 2;
          self.query_part(session, total)?
        }
        Err(error) => return Err(error),
      };
      match outcome {
        PartOutcome::Finished(entry) => return Ok(Some(entry)),
        PartOutcome::Incomplete { received } if received >= end && total.is_none() => {
          return Ok(None);
        }
        // The session kept only part of the data: send the rest.
        PartOutcome::Incomplete { received } if (offset..end).contains(&received) => {
          sent_from = received;
        }
        PartOutcome::Incomplete { received } if received < offset => {
          return Err(ProviderError::Protocol(format!(
            "the upload session lost data: it has {received} bytes, {offset} were sent"
          )));
        }
        PartOutcome::Incomplete { .. } => {
          return Err(ProviderError::Protocol(
            "the upload session did not finish the file".to_owned(),
          ));
        }
      }
    }
    Err(ProviderError::Network(
      "the upload part did not arrive".to_owned(),
    ))
  }

  fn cancel_upload(&self, session: &UploadSession) {
    // Google drops unfinished sessions after a week; deleting is a courtesy.
    if let Err(error) = self.send_with(Retry::AuthorizationOnly, |http| http.delete(&session.0)) {
      log::debug!("cannot cancel the upload session: {error}");
    }
  }

  fn update(&self, id: &RemoteId, change: &MetadataChange) -> Result<RemoteEntry, ProviderError> {
    let mut metadata = Map::new();
    if let Some(name) = &change.name {
      metadata.insert("name".to_owned(), Value::String(name.clone()));
    }
    if let Some(time) = change.modified_unix.and_then(rfc3339) {
      metadata.insert("modifiedTime".to_owned(), Value::String(time));
    }
    let mut query = vec![("fields", FILE_FIELDS)];
    if let Some((from, to)) = &change.parent {
      query.push(("removeParents", from.as_str()));
      query.push(("addParents", to.as_str()));
    }
    let response = self.send_json(
      reqwest::Method::PATCH,
      &self.url(&format!("files/{}", id.as_str())),
      &query,
      &Value::Object(metadata),
    )?;
    read_entry(response)
  }

  fn trash(&self, id: &RemoteId) -> Result<(), ProviderError> {
    self.send_json(
      reqwest::Method::PATCH,
      &self.url(&format!("files/{}", id.as_str())),
      &[("fields", "id")],
      &json!({ "trashed": true }),
    )?;
    Ok(())
  }

  fn quota(&self) -> Result<StorageQuota, ProviderError> {
    let about: About = self.get_json("about", &[("fields", "storageQuota(limit,usage)")])?;
    let number = |value: Option<String>| value.and_then(|value| value.parse::<u64>().ok());
    Ok(StorageQuota {
      used: number(about.storage_quota.usage).unwrap_or(0),
      limit: number(about.storage_quota.limit),
    })
  }
}

/// `bytes 0-99/*`, `bytes 100-149/150`, or `bytes */0` for an empty last part.
fn content_range(offset: u64, length: u64, total: Option<u64>) -> String {
  let total = total.map_or_else(|| "*".to_owned(), |total| total.to_string());
  if length == 0 {
    format!("bytes */{total}")
  } else {
    format!("bytes {offset}-{}/{total}", offset + length - 1)
  }
}

/// Failures after which the session may still hold part of the data.
fn is_resumable(error: &ProviderError) -> bool {
  matches!(
    error,
    ProviderError::Network(_) | ProviderError::RateLimited | ProviderError::Protocol(_)
  )
}

fn part_outcome(response: Response) -> Result<PartOutcome, ProviderError> {
  if response.status() == StatusCode::PERMANENT_REDIRECT {
    // "Range: bytes=0-41" means bytes 0 to 41 arrived; no header means none.
    let received = response
      .headers()
      .get(reqwest::header::RANGE)
      .and_then(|value| value.to_str().ok())
      .and_then(|range| range.strip_prefix("bytes=0-"))
      .and_then(|last| last.parse::<u64>().ok())
      .map_or(0, |last| last + 1);
    return Ok(PartOutcome::Incomplete { received });
  }
  read_entry(response).map(PartOutcome::Finished)
}

fn read_entry(response: Response) -> Result<RemoteEntry, ProviderError> {
  let body = response.bytes().map_err(network_error)?;
  let file: DriveFile = serde_json::from_slice(&body)
    .map_err(|error| ProviderError::Protocol(format!("file answer: {error}")))?;
  to_entry(file)
    .ok_or_else(|| ProviderError::Protocol("the changed file cannot be shown".to_owned()))
}

fn rfc3339(unix_seconds: i64) -> Option<String> {
  DateTime::from_timestamp(unix_seconds, 0)
    .map(|time| time.to_rfc3339_opts(SecondsFormat::Secs, true))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn content_ranges_follow_the_resumable_protocol() {
    assert_eq!(content_range(0, 100, None), "bytes 0-99/*");
    assert_eq!(content_range(100, 50, Some(150)), "bytes 100-149/150");
    assert_eq!(content_range(0, 0, Some(0)), "bytes */0");
    assert_eq!(content_range(512, 0, Some(512)), "bytes */512");
  }

  #[test]
  fn modification_times_are_utc_rfc3339() {
    assert_eq!(
      rfc3339(1_714_557_600).as_deref(),
      Some("2024-05-01T10:00:00Z")
    );
  }
}
