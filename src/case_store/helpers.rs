//! Internal conversion helpers for case store.
use chrono::{DateTime, Utc};

use crate::model::{DetectionResult, Severity};

use super::types::CaseFindingDiff;

pub(super) fn parse_dt(raw: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(raw)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

pub(super) fn severity_to_str(severity: &Severity) -> &'static str {
    match severity {
        Severity::Low => "Low",
        Severity::Medium => "Medium",
        Severity::High => "High",
        Severity::Critical => "Critical",
    }
}

pub(super) fn severity_from_str(raw: &str) -> Severity {
    match raw {
        "Critical" => Severity::Critical,
        "High" => Severity::High,
        "Medium" => Severity::Medium,
        _ => Severity::Low,
    }
}

pub(super) fn finding_to_diff(f: &DetectionResult) -> CaseFindingDiff {
    CaseFindingDiff {
        fingerprint: f.fingerprint.clone(),
        domain: f.domain.clone(),
        severity: f.severity.clone(),
        status: f.status.clone(),
        matched_rule: f.matched_rule.clone(),
    }
}

/// Prefix for cases produced by continuous monitoring (CLI/GUI/API tick).
pub const MONITOR_CASE_NOTE_PREFIX: &str = "monitor:";

/// Build a stable case note for a monitor-origin autosave.
/// Format: `monitor:<job_id>` or `monitor:<job_id> | <job note>`.
pub fn format_monitor_case_note(job_id: &str, job_note: &str) -> String {
    let id = job_id.trim();
    let extra = job_note.trim();
    if extra.is_empty() {
        format!("{MONITOR_CASE_NOTE_PREFIX}{id}")
    } else {
        format!("{MONITOR_CASE_NOTE_PREFIX}{id} | {extra}")
    }
}

/// True when case note marks continuous-monitoring provenance.
pub fn is_monitor_case_note(note: Option<&str>) -> bool {
    note
        .map(|n| n.trim().starts_with(MONITOR_CASE_NOTE_PREFIX))
        .unwrap_or(false)
}

/// Extract monitor job id from a stamped case note, if present.
pub fn monitor_job_id_from_note(note: Option<&str>) -> Option<&str> {
    let raw = note?.trim();
    let rest = raw.strip_prefix(MONITOR_CASE_NOTE_PREFIX)?;
    let id = rest.split('|').next().unwrap_or(rest).trim();
    if id.is_empty() {
        None
    } else {
        Some(id)
    }
}

