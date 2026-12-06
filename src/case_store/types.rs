//! Case store data types and portable pack schema.
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::model::{FindingStatus, ScanReport, Severity};

pub(super) const CASE_SCHEMA: &str = "blacklink.case.v1";
/// Portable IR case handoff package schema (`.blcase` JSON).
pub const CASE_PACK_SCHEMA: &str = "blacklink.case-pack.v1";

/// Portable case package for offline IR handoff (CLI/GUI parity).
/// File extension: `.blcase` (pretty JSON). Also accepts bare CaseRecord JSON on import.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CasePack {
    pub schema: String,
    pub exported_at: DateTime<Utc>,
    pub tool_version: String,
    pub case: CaseRecord,
}

impl CasePack {
    pub fn from_record(record: CaseRecord) -> Self {
        Self {
            schema: CASE_PACK_SCHEMA.to_string(),
            exported_at: Utc::now(),
            tool_version: env!("CARGO_PKG_VERSION").to_string(),
            case: record,
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.schema != CASE_PACK_SCHEMA && !self.schema.starts_with("blacklink.case-pack.") {
            anyhow::bail!(
                "unsupported case pack schema `{}` (expected {} or blacklink.case-pack.*)",
                self.schema,
                CASE_PACK_SCHEMA
            );
        }
        if self.case.summary.id.trim().is_empty() {
            anyhow::bail!("case pack missing case id");
        }
        if self.case.report.schema_version.trim().is_empty() {
            // tolerate older fixtures without schema_version on report
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaseSummary {
    pub id: String,
    pub target: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub duration_secs: f64,
    pub total_pages: usize,
    pub total_findings: usize,
    pub open_findings: usize,
    pub overall_severity: Severity,
    pub profile: Option<String>,
    pub note: Option<String>,
}

impl CaseSummary {
    /// True when this case was stamped by continuous monitoring.
    pub fn is_monitor_origin(&self) -> bool {
        super::helpers::is_monitor_case_note(self.note.as_deref())
    }

    /// Monitor job id from stamped note (`monitor:<job_id>`), if any.
    pub fn monitor_job_id(&self) -> Option<&str> {
        super::helpers::monitor_job_id_from_note(self.note.as_deref())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaseRecord {
    pub summary: CaseSummary,
    pub report: ScanReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaseFindingDiff {
    pub fingerprint: String,
    pub domain: String,
    pub severity: Severity,
    pub status: FindingStatus,
    pub matched_rule: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaseDiff {
    pub left_id: String,
    pub right_id: String,
    pub left_target: String,
    pub right_target: String,
    pub added: Vec<CaseFindingDiff>,
    pub removed: Vec<CaseFindingDiff>,
    pub changed: Vec<CaseFindingChange>,
    pub unchanged_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaseFindingChange {
    pub fingerprint: String,
    pub domain: String,
    pub left_severity: Severity,
    pub right_severity: Severity,
    pub left_status: FindingStatus,
    pub right_status: FindingStatus,
    pub left_rule: String,
    pub right_rule: String,
}
