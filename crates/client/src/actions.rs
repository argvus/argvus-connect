//! What the user can do, and when.

use crate::worker::ClientRequest;
use argvus_connect_ipc::{Access, AccountState, MountState, Status};

/// What running an action means for an interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
  /// Send this request to the daemon.
  Request(ClientRequest),
  /// Show the client ID form.
  Configure,
  /// Open this sign-in URL in the browser.
  OpenUrl(String),
  /// Open this folder in the file manager.
  OpenFolder(String),
}

/// Every action an interface can offer. The order of [`available_actions`] is
/// the order shown on screen: the most likely next step first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
  Configure,
  SignIn,
  OpenSignInPage,
  CancelSignIn,
  OpenFolder,
  Mount,
  Unmount,
  SyncNow,
  ClearCache,
  EnableAutostart,
  DisableAutostart,
  SignOut,
}

impl Action {
  /// Stable ID, used for selection that survives refreshes.
  pub fn id(self) -> &'static str {
    match self {
      Self::Configure => "configure",
      Self::SignIn => "sign-in",
      Self::OpenSignInPage => "open-sign-in-page",
      Self::CancelSignIn => "cancel-sign-in",
      Self::OpenFolder => "open-folder",
      Self::Mount => "mount",
      Self::Unmount => "unmount",
      Self::SyncNow => "sync-now",
      Self::ClearCache => "clear-cache",
      Self::EnableAutostart => "enable-autostart",
      Self::DisableAutostart => "disable-autostart",
      Self::SignOut => "sign-out",
    }
  }

  pub fn label_key(self) -> &'static str {
    match self {
      Self::Configure => "action.configure",
      Self::SignIn => "action.sign_in",
      Self::OpenSignInPage => "action.open_sign_in_page",
      Self::CancelSignIn => "action.cancel_sign_in",
      Self::OpenFolder => "action.open_folder",
      Self::Mount => "action.mount",
      Self::Unmount => "action.unmount",
      Self::SyncNow => "action.sync_now",
      Self::ClearCache => "action.clear_cache",
      Self::EnableAutostart => "action.enable_autostart",
      Self::DisableAutostart => "action.disable_autostart",
      Self::SignOut => "action.sign_out",
    }
  }

  pub fn detail_key(self) -> &'static str {
    match self {
      Self::Configure => "action.configure.detail",
      Self::SignIn => "action.sign_in.detail",
      Self::OpenSignInPage => "action.open_sign_in_page.detail",
      Self::CancelSignIn => "action.cancel_sign_in.detail",
      Self::OpenFolder => "action.open_folder.detail",
      Self::Mount => "action.mount.detail",
      Self::Unmount => "action.unmount.detail",
      Self::SyncNow => "action.sync_now.detail",
      Self::ClearCache => "action.clear_cache.detail",
      Self::EnableAutostart => "action.enable_autostart.detail",
      Self::DisableAutostart => "action.disable_autostart.detail",
      Self::SignOut => "action.sign_out.detail",
    }
  }

  /// Freedesktop icon name shown next to the action.
  pub fn icon(self) -> &'static str {
    match self {
      Self::Configure => "preferences-system-symbolic",
      Self::SignIn | Self::OpenSignInPage => "web-browser-symbolic",
      Self::CancelSignIn => "process-stop-symbolic",
      Self::OpenFolder => "folder-open-symbolic",
      Self::Mount => "drive-harddisk-symbolic",
      Self::Unmount => "media-eject-symbolic",
      Self::SyncNow => "view-refresh-symbolic",
      Self::ClearCache => "edit-clear-all-symbolic",
      Self::EnableAutostart | Self::DisableAutostart => "system-run-symbolic",
      Self::SignOut => "system-log-out-symbolic",
    }
  }

  /// Actions that lose data or access ask for confirmation first.
  pub fn needs_confirmation(self) -> bool {
    matches!(self, Self::SignOut | Self::ClearCache)
  }

  /// Key of the question shown before a confirmed action.
  pub fn confirmation_key(self) -> Option<&'static str> {
    match self {
      Self::SignOut => Some("confirm.sign_out"),
      Self::ClearCache => Some("confirm.clear_cache"),
      _ => None,
    }
  }

  /// What the interface does when the user runs this action on `status`.
  pub fn intent(self, status: &Status) -> Intent {
    match self {
      Self::Configure => Intent::Configure,
      Self::SignIn => Intent::Request(ClientRequest::SignIn),
      Self::OpenSignInPage => Intent::OpenUrl(status.login_url.clone()),
      Self::CancelSignIn => Intent::Request(ClientRequest::CancelSignIn),
      Self::OpenFolder => Intent::OpenFolder(status.mount_path.clone()),
      Self::Mount => Intent::Request(ClientRequest::Mount),
      Self::Unmount => Intent::Request(ClientRequest::Unmount),
      Self::SyncNow => Intent::Request(ClientRequest::SyncNow),
      Self::ClearCache => Intent::Request(ClientRequest::ClearCache),
      Self::EnableAutostart => Intent::Request(ClientRequest::SetAutostart(true)),
      Self::DisableAutostart => Intent::Request(ClientRequest::SetAutostart(false)),
      Self::SignOut => Intent::Request(ClientRequest::SignOut),
    }
  }

  /// Destructive actions use the danger color.
  pub fn is_destructive(self) -> bool {
    matches!(self, Self::SignOut)
  }
}

/// The actions that make sense for `status`. `autostart` is `None` when it is unknown.
pub fn available_actions(status: &Status, autostart: Option<bool>) -> Vec<Action> {
  let mut actions = Vec::new();
  match status.account {
    AccountState::NotConfigured => actions.push(Action::Configure),
    AccountState::SignedOut => actions.push(Action::SignIn),
    AccountState::SigningIn => {
      actions.push(Action::OpenSignInPage);
      actions.push(Action::CancelSignIn);
    }
    AccountState::SignedIn => {
      match status.mount {
        MountState::Mounted => {
          actions.push(Action::OpenFolder);
          actions.push(Action::Unmount);
        }
        MountState::Mounting => actions.push(Action::Unmount),
        MountState::Unmounted => actions.push(Action::Mount),
      }
      // A sign-in without write permission is replaced by signing in again.
      if status.access == Access::NeedsSignIn {
        actions.push(Action::SignIn);
      }
      actions.push(Action::SyncNow);
    }
  }
  if status.cache_used_bytes > 0 {
    actions.push(Action::ClearCache);
  }
  match autostart {
    Some(true) => actions.push(Action::DisableAutostart),
    Some(false) => actions.push(Action::EnableAutostart),
    None => {}
  }
  if status.account != AccountState::NotConfigured {
    actions.push(Action::Configure);
  }
  if status.account == AccountState::SignedIn {
    actions.push(Action::SignOut);
  }
  // Configure is listed once: first when it is the only way forward, last otherwise.
  let mut seen = std::collections::HashSet::new();
  actions.retain(|action| seen.insert(*action));
  actions
}

#[cfg(test)]
mod tests {
  use super::*;
  use argvus_connect_ipc::{Problem, SyncState};

  fn status(account: AccountState, mount: MountState, cache_used_bytes: u64) -> Status {
    Status {
      account,
      account_name: String::new(),
      login_url: String::new(),
      mount,
      mount_path: "/home/user/Google Drive".to_owned(),
      access: Access::ReadWrite,
      sync: SyncState::Idle,
      last_sync_unix: 0,
      entries: 0,
      cache_used_bytes,
      cache_limit_bytes: 1,
      problem: Problem::None,
      problem_detail: String::new(),
    }
  }

  #[test]
  fn unconfigured_offers_configuration_first_and_only_once() {
    let actions = available_actions(
      &status(AccountState::NotConfigured, MountState::Unmounted, 0),
      Some(false),
    );
    assert_eq!(actions, [Action::Configure, Action::EnableAutostart]);
  }

  #[test]
  fn mounted_account_opens_the_folder_first_and_signs_out_last() {
    let actions = available_actions(
      &status(AccountState::SignedIn, MountState::Mounted, 10),
      Some(true),
    );
    assert_eq!(
      actions,
      [
        Action::OpenFolder,
        Action::Unmount,
        Action::SyncNow,
        Action::ClearCache,
        Action::DisableAutostart,
        Action::Configure,
        Action::SignOut,
      ]
    );
  }

  #[test]
  fn a_sign_in_without_write_permission_offers_signing_in_again() {
    let mut read_only = status(AccountState::SignedIn, MountState::Mounted, 0);
    read_only.access = Access::NeedsSignIn;
    let actions = available_actions(&read_only, None);
    assert_eq!(
      actions[..3],
      [Action::OpenFolder, Action::Unmount, Action::SignIn]
    );
  }

  #[test]
  fn signing_in_can_be_reopened_or_cancelled() {
    let actions = available_actions(
      &status(AccountState::SigningIn, MountState::Unmounted, 0),
      None,
    );
    assert_eq!(
      actions,
      [
        Action::OpenSignInPage,
        Action::CancelSignIn,
        Action::Configure
      ]
    );
  }

  #[test]
  fn only_data_losing_actions_ask_for_confirmation() {
    assert!(Action::SignOut.needs_confirmation());
    assert!(Action::ClearCache.needs_confirmation());
    assert!(!Action::Unmount.needs_confirmation());
    assert!(Action::SignOut.confirmation_key().is_some());
  }

  #[test]
  fn browser_and_folder_actions_carry_their_target() {
    let mut signing_in = status(AccountState::SigningIn, MountState::Unmounted, 0);
    signing_in.login_url = "https://accounts.example/auth".to_owned();
    assert_eq!(
      Action::OpenSignInPage.intent(&signing_in),
      Intent::OpenUrl("https://accounts.example/auth".to_owned())
    );
    assert_eq!(
      Action::OpenFolder.intent(&signing_in),
      Intent::OpenFolder("/home/user/Google Drive".to_owned())
    );
    assert_eq!(
      Action::DisableAutostart.intent(&signing_in),
      Intent::Request(ClientRequest::SetAutostart(false))
    );
  }
}
