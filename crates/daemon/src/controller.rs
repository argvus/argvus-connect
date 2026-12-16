//! The controller thread: the only owner of the account, the mount and the configuration.
//!
//! Every change arrives as a [`Command`], from D-Bus methods or from helper
//! threads. Slow work (keyring, sign-in, synchronization) runs on those
//! helpers, so commands are answered quickly. Helpers tag their reports with
//! the account generation; a report about an account that was signed out in
//! the meantime is ignored.

use crate::board::StatusBoard;
use crate::login::{self, LoginContext, SignedIn};
use crate::sync_worker::{self, SyncHandle, SyncReport};
use argvus_connect_cache::{BlockCache, BlockReader};
use argvus_connect_core::config::{Config, ConfigError, GoogleClient};
use argvus_connect_core::paths::Paths;
use argvus_connect_core::provider::{CloudProvider, CloudWriter, ProviderError};
use argvus_connect_core::texts::Texts;
use argvus_connect_fs::{DriveFs, LocalChanges, MountError, MountHandle, TreeHandle, WriteAccess};
use argvus_connect_google::oauth::{CallbackPage, LoginError, PendingLogin};
use argvus_connect_google::secrets::{SecretError, SecretServiceStore, SecretStore, StoredAccount};
use argvus_connect_google::{Credentials, DriveProvider, Endpoints, http_client};
use argvus_connect_ipc::{
  Access, AccountState, ConnectError, MountState, Problem, Status, SyncState,
};
use argvus_connect_sync::{SyncError, Synchronizer};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Answer channel of a D-Bus method.
pub type Reply<T> = Sender<Result<T, ConnectError>>;

/// How often the controller refreshes the cache usage shown in the status.
/// File reads fill the cache without a command, so this runs on a clock.
const HOUSEKEEPING_INTERVAL: Duration = Duration::from_secs(2);

pub enum Command {
  Configure {
    client_id: String,
    client_secret: String,
    reply: Reply<()>,
  },
  BeginLogin {
    reply: Reply<String>,
  },
  CancelLogin {
    reply: Reply<()>,
  },
  Logout {
    reply: Reply<()>,
  },
  Mount {
    reply: Reply<()>,
  },
  Unmount {
    reply: Reply<()>,
  },
  SyncNow {
    reply: Reply<()>,
  },
  ClearCache {
    reply: Reply<()>,
  },
  /// The keyring lookup made at startup finished.
  StoredAccountLoaded(Result<Option<StoredAccount>, SecretError>),
  LoginFinished {
    generation: u64,
    result: Result<SignedIn, LoginError>,
  },
  SyncStarted {
    generation: u64,
  },
  SyncFinished {
    generation: u64,
    result: Result<SyncReport, SyncError>,
    index_ready: bool,
  },
  /// Google Drive refused a change made in the mounted folder.
  ChangeFailed {
    generation: u64,
    detail: String,
  },
  Shutdown,
}

/// The signed-in account and its synchronization.
struct ActiveAccount {
  generation: u64,
  email: String,
  provider: Arc<dyn CloudProvider>,
  /// `None` when the sign-in did not grant write access.
  writer: Option<Arc<dyn CloudWriter>>,
  changes: LocalChanges,
  tree: TreeHandle,
  sync: SyncHandle,
  index_ready: bool,
}

pub struct Controller {
  paths: Paths,
  config: Config,
  texts: Texts,
  board: Arc<StatusBoard>,
  commands: Sender<Command>,
  inbox: Receiver<Command>,
  secrets: Arc<dyn SecretStore>,
  endpoints: Endpoints,
  cache: Option<Arc<BlockCache>>,
  account: Option<ActiveAccount>,
  mount: Option<MountHandle>,
  /// Mount as soon as the index is ready (automount, or a Mount call that came early).
  mount_wanted: bool,
  /// Cancellation flag of the sign-in in progress.
  login: Option<Arc<AtomicBool>>,
  /// Increases with every sign-in attempt and every account activation.
  generation: u64,
}

impl Controller {
  pub fn new(
    paths: Paths,
    board: Arc<StatusBoard>,
    commands: Sender<Command>,
    inbox: Receiver<Command>,
  ) -> Self {
    Self {
      paths,
      config: Config::default(),
      texts: Texts::load(),
      board,
      commands,
      inbox,
      secrets: Arc::new(SecretServiceStore),
      endpoints: Endpoints::from_environment(),
      cache: None,
      account: None,
      mount: None,
      mount_wanted: false,
      login: None,
      generation: 0,
    }
  }

  pub fn run(mut self) {
    self.start();
    let mut housekeeping = Instant::now() + HOUSEKEEPING_INTERVAL;
    loop {
      let wait = housekeeping.saturating_duration_since(Instant::now());
      match self.inbox.recv_timeout(wait) {
        Ok(Command::Shutdown) | Err(RecvTimeoutError::Disconnected) => break,
        Ok(command) => self.handle(command),
        Err(RecvTimeoutError::Timeout) => {}
      }
      if Instant::now() >= housekeeping {
        self.publish_cache_usage();
        housekeeping = Instant::now() + HOUSEKEEPING_INTERVAL;
      }
    }
    self.shutdown();
  }

  fn start(&mut self) {
    match Config::load(&self.paths.config_file()) {
      Ok(config) => self.config = config,
      Err(error) => {
        log::error!("{error}");
        self.set_problem(Problem::Configuration, error.to_string());
      }
    }
    let mount_path = self.mount_path();
    let limit = self.config.cache_limit_bytes();
    let configured = self.config.google.is_configured();
    self.board.update(|status| {
      status.mount_path = mount_path.display().to_string();
      status.cache_limit_bytes = limit;
      status.account = if configured {
        AccountState::SignedOut
      } else {
        AccountState::NotConfigured
      };
    });
    self.open_cache();
    self.publish_cache_usage();
    if configured {
      self.load_stored_account();
    }
  }

  fn handle(&mut self, command: Command) {
    match command {
      Command::Configure {
        client_id,
        client_secret,
        reply,
      } => {
        let _ = reply.send(self.configure(client_id, client_secret));
      }
      Command::BeginLogin { reply } => {
        let _ = reply.send(self.begin_login());
      }
      Command::CancelLogin { reply } => {
        self.cancel_login();
        let _ = reply.send(Ok(()));
      }
      Command::Logout { reply } => {
        let _ = reply.send(self.logout());
      }
      Command::Mount { reply } => {
        let _ = reply.send(self.request_mount());
      }
      Command::Unmount { reply } => {
        let _ = reply.send(self.unmount());
      }
      Command::SyncNow { reply } => {
        let _ = reply.send(match &self.account {
          Some(account) => {
            account.sync.sync_now();
            Ok(())
          }
          None => Err(not_signed_in()),
        });
      }
      Command::ClearCache { reply } => {
        let _ = reply.send(self.clear_cache());
      }
      Command::StoredAccountLoaded(result) => self.stored_account_loaded(result),
      Command::LoginFinished { generation, result } => self.login_finished(generation, result),
      Command::SyncStarted { generation } => {
        if self.is_current(generation) {
          self.board.update(|status| status.sync = SyncState::Syncing);
        }
      }
      Command::SyncFinished {
        generation,
        result,
        index_ready,
      } => self.sync_finished(generation, result, index_ready),
      Command::ChangeFailed { generation, detail } => {
        if self.is_current(generation) {
          self.set_problem(Problem::ChangeFailed, detail);
        }
      }
      Command::Shutdown => {}
    }
  }

  // Configuration ---------------------------------------------------------

  fn configure(&mut self, client_id: String, client_secret: String) -> Result<(), ConnectError> {
    let client = GoogleClient {
      client_id: client_id.trim().to_owned(),
      client_secret: client_secret.trim().to_owned(),
    };
    let valid = |value: &str| !value.is_empty() && !value.chars().any(char::is_whitespace);
    if !valid(&client.client_id) || !valid(&client.client_secret) {
      return Err(ConnectError::InvalidArgument(
        "the client ID and secret must be non-empty and without spaces".to_owned(),
      ));
    }
    if client == self.config.google {
      return Ok(());
    }
    // A refresh token belongs to the client that issued it.
    if self.account.is_some() || self.login.is_some() {
      self.logout()?;
    }
    let mut config = self.config.clone();
    config.google = client;
    config
      .save(&self.paths.config_file())
      .map_err(|error| self.configuration_failed(error))?;
    self.config = config;
    self.board.update(|status| {
      status.account = AccountState::SignedOut;
      clear_problem(status);
    });
    Ok(())
  }

  fn configuration_failed(&self, error: ConfigError) -> ConnectError {
    log::error!("{error}");
    self.set_problem(Problem::Configuration, error.to_string());
    ConnectError::Failed(error.to_string())
  }

  // Accounts --------------------------------------------------------------

  fn load_stored_account(&self) {
    let secrets = Arc::clone(&self.secrets);
    let commands = self.commands.clone();
    let spawned = std::thread::Builder::new()
      .name("keyring".to_owned())
      .spawn(move || {
        let _ = commands.send(Command::StoredAccountLoaded(secrets.load()));
      });
    if let Err(error) = spawned {
      log::error!("cannot start the keyring thread: {error}");
    }
  }

  fn stored_account_loaded(&mut self, result: Result<Option<StoredAccount>, SecretError>) {
    // A sign-in that started meanwhile wins over the stored account.
    if self.account.is_some() || self.login.is_some() {
      return;
    }
    match result {
      Ok(Some(stored)) => {
        let provider = DriveProvider::new(
          self.http(),
          self.endpoints.clone(),
          Credentials {
            client: self.config.google.clone(),
            refresh_token: stored.refresh_token,
          },
        );
        self.activate(stored.email, Arc::new(provider), stored.writable);
      }
      Ok(None) => {}
      Err(error) => self.secret_problem(&error),
    }
  }

  fn begin_login(&mut self) -> Result<String, ConnectError> {
    if !self.config.google.is_configured() {
      return Err(ConnectError::NotConfigured(
        "configure the Google client first".to_owned(),
      ));
    }
    self.cancel_login();
    let login = PendingLogin::start(&self.config.google, &self.endpoints)
      .map_err(|error| ConnectError::Failed(error.to_string()))?;
    let url = login.authorization_url().to_owned();
    self.login = Some(login.cancellation());
    self.generation += 1;
    let context = LoginContext {
      http: self.http(),
      endpoints: self.endpoints.clone(),
      client: self.config.google.clone(),
      secrets: Arc::clone(&self.secrets),
      page: self.callback_page(),
    };
    login::spawn(login, context, self.generation, self.commands.clone())
      .map_err(|error| ConnectError::Failed(error.to_string()))?;
    let login_url = url.clone();
    self.board.update(|status| {
      status.account = AccountState::SigningIn;
      status.login_url = login_url;
      clear_problem(status);
    });
    Ok(url)
  }

  fn cancel_login(&mut self) {
    let Some(cancelled) = self.login.take() else {
      return;
    };
    cancelled.store(true, Ordering::SeqCst);
    let signed_in = self.account.is_some();
    self.board.update(|status| {
      status.login_url.clear();
      status.account = if signed_in {
        AccountState::SignedIn
      } else {
        AccountState::SignedOut
      };
    });
  }

  fn login_finished(&mut self, generation: u64, result: Result<SignedIn, LoginError>) {
    if generation != self.generation || self.login.is_none() {
      return;
    }
    self.login = None;
    match result {
      Ok(signed_in) => {
        if let Err(error) = &signed_in.stored {
          log::warn!("the authorization was not stored: {error}");
        }
        let mut remount = false;
        match &self.account {
          // Signing in again with the same account (for example to allow
          // changes) keeps its index and cache, and a mounted folder comes
          // back mounted: only the authorization changes.
          Some(account) if account.email == signed_in.email => {
            remount = self.mount.is_some();
            self.deactivate(false);
          }
          // Another account replaces the current one entirely.
          Some(_) => {
            self.deactivate(true);
            self.clear_blocks();
          }
          None => {}
        }
        self.activate(signed_in.email, signed_in.provider, signed_in.writable);
        self.mount_wanted |= remount;
        if let Err(error) = signed_in.stored {
          self.secret_problem(&error);
        }
      }
      Err(error) => {
        let (problem, detail) = login_problem(&error);
        let signed_in = self.account.is_some();
        self.board.update(|status| {
          status.login_url.clear();
          status.account = if signed_in {
            AccountState::SignedIn
          } else {
            AccountState::SignedOut
          };
          if problem != Problem::None {
            status.problem = problem;
            status.problem_detail = detail;
          }
        });
      }
    }
  }

  fn activate(&mut self, email: String, drive: Arc<DriveProvider>, writable: bool) {
    self.generation += 1;
    let provider: Arc<dyn CloudProvider> = drive.clone();
    let writer: Option<Arc<dyn CloudWriter>> = writable.then_some(drive);
    let tree = TreeHandle::default();
    let synchronizer = Synchronizer::new(
      Arc::clone(&provider),
      email.clone(),
      self.paths.index_snapshot(),
      tree.clone(),
    );
    let changes = synchronizer.local_changes();
    let interval = Duration::from_secs(self.config.sync.poll_interval_seconds);
    let sync = match sync_worker::spawn(
      synchronizer,
      self.paths.index_snapshot(),
      interval,
      self.generation,
      self.commands.clone(),
    ) {
      Ok(sync) => sync,
      Err(error) => {
        log::error!("cannot start the sync thread: {error}");
        self.set_problem(Problem::Provider, error.to_string());
        return;
      }
    };
    log::info!("signed in as {email}");
    self.account = Some(ActiveAccount {
      generation: self.generation,
      email: email.clone(),
      provider,
      writer,
      changes,
      tree,
      sync,
      index_ready: false,
    });
    self.mount_wanted = self.config.mount.automount;
    let access = self.access();
    self.board.update(|status| {
      status.access = access;
      status.account = AccountState::SignedIn;
      status.account_name = email;
      status.login_url.clear();
      status.entries = 0;
      status.last_sync_unix = 0;
      clear_problem(status);
    });
  }

  /// Stops the account: unmounts and ends its sync thread.
  fn deactivate(&mut self, purge_snapshot: bool) {
    self.mount_wanted = false;
    let _ = self.unmount();
    if let Some(account) = self.account.take() {
      account.sync.stop(purge_snapshot);
    }
    self.board.update(|status| {
      status.access = Access::ReadOnly;
      status.account_name.clear();
      status.sync = SyncState::Idle;
      status.entries = 0;
      status.last_sync_unix = 0;
    });
  }

  fn logout(&mut self) -> Result<(), ConnectError> {
    self.cancel_login();
    if self.mount.is_some() {
      self.unmount()?;
    }
    self.deactivate(true);
    let forgotten = self.secrets.delete();
    self.clear_blocks();
    let configured = self.config.google.is_configured();
    self.board.update(|status| {
      status.account = if configured {
        AccountState::SignedOut
      } else {
        AccountState::NotConfigured
      };
      clear_problem(status);
    });
    forgotten.map_err(|error| {
      self.secret_problem(&error);
      ConnectError::Failed(error.to_string())
    })
  }

  // Synchronization ------------------------------------------------------

  fn sync_finished(
    &mut self,
    generation: u64,
    result: Result<SyncReport, SyncError>,
    index_ready: bool,
  ) {
    if !self.is_current(generation) {
      return;
    }
    if let Some(account) = self.account.as_mut() {
      account.index_ready |= index_ready;
    }
    match result {
      Ok(report) => {
        let now = unix_now();
        self.board.update(|status| {
          status.sync = SyncState::Idle;
          status.last_sync_unix = now;
          status.entries = report.entries;
          if matches!(status.problem, Problem::Network | Problem::Provider) {
            clear_problem(status);
          }
        });
      }
      Err(SyncError::Provider(ProviderError::Unauthorized)) => {
        log::warn!("Google rejected the stored authorization");
        self.deactivate(false);
        let _ = self.secrets.delete();
        self.board.update(|status| {
          status.account = AccountState::SignedOut;
          status.problem = Problem::AuthorizationRevoked;
          status.problem_detail.clear();
        });
        return;
      }
      Err(error) => {
        log::warn!("synchronization failed: {error}");
        let problem = match &error {
          SyncError::Provider(ProviderError::Network(_)) => Problem::Network,
          _ => Problem::Provider,
        };
        self.board.update(|status| {
          status.sync = SyncState::Failed;
          status.problem = problem;
          status.problem_detail = error.to_string();
        });
      }
    }
    if index_ready && self.mount_wanted && self.mount.is_none() {
      self.mount_wanted = false;
      let _ = self.mount_now();
    }
  }

  fn is_current(&self, generation: u64) -> bool {
    self
      .account
      .as_ref()
      .is_some_and(|account| account.generation == generation)
  }

  // Mount -----------------------------------------------------------------

  fn mount_path(&self) -> PathBuf {
    self.config.mount_point(self.paths.default_mount_point())
  }

  /// Whether the folder of the current account accepts changes.
  fn access(&self) -> Access {
    match &self.account {
      _ if self.config.mount.read_only => Access::ReadOnly,
      Some(account) if account.writer.is_some() => Access::ReadWrite,
      Some(_) => Access::NeedsSignIn,
      None => Access::ReadOnly,
    }
  }

  fn request_mount(&mut self) -> Result<(), ConnectError> {
    if self.mount.is_some() {
      return Ok(());
    }
    let Some(account) = &self.account else {
      return Err(not_signed_in());
    };
    if account.index_ready {
      return self.mount_now();
    }
    self.mount_wanted = true;
    self
      .board
      .update(|status| status.mount = MountState::Mounting);
    Ok(())
  }

  fn mount_now(&mut self) -> Result<(), ConnectError> {
    let Some(cache) = self.open_cache() else {
      return Err(ConnectError::Failed(
        "the cache directory is not usable".to_owned(),
      ));
    };
    let Some(account) = &self.account else {
      return Err(not_signed_in());
    };
    let reader = Arc::new(BlockReader::new(cache, Arc::clone(&account.provider)));
    let mut filesystem = DriveFs::new(account.tree.clone(), reader);
    if let Some(writer) = &account.writer
      && !self.config.mount.read_only
    {
      let commands = self.commands.clone();
      let generation = account.generation;
      filesystem = filesystem.with_writes(WriteAccess {
        writer: Arc::clone(writer),
        changes: account.changes.clone(),
        spool_dir: self.paths.uploads_dir(),
        on_failure: Arc::new(move |detail| {
          // A closed channel means the daemon is exiting.
          let _ = commands.send(Command::ChangeFailed { generation, detail });
        }),
      });
    }
    let path = self.mount_path();
    match argvus_connect_fs::mount(filesystem, &path) {
      Ok(handle) => {
        log::info!("mounted on {}", path.display());
        self.mount = Some(handle);
        self.board.update(|status| {
          status.mount = MountState::Mounted;
          status.mount_path = path.display().to_string();
          if status.problem == Problem::MountFailed {
            clear_problem(status);
          }
        });
        Ok(())
      }
      Err(error) => {
        log::error!("{error}");
        let detail = error.to_string();
        self.board.update(|status| {
          status.mount = MountState::Unmounted;
          status.problem = Problem::MountFailed;
          status.problem_detail = detail.clone();
        });
        Err(match error {
          MountError::NotEmpty(_) | MountError::NotADirectory(_) => {
            ConnectError::InvalidArgument(detail)
          }
          _ => ConnectError::Failed(detail),
        })
      }
    }
  }

  fn unmount(&mut self) -> Result<(), ConnectError> {
    self.mount_wanted = false;
    let Some(handle) = self.mount.take() else {
      self.board.update(|status| {
        if status.mount == MountState::Mounting {
          status.mount = MountState::Unmounted;
        }
      });
      return Ok(());
    };
    let path = handle.path().to_path_buf();
    let result = handle.unmount();
    // fuser detaches a busy mount lazily: it leaves the namespace at once and
    // goes away when the last file closes. Only a mount still in place is busy.
    let still_mounted = argvus_connect_fs::is_mount_point(&path);
    match (result, still_mounted) {
      (Ok(()), _) => log::info!("unmounted {}", path.display()),
      (Err(error), false) => log::info!(
        "detached {} ({error}); open files keep reading until they are closed",
        path.display()
      ),
      (Err(error), true) => log::warn!("unmounting {}: {error}", path.display()),
    }
    self.board.update(|status| {
      status.mount = if still_mounted {
        MountState::Mounted
      } else {
        MountState::Unmounted
      };
      if still_mounted {
        status.problem = Problem::MountBusy;
        status.problem_detail = path.display().to_string();
      } else if status.problem == Problem::MountBusy {
        clear_problem(status);
      }
    });
    if still_mounted {
      return Err(ConnectError::Busy(format!(
        "files under {} are still open",
        path.display()
      )));
    }
    Ok(())
  }

  // Cache -----------------------------------------------------------------

  fn open_cache(&mut self) -> Option<Arc<BlockCache>> {
    if let Some(cache) = &self.cache {
      return Some(Arc::clone(cache));
    }
    match BlockCache::open(self.paths.blocks_dir(), self.config.cache_limit_bytes()) {
      Ok(cache) => {
        let cache = Arc::new(cache);
        self.cache = Some(Arc::clone(&cache));
        Some(cache)
      }
      Err(error) => {
        log::error!(
          "cannot open the cache {}: {error}",
          self.paths.blocks_dir().display()
        );
        self.set_problem(Problem::Cache, error.to_string());
        None
      }
    }
  }

  fn clear_cache(&mut self) -> Result<(), ConnectError> {
    // Blocks of open files may be written again right away; that is fine.
    let result = match self.open_cache() {
      Some(cache) => cache.clear(),
      None => Ok(()),
    };
    self.publish_cache_usage();
    result.map_err(|error| {
      self.set_problem(Problem::Cache, error.to_string());
      ConnectError::Failed(error.to_string())
    })
  }

  fn clear_blocks(&mut self) {
    if let Err(error) = self.clear_cache() {
      log::warn!("cannot clear the cache: {error}");
    }
  }

  fn publish_cache_usage(&self) {
    if let Some(cache) = &self.cache {
      let usage = cache.usage();
      self.board.update(|status| {
        status.cache_used_bytes = usage.used_bytes;
        status.cache_limit_bytes = usage.limit_bytes;
      });
    }
  }

  // Helpers ---------------------------------------------------------------

  fn shutdown(&mut self) {
    self.cancel_login();
    if self.mount.is_some()
      && let Err(error) = self.unmount()
    {
      log::warn!("{error}");
    }
    if let Some(account) = self.account.take() {
      account.sync.stop(false);
    }
    log::info!("stopped");
  }

  fn http(&self) -> reqwest::blocking::Client {
    // Building a client only fails when the TLS backend cannot start, which
    // also makes every request fail; the default client reports it there.
    http_client().unwrap_or_default()
  }

  fn callback_page(&self) -> CallbackPage {
    CallbackPage {
      success_title: self.texts.tr("login_page.success_title"),
      success_message: self.texts.tr("login_page.success_message"),
      failure_title: self.texts.tr("login_page.failure_title"),
      failure_message: self.texts.tr("login_page.failure_message"),
    }
  }

  fn set_problem(&self, problem: Problem, detail: String) {
    self.board.update(|status| {
      status.problem = problem;
      status.problem_detail = detail;
    });
  }

  fn secret_problem(&self, error: &SecretError) {
    log::warn!("{error}");
    let problem = match error {
      SecretError::Unavailable => Problem::SecretServiceUnavailable,
      SecretError::Locked => Problem::KeyringLocked,
      SecretError::Failed(_) => Problem::SecretServiceUnavailable,
    };
    self.set_problem(problem, error.to_string());
  }
}

fn clear_problem(status: &mut Status) {
  status.problem = Problem::None;
  status.problem_detail.clear();
}

fn not_signed_in() -> ConnectError {
  ConnectError::NotSignedIn("sign in to Google Drive first".to_owned())
}

fn login_problem(error: &LoginError) -> (Problem, String) {
  let problem = match error {
    // The user cancelled on purpose: nothing to report.
    LoginError::Cancelled => Problem::None,
    LoginError::TimedOut => Problem::LoginTimedOut,
    LoginError::Denied(_) | LoginError::StateMismatch => Problem::LoginDenied,
    LoginError::Provider(ProviderError::Network(_)) => Problem::Network,
    LoginError::Listen(_) | LoginError::Provider(_) => Problem::Provider,
  };
  (problem, error.to_string())
}

fn unix_now() -> i64 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map_or(0, |elapsed| {
      i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
    })
}
