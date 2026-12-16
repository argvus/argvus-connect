//! Shared model of ARGVUS Connect.
//!
//! This crate has no I/O beyond the configuration file and atomic writes. The
//! daemon, the provider crates and the interfaces all speak in these types, so
//! a second cloud provider only has to implement [`provider::CloudProvider`].

pub mod atomic;
pub mod config;
pub mod model;
pub mod paths;
pub mod provider;
pub mod texts;

/// Systemd user unit that runs the daemon.
pub const SERVICE_UNIT: &str = "argvus-connect.service";

/// Desktop application ID shared by the GTK window and the desktop entry.
pub const APPLICATION_ID: &str = "org.argvus.Connect";

/// i18n domain of every visible string of ARGVUS Connect.
pub const I18N_DOMAIN: &str = "connect";
