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

/// One "label: value" line of the status panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusRow {
  pub icon: &'static str,
  pub label: String,
  pub value: String,
  pub tone: Tone,
}

/// The whole status panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusView {
  /// One sentence that sums up the state, shown in the header.
  pub headline: String,
  pub rows: Vec<StatusRow>,
  /// The problem to explain, if any.
  pub problem: Option<String>,
}

impl StatusView {
  pub fn new(status: &Status, texts: &Texts) -> Self {
    Self {
      headline: headline(status, texts),
      rows: rows(status, texts),
      problem: problem_text(status, texts),
    }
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

fn rows(status: &Status, texts: &Texts) -> Vec<StatusRow> {
  let account = match status.account {
    AccountState::NotConfigured => (texts.tr("account.not_configured"), Tone::Warning),
    AccountState::SignedOut => (texts.tr("account.signed_out"), Tone::Normal),
    AccountState::SigningIn => (texts.tr("account.signing_in"), Tone::Normal),
    AccountState::SignedIn => (status.account_name.clone(), Tone::Good),
  };
  let mount = match status.mount {
    MountState::Mounted => (status.mount_path.clone(), Tone::Good),
    MountState::Mounting => (texts.tr("mount.mounting"), Tone::Normal),
    MountState::Unmounted => (
      texts.tr_args("mount.unmounted", [("path", status.mount_path.clone())]),
      Tone::Normal,
    ),
  };
  let sync = match status.sync {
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
  let cache = texts.tr_args(
    "cache.usage",
    [
      ("used", format_bytes(status.cache_used_bytes)),
      ("limit", format_bytes(status.cache_limit_bytes)),
    ],
  );

  let mut rows = vec![StatusRow {
    icon: "avatar-default-symbolic",
    label: texts.tr("row.account"),
    value: account.0,
    tone: account.1,
  }];
  if status.account == AccountState::SignedIn {
    rows.push(StatusRow {
      icon: "folder-remote-symbolic",
      label: texts.tr("row.folder"),
      value: mount.0,
      tone: mount.1,
    });
    let access = match status.access {
      Access::ReadWrite => (texts.tr("access.read_write"), Tone::Normal),
      Access::ReadOnly => (texts.tr("access.read_only"), Tone::Normal),
      Access::NeedsSignIn => (texts.tr("access.needs_sign_in"), Tone::Warning),
    };
    rows.push(StatusRow {
      icon: "document-edit-symbolic",
      label: texts.tr("row.access"),
      value: access.0,
      tone: access.1,
    });
    rows.push(StatusRow {
      icon: "document-open-recent-symbolic",
      label: texts.tr("row.sync"),
      value: sync.0,
      tone: sync.1,
    });
  }
  rows.push(StatusRow {
    icon: "drive-harddisk-symbolic",
    label: texts.tr("row.cache"),
    value: cache,
    tone: Tone::Normal,
  });
  rows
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
