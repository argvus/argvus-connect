//! Sign-in and Drive calls against a local fake of the Google endpoints.
//!
//! Nothing here reaches the network: the server listens on 127.0.0.1 and
//! answers the few requests ARGVUS Connect sends, the way Google documents them.

use argvus_connect_core::config::GoogleClient;
use argvus_connect_core::model::{Change, EntryKind, RemoteId};
use argvus_connect_core::provider::{
  CloudProvider, CloudWriter, MetadataChange, ProviderError, StorageQuota, UPLOAD_PART_ALIGNMENT,
  UploadTarget,
};
use argvus_connect_google::oauth::{CallbackPage, LoginError, PendingLogin, exchange_code};
use argvus_connect_google::{Credentials, DriveProvider, Endpoints, http_client};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const HELLO: &[u8] = b"hello from the fake drive";

struct Request {
  method: String,
  path: String,
  query: HashMap<String, String>,
  headers: HashMap<String, String>,
  form: HashMap<String, String>,
  body: Vec<u8>,
}

fn decode(component: &str) -> String {
  let bytes = component.replace('+', " ");
  let bytes = bytes.as_bytes();
  let mut decoded = Vec::new();
  let mut index = 0;
  while index < bytes.len() {
    if bytes[index] == b'%' && index + 2 < bytes.len() {
      let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).expect("hex");
      decoded.push(u8::from_str_radix(hex, 16).expect("hex digit"));
      index += 3;
    } else {
      decoded.push(bytes[index]);
      index += 1;
    }
  }
  String::from_utf8(decoded).expect("utf-8")
}

fn pairs(text: &str) -> HashMap<String, String> {
  text
    .split('&')
    .filter(|pair| !pair.is_empty())
    .map(|pair| {
      let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
      (decode(key), decode(value))
    })
    .collect()
}

fn read_request(stream: &TcpStream) -> Option<Request> {
  let mut reader = BufReader::new(stream);
  let mut line = String::new();
  reader.read_line(&mut line).ok()?;
  let mut parts = line.split_whitespace();
  let method = parts.next()?.to_owned();
  let target = parts.next()?.to_owned();
  let mut headers = HashMap::new();
  loop {
    let mut header = String::new();
    reader.read_line(&mut header).ok()?;
    let header = header.trim_end();
    if header.is_empty() {
      break;
    }
    if let Some((name, value)) = header.split_once(':') {
      headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_owned());
    }
  }
  let length: usize = headers
    .get("content-length")
    .and_then(|value| value.parse().ok())
    .unwrap_or(0);
  let mut body = vec![0; length];
  reader.read_exact(&mut body).ok()?;
  let (path, query) = target.split_once('?').unwrap_or((&target, ""));
  Some(Request {
    method,
    path: path.to_owned(),
    query: pairs(query),
    headers,
    form: pairs(&String::from_utf8_lossy(&body)),
    body,
  })
}

fn respond(mut stream: TcpStream, status: &str, extra_headers: &str, body: &[u8]) {
  let head = format!(
    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n{extra_headers}\r\n",
    body.len()
  );
  let _ = stream.write_all(head.as_bytes());
  let _ = stream.write_all(body);
}

/// Requests seen by the server, for assertions.
type Log = Arc<Mutex<Vec<String>>>;

/// The upload session the fake server holds.
#[derive(Default)]
struct FakeUpload {
  name: String,
  parent: String,
  received: Vec<u8>,
  /// Parts answered so far; the second one keeps only half of its bytes and
  /// the third fails, so the client has to ask the session and resume.
  parts: usize,
}

/// Answers the write calls: folders, resumable uploads, metadata, trash and quota.
/// Returns `false` for requests it does not handle.
fn serve_write(
  stream: &TcpStream,
  request: &Request,
  base: &str,
  upload: &mut Option<FakeUpload>,
) -> bool {
  let json = |status: &str, body: String| {
    respond(
      stream.try_clone().expect("stream"),
      status,
      "Content-Type: application/json\r\n",
      body.as_bytes(),
    );
  };
  let metadata: serde_json::Value = serde_json::from_slice(&request.body).unwrap_or_default();
  match (request.method.as_str(), request.path.as_str()) {
    ("POST", "/upload/files") => {
      assert_eq!(request.query["uploadType"], "resumable");
      *upload = Some(FakeUpload {
        name: metadata["name"].as_str().expect("name").to_owned(),
        parent: metadata["parents"][0].as_str().expect("parent").to_owned(),
        ..FakeUpload::default()
      });
      respond(
        stream.try_clone().expect("stream"),
        "200 OK",
        &format!("Location: {base}/session/1\r\n"),
        b"",
      );
    }
    ("PUT", "/session/1") => {
      let session = upload.as_mut().expect("an open session");
      let range = request.headers["content-range"].clone();
      let (span, total) = range
        .strip_prefix("bytes ")
        .and_then(|range| range.split_once('/'))
        .expect("content range");
      if span != "*" {
        let start: usize = span
          .split_once('-')
          .expect("span")
          .0
          .parse()
          .expect("start");
        assert_eq!(start, session.received.len(), "parts arrive in order");
        session.parts += 1;
        match session.parts {
          2 => {
            let half = request.body.len() / 2;
            session.received.extend_from_slice(&request.body[..half]);
          }
          3 => {
            json("503 Service Unavailable", "{}".to_owned());
            return true;
          }
          _ => session.received.extend_from_slice(&request.body),
        }
      }
      let complete = total.parse::<usize>().ok() == Some(session.received.len());
      if complete {
        json(
          "200 OK",
          format!(
            r#"{{"id":"new-file","name":"{}","mimeType":"application/octet-stream","parents":["{}"],
                "size":"{}","md5Checksum":"m{}"}}"#,
            session.name,
            session.parent,
            session.received.len(),
            session
              .received
              .iter()
              .map(|byte| u64::from(*byte))
              .sum::<u64>()
          ),
        );
      } else {
        let range = match session.received.len() {
          0 => String::new(),
          length => format!("Range: bytes=0-{}\r\n", length - 1),
        };
        respond(
          stream.try_clone().expect("stream"),
          "308 Resume Incomplete",
          &range,
          b"",
        );
      }
    }
    ("POST", "/drive/files") => json(
      "200 OK",
      format!(
        r#"{{"id":"new-folder","name":"{}","mimeType":"{}","parents":["{}"]}}"#,
        metadata["name"].as_str().expect("name"),
        metadata["mimeType"].as_str().expect("mime type"),
        metadata["parents"][0].as_str().expect("parent"),
      ),
    ),
    ("PATCH", "/drive/files/hello") if metadata["trashed"] == true => {
      json("200 OK", r#"{"id":"hello"}"#.to_owned());
    }
    ("PATCH", "/drive/files/hello") => {
      let parent = request
        .query
        .get("addParents")
        .cloned()
        .unwrap_or_else(|| "docs".to_owned());
      assert_eq!(
        request.query.get("removeParents").map(String::as_str),
        Some("docs")
      );
      json(
        "200 OK",
        format!(
          r#"{{"id":"hello","name":"{}","mimeType":"text/plain","parents":["{parent}"],
              "size":"25","md5Checksum":"h1","modifiedTime":"{}"}}"#,
          metadata["name"].as_str().unwrap_or("hello.txt"),
          metadata["modifiedTime"]
            .as_str()
            .unwrap_or("2024-01-01T00:00:00Z"),
        ),
      );
    }
    ("GET", "/drive/about") if request.query["fields"].starts_with("storageQuota") => json(
      "200 OK",
      r#"{"storageQuota":{"limit":"16106127360","usage":"1073741824"}}"#.to_owned(),
    ),
    _ => return false,
  }
  true
}

fn serve(listener: TcpListener, log: Log) {
  let base = format!("http://{}", listener.local_addr().expect("address"));
  let mut upload = None;
  for stream in listener.incoming() {
    let Ok(stream) = stream else { continue };
    let Some(request) = read_request(&stream) else {
      continue;
    };
    let authorization = request
      .headers
      .get("authorization")
      .cloned()
      .unwrap_or_default();
    log.lock().expect("log").push(format!(
      "{} {} {authorization}",
      request.method, request.path
    ));
    let json = |stream, body: &str| {
      respond(
        stream,
        "200 OK",
        "Content-Type: application/json\r\n",
        body.as_bytes(),
      )
    };

    if request.method == "POST" && request.path == "/token" {
      let form = &request.form;
      match form.get("grant_type").map(String::as_str) {
        Some("authorization_code")
          if form.get("code").map(String::as_str) == Some("good-code")
            && form
              .get("code_verifier")
              .is_some_and(|verifier| verifier.len() >= 43) =>
        {
          json(
            stream,
            r#"{"access_token":"at1","expires_in":3600,"refresh_token":"rt1",
                "scope":"https://www.googleapis.com/auth/drive"}"#,
          );
        }
        Some("refresh_token") if form.get("refresh_token").map(String::as_str) == Some("rt1") => {
          json(stream, r#"{"access_token":"at2","expires_in":3600}"#);
        }
        _ => respond(
          stream,
          "400 Bad Request",
          "",
          br#"{"error":"invalid_grant"}"#,
        ),
      }
      continue;
    }

    if !(authorization == "Bearer at1" || authorization == "Bearer at2") {
      respond(stream, "401 Unauthorized", "", b"{}");
      continue;
    }
    if serve_write(&stream, &request, &base, &mut upload) {
      continue;
    }
    match (
      request.path.as_str(),
      request.query.get("pageToken").map(String::as_str),
    ) {
      ("/drive/about", _) => json(stream, r#"{"user":{"emailAddress":"user@example.com"}}"#),
      ("/drive/files/root", _) => json(stream, r#"{"id":"root"}"#),
      ("/drive/files", None) => json(
        stream,
        r#"{"nextPageToken":"page-2","files":[
            {"id":"docs","name":"Documents","mimeType":"application/vnd.google-apps.folder","parents":["root"]}]}"#,
      ),
      ("/drive/files", Some("page-2")) => json(
        stream,
        r#"{"files":[
            {"id":"hello","name":"hello.txt","mimeType":"text/plain","parents":["docs"],"size":"25","md5Checksum":"h1"},
            {"id":"gone","name":"old.txt","mimeType":"text/plain","parents":["root"],"trashed":true}]}"#,
      ),
      ("/drive/changes/startPageToken", _) => json(stream, r#"{"startPageToken":"10"}"#),
      ("/drive/changes", Some("10")) => json(
        stream,
        r#"{"nextPageToken":"11","changes":[
            {"fileId":"hello","removed":false,"file":{"id":"hello","name":"renamed.txt","mimeType":"text/plain","parents":["docs"],"size":"25","md5Checksum":"h2"}}]}"#,
      ),
      ("/drive/changes", Some("11")) => json(
        stream,
        r#"{"newStartPageToken":"12","changes":[{"fileId":"docs","removed":true}]}"#,
      ),
      ("/drive/files/hello", _)
        if request.query.get("alt").map(String::as_str) == Some("media") =>
      {
        let range = request.headers.get("range").cloned().unwrap_or_default();
        let (start, end) = range
          .strip_prefix("bytes=")
          .and_then(|range| range.split_once('-'))
          .map(|(start, end)| {
            (
              start.parse::<usize>().expect("start"),
              end.parse::<usize>().expect("end"),
            )
          })
          .expect("range header");
        let end = end.min(HELLO.len() - 1);
        respond(stream, "206 Partial Content", "", &HELLO[start..=end]);
      }
      _ => respond(
        stream,
        "404 Not Found",
        "",
        br#"{"error":{"message":"not found"}}"#,
      ),
    }
  }
}

fn start_server() -> (Endpoints, Log) {
  let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
  let base = format!("http://{}", listener.local_addr().expect("address"));
  let log = Log::default();
  let server_log = Arc::clone(&log);
  thread::spawn(move || serve(listener, server_log));
  (
    Endpoints {
      authorization: format!("{base}/auth"),
      token: format!("{base}/token"),
      drive: format!("{base}/drive"),
      upload: format!("{base}/upload"),
    },
    log,
  )
}

fn client() -> GoogleClient {
  GoogleClient {
    client_id: "client.apps.googleusercontent.com".to_owned(),
    client_secret: "client-secret".to_owned(),
  }
}

fn page() -> CallbackPage {
  CallbackPage {
    success_title: "Signed in".to_owned(),
    success_message: "Close this tab.".to_owned(),
    failure_title: "Failed".to_owned(),
    failure_message: "Try again.".to_owned(),
  }
}

/// Plays the browser: follows the consent URL's redirect with `code`.
fn redirect_browser(authorization_url: &str, code: &str, state_override: Option<&str>) -> String {
  let url = reqwest::Url::parse(authorization_url).expect("authorization url");
  let query: HashMap<_, _> = url.query_pairs().into_owned().collect();
  let redirect = reqwest::Url::parse(&query["redirect_uri"]).expect("redirect");
  let state = state_override.unwrap_or(&query["state"]);
  let address = format!("127.0.0.1:{}", redirect.port().expect("port"));
  let mut stream = TcpStream::connect(address).expect("connect to the loopback listener");
  write!(
    stream,
    "GET /?state={state}&code={code}&scope=x HTTP/1.1\r\nHost: localhost\r\n\r\n"
  )
  .expect("send redirect");
  let mut response = String::new();
  stream.read_to_string(&mut response).expect("read page");
  response
}

#[test]
fn signs_in_lists_follows_changes_and_reads_ranges() {
  let (endpoints, log) = start_server();
  let http = http_client().expect("client");

  let login = PendingLogin::start(&client(), &endpoints).expect("start login");
  let url = login.authorization_url().to_owned();
  assert!(url.starts_with(&endpoints.authorization));
  let waiter = thread::spawn(move || login.wait_for_code(Duration::from_secs(10), &page()));
  let browser_page = redirect_browser(&url, "good-code", None);
  assert!(browser_page.contains("Signed in"));
  let code = waiter.join().expect("join").expect("authorization code");
  let grant = exchange_code(&http, &endpoints, &client(), code).expect("exchange");
  assert_eq!(grant.refresh_token, "rt1");
  assert!(grant.writable, "the drive scope was granted");

  // A stale access token forces one refresh with the stored refresh token.
  let provider = DriveProvider::new(
    http,
    endpoints,
    Credentials {
      client: client(),
      refresh_token: grant.refresh_token,
    },
  )
  .with_access_token("stale".to_owned(), Duration::from_secs(3600));

  assert_eq!(
    provider.account_name().expect("account"),
    "user@example.com"
  );
  assert!(
    log
      .lock()
      .expect("log")
      .iter()
      .any(|line| line.starts_with("POST /token")),
    "the stale token was refreshed"
  );
  assert_eq!(provider.root_id().expect("root"), RemoteId::from("root"));

  let entries = provider.list_all().expect("listing");
  let names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
  assert_eq!(
    names,
    ["Documents", "hello.txt"],
    "both pages, trash skipped"
  );

  let token = provider.start_change_token().expect("start token");
  let batch = provider.changes_since(&token).expect("changes");
  assert_eq!(batch.next_token, "12");
  assert!(matches!(&batch.changes[0], Change::Upsert(entry)
    if entry.name == "renamed.txt" && entry.kind == EntryKind::File { size: 25, revision: "h2".to_owned() }));
  assert_eq!(batch.changes[1], Change::Removed(RemoteId::from("docs")));

  let part = provider
    .read_range(&RemoteId::from("hello"), 6, 4)
    .expect("range");
  assert_eq!(part, b"from");
  assert!(matches!(
    provider.read_range(&RemoteId::from("missing"), 0, 4),
    Err(ProviderError::NotFound(_))
  ));
}

#[test]
fn creates_uploads_moves_and_trashes() {
  let (endpoints, _) = start_server();
  let provider = DriveProvider::new(
    http_client().expect("client"),
    endpoints,
    Credentials {
      client: client(),
      refresh_token: "rt1".to_owned(),
    },
  )
  .with_access_token("at1".to_owned(), Duration::from_secs(3600));

  let folder = provider
    .create_folder(&RemoteId::from("root"), "Projects")
    .expect("folder");
  assert_eq!(folder.kind, EntryKind::Folder);
  assert_eq!(folder.parent, Some(RemoteId::from("root")));

  let part = UPLOAD_PART_ALIGNMENT as usize;
  let content: Vec<u8> = (0..2 * part + 100)
    .map(|index| (index % 251) as u8)
    .collect();
  let session = provider
    .start_upload(
      &UploadTarget::New {
        parent: RemoteId::from("new-folder"),
        name: "data.bin".to_owned(),
      },
      Some(1_714_557_600),
    )
    .expect("session");
  assert!(
    provider
      .upload_part(&session, 0, &content[..part], None)
      .expect("first part")
      .is_none()
  );
  // The fake keeps half of this part, then fails once: the client resumes.
  assert!(
    provider
      .upload_part(&session, part as u64, &content[part..2 * part], None)
      .expect("second part")
      .is_none()
  );
  let total = content.len() as u64;
  let file = provider
    .upload_part(&session, 2 * part as u64, &content[2 * part..], Some(total))
    .expect("last part")
    .expect("finished file");
  let checksum: u64 = content.iter().map(|byte| u64::from(*byte)).sum();
  assert_eq!(
    file.kind,
    EntryKind::File {
      size: total,
      revision: format!("m{checksum}"),
    },
    "every byte arrived once, in order"
  );
  assert_eq!(file.name, "data.bin");

  let moved = provider
    .update(
      &RemoteId::from("hello"),
      &MetadataChange {
        name: Some("moved.txt".to_owned()),
        parent: Some((RemoteId::from("docs"), RemoteId::from("new-folder"))),
        modified_unix: Some(1_714_557_600),
      },
    )
    .expect("move");
  assert_eq!(moved.name, "moved.txt");
  assert_eq!(moved.parent, Some(RemoteId::from("new-folder")));
  assert_eq!(moved.modified_unix, 1_714_557_600);

  provider.trash(&RemoteId::from("hello")).expect("trash");
  assert_eq!(
    provider.quota().expect("quota"),
    StorageQuota {
      used: 1_073_741_824,
      limit: Some(16_106_127_360),
    }
  );
}

#[test]
fn rejects_a_redirect_with_another_state() {
  let (endpoints, _) = start_server();
  let login = PendingLogin::start(&client(), &endpoints).expect("start login");
  let url = login.authorization_url().to_owned();
  let waiter = thread::spawn(move || login.wait_for_code(Duration::from_secs(10), &page()));
  let browser_page = redirect_browser(&url, "good-code", Some("forged"));
  assert!(browser_page.contains("Failed"));
  assert!(matches!(
    waiter.join().expect("join"),
    Err(LoginError::StateMismatch)
  ));
}

#[test]
fn revoked_refresh_token_is_unauthorized() {
  let (endpoints, _) = start_server();
  let provider = DriveProvider::new(
    http_client().expect("client"),
    endpoints,
    Credentials {
      client: client(),
      refresh_token: "revoked".to_owned(),
    },
  );
  assert_eq!(provider.root_id(), Err(ProviderError::Unauthorized));
}

#[test]
fn waiting_login_can_be_cancelled_and_times_out() {
  let (endpoints, _) = start_server();
  let login = PendingLogin::start(&client(), &endpoints).expect("start login");
  let cancel = login.cancellation();
  let waiter = thread::spawn(move || login.wait_for_code(Duration::from_secs(30), &page()));
  cancel.store(true, std::sync::atomic::Ordering::SeqCst);
  assert!(matches!(
    waiter.join().expect("join"),
    Err(LoginError::Cancelled)
  ));

  let login = PendingLogin::start(&client(), &endpoints).expect("start login");
  assert!(matches!(
    login.wait_for_code(Duration::from_millis(200), &page()),
    Err(LoginError::TimedOut)
  ));
}
