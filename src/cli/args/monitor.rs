//! Continuous monitor CLI args.
use clap::{Args, Subcommand};

#[derive(Args)]
pub struct MonitorArgs {
    #[command(subcommand)]
    pub command: MonitorCommand,
}

#[derive(Subcommand)]
pub enum MonitorCommand {
    /// Show monitor database path and job count.
    Status,
    /// List monitor jobs (due-first).
    List {
        #[arg(long, default_value = "50")]
        limit: usize,
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Add a continuous monitoring job.
    Add {
        /// Target URL.
        target: String,
        /// Profile: quick|incident|deep|offline.
        #[arg(long, default_value = "incident")]
        profile: String,
        /// Interval minutes between runs (min 1).
        #[arg(long, default_value = "60")]
        interval: u64,
        /// Operator authorization gate (required for execution).
        #[arg(long, default_value_t = false)]
        i_am_authorized: bool,
        /// Optional note.
        #[arg(long)]
        note: Option<String>,
        /// Schedule first run immediately (next_run_at = now).
        #[arg(long, default_value_t = false)]
        run_now: bool,
    },
    /// Show one job.
    Show {
        id: String,
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Pause a job.
    Pause { id: String },
    /// Resume a job (active).
    Resume { id: String },
    /// Delete a job.
    Delete { id: String },
    /// Change interval minutes.
    SetInterval {
        id: String,
        /// New interval in minutes.
        minutes: u64,
    },
    /// Run one job now (ignore schedule).
    Once { id: String },
    /// Run all currently due jobs once.
    Tick {
        #[arg(long, default_value = "32")]
        limit: usize,
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Poll loop: periodically run due jobs (Ctrl+C to stop).
    Run {
        /// Poll interval seconds (min 5).
        #[arg(long, default_value = "60")]
        poll_secs: u64,
        /// Optional max ticks (default unlimited).
        #[arg(long)]
        max_ticks: Option<u64>,
    },
}
