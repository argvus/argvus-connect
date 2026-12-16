//! The status as translated text, ready for any interface to draw.

use crate::format::{format_bytes, format_timestamp};
use argvus_connect_core::texts::Texts;
use argvus_connect_ipc::{Access, AccountState, MountState, Problem, Status, SyncState};

/// How a row should be emphasized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
  Normal,
  Good,
  Warning,
  Error,
}

/// What a status row describes; each interface picks its own icon for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
  Account,
  Folder,
  Access,
  Updates,
  Cache,
}

impl RowKind {
  /// Freedesktop icon name of the row.
  pub fn icon(self) -> &'static str {
    match self {
      Self::Account => "avatar-default-symbolic",
      Self::Folder => "folder-remote-symbolic",
      Self::Access => "document-edit-symbolic",
      Self::Updates => "document-open-recent-symbolic",
      Self::Cache => "drive-harddisk-symbolic",
    }
  }
}

/// One labelled value of the status panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusRow {
  pub kind: RowKind,
  pub label: String,
  pub value: String,
  /// A second line that explains the value, such as what to do about it.
  pub detail: Option<String>,
  pub tone: Tone,
}

/// The whole status panel, in the sections the interfaces show.
#[derive(Debug, Clone, PartialEq)]
pub struct StatusView {
  /// One sentence that sums up the state, shown in the header.
  pub headline: String,
  /// The account, its folder and what it may change.
  pub connection: Vec<StatusRow>,
  /// The updates from Google Drive and the cache.
  pub activity: Vec<StatusRow>,
  /// Share of the cache limit in use, from 0 to 1.
  pub cache_fraction: f64,
  /// The problem to explain, if any.
  pub problem: Option<String>,
}

impl StatusView {
  pub fn new(status: &Status, texts: &Texts) -> Self {
    Self {
      headline: headline(status, texts),
      connection: connection_rows(status, texts),
      activity: activity_rows(status, texts),
      cache_fraction: cache_fraction(status),
      problem: problem_text(status, texts),
    }
  }

  /// Every row, section after section.
  pub fn rows(&self) -> impl Iterator<Item = &StatusRow> {
    self.connection.iter().chain(&self.activity)
  }
}

fn headline(status: &Status, texts: &Texts) -> String {
  match (status.account, status.mount) {
    (AccountState::NotConfigured, _) => texts.tr("headline.not_configured"),
    (AccountState::SignedOut, _) => texts.tr("headline.signed_out"),
    (AccountState::SigningIn, _) => texts.tr("headline.signing_in"),
    (AccountState::SignedIn, MountState::Mounted) => texts.tr("headline.mounted"),
    (AccountState::SignedIn, MountState::Mounting) => texts.tr("headline.mounting"),
    (AccountState::SignedIn, MountState::Unmounted) => texts.tr("headline.unmounted"),
  }
}

fn row(kind: RowKind, label: String, (value, tone): (String, Tone)) -> StatusRow {
  StatusRow {
    kind,
    label,
    value,
    detail: None,
    tone,
  }
}

fn connection_rows(status: &Status, texts: &Texts) -> Vec<StatusRow> {
  let account = match status.account {
    AccountState::NotConfigured => (texts.tr("account.not_configured"), Tone::Warning),
    AccountState::SignedOut => (texts.tr("account.signed_out"), Tone::Normal),
    AccountState::SigningIn => (texts.tr("account.signing_in"), Tone::Normal),
    AccountState::SignedIn => (status.account_name.clone(), Tone::Good),
  };
  let mut rows = vec![row(RowKind::Account, texts.tr("row.account"), account)];
  if status.account != AccountState::SignedIn {
    return rows;
  }
  let folder = match status.mount {
    MountState::Mounted => (status.mount_path.clone(), Tone::Good),
    MountState::Mounting => (texts.tr("mount.mounting"), Tone::Normal),
    MountState::Unmounted => (
      texts.tr_args("mount.unmounted", [("path", status.mount_path.clone())]),
      Tone::Normal,
    ),
  };
  rows.push(row(RowKind::Folder, texts.tr("row.folder"), folder));
  let mut access = match status.access {
    Access::ReadWrite => row(
      RowKind::Access,
      texts.tr("row.access"),
      (texts.tr("access.read_write"), Tone::Normal),
    ),
    Access::ReadOnly | Access::NeedsSignIn => row(
      RowKind::Access,
      texts.tr("row.access"),
      (texts.tr("access.read_only"), Tone::Normal),
    ),
  };
  if status.access == Access::NeedsSignIn {
    access.tone = Tone::Warning;
    access.detail = Some(texts.tr("access.sign_in_again"));
  }
  rows.push(access);
  rows
}

fn activity_rows(status: &Status, texts: &Texts) -> Vec<StatusRow> {
  let mut rows = Vec::new();
  if status.account == AccountState::SignedIn {
    let updates = match status.sync {
      SyncState::Syncing => (texts.tr("sync.syncing"), Tone::Normal),
      SyncState::Failed => (texts.tr("sync.failed"), Tone::Error),
      SyncState::Idle if status.last_sync_unix > 0 => (
        texts.tr_args(
          "sync.idle",
          [
            ("time", format_timestamp(status.last_sync_unix)),
            ("count", status.entries.to_string()),
          ],
        ),
        Tone::Normal,
      ),
      SyncState::Idle => (texts.tr("sync.never"), Tone::Normal),
    };
    rows.push(row(RowKind::Updates, texts.tr("row.sync"), updates));
  }
  let cache = texts.tr_args(
    "cache.usage",
    [
      ("used", format_bytes(status.cache_used_bytes)),
      ("limit", format_bytes(status.cache_limit_bytes)),
    ],
  );
  rows.push(row(
    RowKind::Cache,
    texts.tr("row.cache"),
    (cache, Tone::Normal),
  ));
  rows
}

#[allow(clippy::cast_precision_loss)] // A gauge needs no byte precision.
fn cache_fraction(status: &Status) -> f64 {
  if status.cache_limit_bytes == 0 {
    return 0.0;
  }
  (status.cache_used_bytes as f64 / status.cache_limit_bytes as f64).clamp(0.0, 1.0)
}

/// The translated explanation of the status problem, `None` without one.
pub fn problem_text(status: &Status, texts: &Texts) -> Option<String> {
  let key = match status.problem {
    Problem::None => return None,
    Problem::Configuration => "problem.configuration",
    Problem::SecretServiceUnavailable => "problem.secret_service_unavailable",
    Problem::KeyringLocked => "problem.keyring_locked",
    Problem::AuthorizationRevoked => "problem.authorization_revoked",
    Problem::LoginDenied => "problem.login_denied",
    Problem::LoginTimedOut => "problem.login_timed_out",
    Problem::Network => "problem.network",
    Problem::Provider => "problem.provider",
    Problem::MountFailed => "problem.mount_failed",
    Problem::MountBusy => "problem.mount_busy",
    Problem::Cache => "problem.cache",
    Problem::ChangeFailed => "problem.change_failed",
  };
  Some(texts.tr_args(key, [("detail", status.problem_detail.clone())]))
}

#[cfg(test)]
mod tests {
  use super::*;

  fn signed_in(access: Access) -> Status {
    Status {
      account: AccountState::SignedIn,
      account_name: "user@example.com".to_owned(),
      login_url: String::new(),
      mount: MountState::Mounted,
      mount_path: "/home/user/Google Drive".to_owned(),
      access,
      sync: SyncState::Idle,
      last_sync_unix: 0,
      entries: 0,
      cache_used_bytes: 512,
      cache_limit_bytes: 2048,
      problem: Problem::None,
      problem_detail: String::new(),
    }
  }

  #[test]
  fn sections_hold_the_connection_and_the_activity() {
    let texts = Texts::load();
    let view = StatusView::new(&signed_in(Access::ReadWrite), &texts);
    let kinds = |rows: &[StatusRow]| rows.iter().map(|row| row.kind).collect::<Vec<_>>();
    assert_eq!(
      kinds(&view.connection),
      [RowKind::Account, RowKind::Folder, RowKind::Access]
    );
    assert_eq!(kinds(&view.activity), [RowKind::Updates, RowKind::Cache]);
    assert!((view.cache_fraction - 0.25).abs() < f64::EPSILON);
  }

  #[test]
  fn a_read_only_sign_in_explains_what_to_do() {
    let texts = Texts::load();
    let view = StatusView::new(&signed_in(Access::NeedsSignIn), &texts);
    let access = &view.connection[2];
    assert_eq!(access.value, texts.tr("access.read_only"));
    assert_eq!(access.detail, Some(texts.tr("access.sign_in_again")));
    assert_eq!(access.tone, Tone::Warning);
  }
}
