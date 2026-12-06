//! Data / tip / allowlist / enterprise / heuristic-pack CLI args.
use clap::{Args, Subcommand};

#[derive(Args)]
pub struct DataArgs {
    #[command(subcommand)]
    pub command: DataCommand,
}

#[derive(Subcommand)]
pub enum DataCommand {
    /// Update source-fed threat intelligence from built-in online sources.
    Update,
    /// Show local .bltip package status.
    Status,
    /// Export the local .bltip package for offline transfer.
    Export {
        /// Output .bltip file path.
        #[arg(short, long, default_value = "blacklink-threat-intel.bltip")]
        output: String,
        /// Optional HMAC signing key file (UTF-8 secret). Env fallback: BLACKLINK_TIP_SIGNING_KEY.
        #[arg(long)]
        signing_key: Option<String>,
    },
    /// Import a .bltip package into the local package.
    Import {
        /// Input .bltip file path.
        file: String,
        /// Optional HMAC verification key file. Env fallback: BLACKLINK_TIP_SIGNING_KEY.
        #[arg(long)]
        signing_key: Option<String>,
        /// Require a valid HMAC signature (enterprise gate).
        #[arg(long, default_value_t = false)]
        require_signature: bool,
    },
    /// Verify .bltip package integrity (payload hash + optional HMAC).
    Verify {
        /// Input .bltip file path (defaults to local package).
        #[arg(short, long)]
        file: Option<String>,
        /// Optional HMAC verification key file. Env fallback: BLACKLINK_TIP_SIGNING_KEY.
        #[arg(long)]
        signing_key: Option<String>,
        /// Require a valid HMAC signature.
        #[arg(long, default_value_t = false)]
        require_signature: bool,
    },
    /// Remove expired entries from the local package.
    Cleanup,
    /// Manage analyst-maintained custom rules stored in the .bltip package.
    Custom {
        #[command(subcommand)]
        command: CustomCommand,
    },
    /// Manage enterprise allowlist entries stored in a .blallow file.
    Allow {
        #[command(subcommand)]
        command: AllowCommand,
    },
    /// Import authorized enterprise intelligence sources.
    Enterprise {
        #[command(subcommand)]
        command: EnterpriseCommand,
    },
    /// Sign or verify declarative heuristic-pack JSON (HMAC, parity with .bltip).
    HeuristicPack {
        #[command(subcommand)]
        command: HeuristicPackCommand,
    },
}

#[derive(Subcommand)]
pub enum HeuristicPackCommand {
    /// Attach payload_sha256 and optional HMAC-SHA256 to a heuristic-pack JSON.
    Sign {
        /// Input heuristic-pack JSON path.
        file: String,
        /// Output path (defaults to overwrite input when omitted).
        #[arg(short, long)]
        output: Option<String>,
        /// Optional HMAC signing key file. Env: BLACKLINK_HPACK_SIGNING_KEY or BLACKLINK_TIP_SIGNING_KEY.
        #[arg(long)]
        signing_key: Option<String>,
    },
    /// Verify heuristic-pack integrity (payload hash + optional HMAC).
    Verify {
        /// Heuristic-pack JSON path.
        file: String,
        /// Optional HMAC verification key file.
        #[arg(long)]
        signing_key: Option<String>,
        /// Require a valid HMAC signature (enterprise gate).
        #[arg(long, default_value_t = false)]
        require_signature: bool,
    },
}

#[derive(Subcommand)]
pub enum CustomCommand {
    /// Add or update a custom rule.
    Add(CustomAddArgs),
    /// Remove a custom rule.
    Remove {
        /// Custom indicator to remove.
        domain: String,
    },
    /// List custom rules.
    List,
}

#[derive(Subcommand)]
pub enum AllowCommand {
    /// Add or update an allowlist entry.
    Add(AllowAddArgs),
    /// Remove an allowlist entry.
    Remove {
        /// Domain, URL, IP, or CIDR to remove.
        indicator: String,
        /// Allowlist file path.
        #[arg(long)]
        file: Option<String>,
    },
    /// List allowlist entries.
    List {
        /// Allowlist file path.
        #[arg(long)]
        file: Option<String>,
    },
}

#[derive(Args)]
pub struct AllowAddArgs {
    /// Domain, URL, IP, or CIDR.
    pub indicator: String,

    /// Allowlist file path.
    #[arg(long)]
    pub file: Option<String>,

    /// Mode: allow / gray.
    #[arg(long, default_value = "allow")]
    pub mode: String,

    /// Maintainer or owning team.
    #[arg(long, default_value = "")]
    pub owner: String,

    /// Expiration time in RFC3339 format.
    #[arg(long)]
    pub expires: Option<String>,

    /// Business reason.
    #[arg(long, default_value = "Confirmed enterprise allowlist entry")]
    pub reason: String,
}

#[derive(Subcommand)]
pub enum EnterpriseCommand {
    /// Update .bltip from a .blsrc enterprise source config.
    Update {
        /// Enterprise source config path.
        #[arg(long)]
        config: String,
    },
}

#[derive(Args)]
pub struct CustomAddArgs {
    /// Domain, URL, IP, CIDR, or pattern.
    pub domain: String,

    /// Threat type: illegal / phishing / malware / redirect / scam / custom.
    #[arg(long, default_value = "custom")]
    pub threat_type: String,

    /// Severity: low / medium / high / critical.
    #[arg(long, default_value = "high")]
    pub severity: String,

    /// Analyst note.
    #[arg(long, default_value = "User maintained rule")]
    pub description: String,

    /// Confidence from 0.0 to 1.0.
    #[arg(long, default_value = "1.0")]
    pub confidence: f32,
}
