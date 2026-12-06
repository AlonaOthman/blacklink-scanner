//! Top-level CLI mode enum.
use clap::Subcommand;

use super::{
    ApiArgs, BatchArgs, CaseArgs, DataArgs, ExtractArgs, MonitorArgs, ProfileArgs, ScanArgs,
};

#[derive(Subcommand)]
pub enum Mode {
    /// Scan a target URL.
    Scan(ScanArgs),
    /// Batch scan URLs read from a file.
    Batch(BatchArgs),
    /// Manage the local .bltip threat-intelligence package.
    Data(DataArgs),
    /// List or show built-in scan profiles.
    Profile(ProfileArgs),
    /// Manage persisted scan cases / history.
    Case(CaseArgs),
    /// Explain scan features and tuning options.
    Features,
    /// Offline extract links from a local HTML/JS fixture (no network).
    Extract(ExtractArgs),
    /// Start local loopback HTTP API (ScanService/CaseStore shell).
    Api(ApiArgs),
    /// Continuous monitoring jobs (local SQLite + ScanService).
    Monitor(MonitorArgs),
    /// Start the desktop GUI.
    Gui,
}
