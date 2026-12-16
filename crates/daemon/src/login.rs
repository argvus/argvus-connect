//! The sign-in thread: waits for the browser, redeems the code, stores the token.

use crate::controller::Command;
use argvus_connect_core::config::GoogleClient;
use argvus_connect_core::provider::CloudProvider;
use argvus_connect_google::oauth::{CallbackPage, LoginError, PendingLogin, exchange_code};
use argvus_connect_google::secrets::{SecretError, SecretStore, StoredAccount};
use argvus_connect_google::{Credentials, DriveProvider, Endpoints};
use reqwest::blocking::Client;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::Duration;

/// How long the consent page may stay open before the sign-in gives up.
const LOGIN_TIMEOUT: Duration = Duration::from_secs(5 * 60);

/// A finished sign-in.
pub struct SignedIn {
  pub email: String,
  pub provider: Arc<DriveProvider>,
  /// Whether the user granted the permission to change the drive.
  pub writable: bool,
  /// Whether the token reached the keyring. Without it the account still
  /// works until the daemon stops.
  pub stored: Result<(), SecretError>,
}

pub struct LoginContext {
  pub http: Client,
  pub endpoints: Endpoints,
  pub client: GoogleClient,
  pub secrets: Arc<dyn SecretStore>,
  pub page: CallbackPage,
}

pub fn spawn(
  login: PendingLogin,
  context: LoginContext,
  generation: u64,
  commands: Sender<Command>,
) -> std::io::Result<()> {
  std::thread::Builder::new()
    .name("login".to_owned())
    .spawn(move || {
      let result = complete(login, context);
      if let Err(error) = &result {
        log::info!("sign-in ended: {error}");
      }
      // A closed channel means the daemon is exiting; the result is moot.
      let _ = commands.send(Command::LoginFinished { generation, result });
    })?;
  Ok(())
}

fn complete(login: PendingLogin, context: LoginContext) -> Result<SignedIn, LoginError> {
  let code = login.wait_for_code(LOGIN_TIMEOUT, &context.page)?;
  let grant = exchange_code(&context.http, &context.endpoints, &context.client, code)?;
  let provider = DriveProvider::new(
    context.http,
    context.endpoints,
    Credentials {
      client: context.client,
      refresh_token: grant.refresh_token.clone(),
    },
  )
  .with_access_token(grant.access_token, grant.expires_in);
  let email = provider.account_name()?;
  // The keyring may show an unlock prompt; this thread can wait for it.
  let stored = context.secrets.save(&StoredAccount {
    email: email.clone(),
    refresh_token: grant.refresh_token,
    writable: grant.writable,
  });
  if !grant.writable {
    log::info!("the sign-in did not grant write access; the folder stays read-only");
  }
  Ok(SignedIn {
    email,
    provider: Arc::new(provider),
    writable: grant.writable,
    stored,
  })
}
