//! Client logic shared by every ARGVUS Connect interface.
//!
//! The GTK window, the TUI and the command line render the same
//! [`StatusView`], offer the same [`Action`]s under the same rules and run them
//! through the same [`ClientWorker`]. An interface only draws and maps keys.

mod actions;
mod autostart;
mod connection;
mod credentials;
pub mod desktop;
mod format;
mod layout;
mod session;
mod view;
mod worker;

pub use actions::{Action, Intent, available_actions};
pub use autostart::{Autostart, AutostartError};
pub use connection::{ClientError, DaemonClient, StatusChanges};
pub use credentials::{CredentialsError, read_client_file};
pub use format::{format_bytes, format_timestamp};
pub use layout::{ActionGrid, Direction, GridRow, Section};
pub use session::{Effect, Notice, Session};
pub use view::{RowKind, StatusRow, StatusView, Tone, problem_text};
pub use worker::{ClientEvent, ClientRequest, ClientWorker};

pub use argvus_connect_ipc::{AccountState, MountState, Problem, Status, SyncState};
