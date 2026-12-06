//! CLI clap argument types (Mode + all subcommand Args).
//! Split for maintainability / file-size policy (v3 #64).

mod api;
mod case;
mod data;
mod extract;
mod mode;
mod monitor;
mod profile;
mod scan;

pub use api::ApiArgs;
pub use case::{CaseArgs, CaseCommand};
pub use data::{
    AllowAddArgs, AllowCommand, CustomAddArgs, CustomCommand, DataArgs, DataCommand,
    EnterpriseCommand, HeuristicPackCommand,
};
pub use extract::ExtractArgs;
pub use mode::Mode;
pub use monitor::{MonitorArgs, MonitorCommand};
pub use profile::{ProfileArgs, ProfileCommand};
pub use scan::{BatchArgs, ScanArgs};
