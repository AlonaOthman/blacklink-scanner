//! Case/history CLI args.
use clap::{Args, Subcommand};

#[derive(Args)]
pub struct CaseArgs {
    #[command(subcommand)]
    pub command: CaseCommand,
}

#[derive(Subcommand)]
pub enum CaseCommand {
    /// List recent cases from the local SQLite store.
    List {
        /// Maximum rows.
        #[arg(long, default_value = "20")]
        limit: usize,
        /// Only monitor-origin cases (note=monitor:<job_id>; GUI History filter parity).
        #[arg(long = "monitor-only", default_value_t = false)]
        monitor_only: bool,
    },
    /// Show one case summary and key findings.
    Show {
        /// Case id (from `case list`).
        id: String,
    },
    /// List findings for a case with optional placement filters (GUI Findings parity).
    Findings {
        /// Case id.
        id: String,
        /// Output format: text (default) or json.
        #[arg(long, default_value = "text")]
        format: String,
        /// Only findings currently in this status (open|confirmed|fp|suppressed).
        #[arg(long)]
        only_status: Option<String>,
        /// Free-text contains filter against domain/rule/fingerprint/threat type/source.
        #[arg(long)]
        contains: Option<String>,
        /// Only findings with at least one non-visible occurrence.
        #[arg(long)]
        hidden_only: bool,
        /// Only findings from injection/obfuscation sources.
        #[arg(long)]
        injection_only: bool,
        /// Only findings whose evidence source_tag contains this substring (e.g. js-chunk, server-injection).
        #[arg(long = "source-tag")]
        source_tag: Option<String>,
        /// Minimum severity (low|medium|high|critical).
        #[arg(long)]
        min_severity: Option<String>,
        /// Maximum rows in text mode.
        #[arg(long, default_value = "100")]
        limit: usize,
        /// Include full evidence timeline lines (text) / timeline array (json).
        #[arg(long, default_value_t = false)]
        timeline: bool,
        /// Max timeline steps per finding in text mode (0 = all when --timeline).
        #[arg(long, default_value = "8")]
        timeline_limit: usize,
    },
    /// Show review-ordered evidence timeline for one finding (or first match).
    /// Parity with GUI Findings evidence timeline pane.
    Evidence {
        /// Case id.
        id: String,
        /// Finding fingerprint (preferred) or domain substring.
        #[arg(long)]
        fingerprint: Option<String>,
        /// Free-text contains filter when fingerprint is omitted.
        #[arg(long)]
        contains: Option<String>,
        /// Output format: text (default) or json.
        #[arg(long, default_value = "text")]
        format: String,
        /// Maximum timeline steps (0 = all).
        #[arg(long, default_value = "0")]
        limit: usize,
        /// Only findings with at least one non-visible occurrence.
        #[arg(long)]
        hidden_only: bool,
        /// Only findings from injection/obfuscation sources.
        #[arg(long)]
        injection_only: bool,
        /// Only findings whose evidence source_tag contains this substring.
        #[arg(long = "source-tag")]
        source_tag: Option<String>,
    },
    /// Export IOC domains/URLs from filtered findings (GUI Findings queue parity).
    Iocs {
        /// Case id.
        id: String,
        /// Output format: text (default), json, csv, domains, urls.
        #[arg(long, default_value = "text")]
        format: String,
        /// Only findings currently in this status (open|confirmed|fp|suppressed).
        #[arg(long)]
        only_status: Option<String>,
        /// Free-text contains filter against domain/rule/fingerprint/threat type/source.
        #[arg(long)]
        contains: Option<String>,
        /// Only findings with at least one non-visible occurrence.
        #[arg(long)]
        hidden_only: bool,
        /// Only findings from injection/obfuscation sources.
        #[arg(long)]
        injection_only: bool,
        /// Only findings whose evidence source_tag contains this substring (e.g. js-chunk, server-injection).
        #[arg(long = "source-tag")]
        source_tag: Option<String>,
        /// Minimum severity (low|medium|high|critical).
        #[arg(long)]
        min_severity: Option<String>,
        /// Write output to file instead of stdout.
        #[arg(short, long)]
        output: Option<String>,
    },
    /// Show external asset inventory for a case (hosts/URLs/findings).
    Inventory {
        /// Case id.
        id: String,
        /// Output format: text (default) or json.
        #[arg(long, default_value = "text")]
        format: String,
        /// Maximum hosts to print in text mode.
        #[arg(long, default_value = "50")]
        limit: usize,
        /// Only hosts with related findings.
        #[arg(long)]
        suspicious_only: bool,
    },
    /// Set or update the analyst note on a case.
    Note {
        /// Case id.
        id: String,
        /// Note text.
        note: String,
    },
    /// Export a case by path extension: `.json` (CaseRecord), `.blcase`, `.sarif`, `.html`, `.md`.
    Export {
        /// Case id.
        id: String,
        /// Output path (extension selects format: json|blcase|sarif|html|md).
        #[arg(short, long)]
        output: String,
    },
    /// Export a portable IR case pack (`.blcase` = blacklink.case-pack.v1).
    ExportPack {
        /// Case id.
        id: String,
        /// Output path (recommend `*.blcase`).
        #[arg(short, long)]
        output: String,
    },
    /// Import a `.blcase` pack (or bare CaseRecord JSON) into the local case DB.
    ImportPack {
        /// Path to `.blcase` or JSON case file.
        path: String,
    },
    /// Delete a case.
    Delete {
        /// Case id.
        id: String,
    },
    /// Compare two cases by finding fingerprint.
    Compare {
        /// Left case id (baseline).
        left: String,
        /// Right case id (candidate).
        right: String,
        /// Output format: text (default) or json.
        #[arg(long, default_value = "text")]
        format: String,
    },
    /// Triage one finding inside a case by fingerprint (or domain fallback).
    Triage {
        /// Case id.
        id: String,
        /// Finding fingerprint (preferred) or domain.
        fingerprint: String,
        /// New status: open|confirmed|false_positive|suppressed (aliases: fp, false-positive).
        #[arg(long)]
        status: Option<String>,
        /// Optional analyst note for the finding.
        #[arg(long)]
        note: Option<String>,
    },
    /// Bulk-triage findings in a case (fingerprints file and/or status/search filters).
    BulkTriage {
        /// Case id.
        id: String,
        /// New status: open|confirmed|false_positive|suppressed (required unless only notes).
        #[arg(long)]
        status: Option<String>,
        /// Optional analyst note applied to each matched finding.
        #[arg(long)]
        note: Option<String>,
        /// Only findings currently in this status (open|confirmed|fp|suppressed).
        #[arg(long)]
        only_status: Option<String>,
        /// Free-text contains filter against domain/rule/fingerprint/threat type.
        #[arg(long)]
        contains: Option<String>,
        /// Only findings with at least one non-visible occurrence (SEO hide / script context).
        #[arg(long)]
        hidden_only: bool,
        /// Only findings from injection/obfuscation sources (comment/server/js-obfuscated/json/srcdoc).
        #[arg(long)]
        injection_only: bool,
        /// Only findings whose evidence source_tag contains this substring (e.g. js-chunk, server-injection).
        #[arg(long = "source-tag")]
        source_tag: Option<String>,
        /// Minimum severity (low|medium|high|critical).
        #[arg(long)]
        min_severity: Option<String>,
        /// Optional file with one fingerprint or domain per line (# comments allowed).
        #[arg(long)]
        from_file: Option<String>,
        /// Explicit fingerprint/domain selectors (repeatable).
        #[arg(long = "fp")]
        fingerprints: Vec<String>,
    },
    /// Show case database path and count.
    Status,
}
