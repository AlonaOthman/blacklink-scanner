//! Profile CLI args.
use clap::{Args, Subcommand};

#[derive(Args)]
pub struct ProfileArgs {
    #[command(subcommand)]
    pub command: Option<ProfileCommand>,
}

#[derive(Subcommand)]
pub enum ProfileCommand {
    /// List available profiles.
    List,
    /// Show one profile defaults.
    Show {
        /// Profile name: quick | incident | deep | offline
        name: String,
    },
    /// Validate and show an on-disk TOML profile overlay.
    Validate {
        /// Path to profile TOML.
        path: String,
    },
}
