//! Portable .blcase IO, report diff, and scan autosave.
use anyhow::{Context, Result};
use std::path::Path;

use crate::model::{DetectionResult, ScanReport};

use super::helpers::finding_to_diff;
use super::store::CaseStore;
use super::types::{CaseDiff, CaseFindingChange, CasePack, CaseRecord, CaseSummary, CASE_PACK_SCHEMA};

/// Write CasePack JSON to path (creates parent dirs).
pub fn write_case_pack(pack: &CasePack, path: &Path) -> Result<()> {
    pack.validate()?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let json = serde_json::to_string_pretty(pack).context("serialize case pack")?;
    std::fs::write(path, json).with_context(|| format!("write case pack {}", path.display()))?;
    Ok(())
}

/// Read `.blcase` CasePack, or bare `CaseRecord` JSON (wrapped on the fly).
pub fn read_case_pack(path: &Path) -> Result<CasePack> {
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("read case pack {}", path.display()))?;
    // Prefer CasePack envelope.
    if let Ok(pack) = serde_json::from_str::<CasePack>(&raw) {
        if pack.schema == CASE_PACK_SCHEMA || pack.schema.starts_with("blacklink.case-pack.") {
            pack.validate()?;
            return Ok(pack);
        }
    }
    // Fall back to legacy bare CaseRecord export (`case export -o *.json`).
    if let Ok(record) = serde_json::from_str::<CaseRecord>(&raw) {
        let pack = CasePack::from_record(record);
        pack.validate()?;
        return Ok(pack);
    }
    // Last: nested `{ "case": ... }` without matching schema field fully.
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
        if let Some(case_v) = v.get("case") {
            let record: CaseRecord =
                serde_json::from_value(case_v.clone()).context("parse nested case object")?;
            let mut pack = CasePack::from_record(record);
            if let Some(s) = v.get("schema").and_then(|x| x.as_str()) {
                pack.schema = s.to_string();
            }
            pack.validate()?;
            return Ok(pack);
        }
    }
    anyhow::bail!(
        "unrecognized case pack format in {} (expected {} or CaseRecord JSON)",
        path.display(),
        CASE_PACK_SCHEMA
    )
}

/// True when path looks like a portable case pack.
pub fn path_looks_like_blcase(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("blcase"))
        .unwrap_or(false)
}

pub fn diff_reports(
    left_id: &str,
    right_id: &str,
    left: &ScanReport,
    right: &ScanReport,
) -> CaseDiff {
    use std::collections::BTreeMap;

    let left_map: BTreeMap<String, DetectionResult> = left
        .suspicious_domains
        .iter()
        .cloned()
        .map(|mut f| {
            f.ensure_fingerprint();
            (f.fingerprint.clone(), f)
        })
        .collect();
    let right_map: BTreeMap<String, DetectionResult> = right
        .suspicious_domains
        .iter()
        .cloned()
        .map(|mut f| {
            f.ensure_fingerprint();
            (f.fingerprint.clone(), f)
        })
        .collect();

    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut changed = Vec::new();
    let mut unchanged_count = 0usize;

    for (fp, rf) in &right_map {
        match left_map.get(fp) {
            None => added.push(finding_to_diff(rf)),
            Some(lf) => {
                if lf.severity != rf.severity
                    || lf.status != rf.status
                    || lf.matched_rule != rf.matched_rule
                {
                    changed.push(CaseFindingChange {
                        fingerprint: fp.clone(),
                        domain: rf.domain.clone(),
                        left_severity: lf.severity.clone(),
                        right_severity: rf.severity.clone(),
                        left_status: lf.status.clone(),
                        right_status: rf.status.clone(),
                        left_rule: lf.matched_rule.clone(),
                        right_rule: rf.matched_rule.clone(),
                    });
                } else {
                    unchanged_count += 1;
                }
            }
        }
    }
    for (fp, lf) in &left_map {
        if !right_map.contains_key(fp) {
            removed.push(finding_to_diff(lf));
        }
    }

    added.sort_by(|a, b| b.severity.cmp(&a.severity).then(a.domain.cmp(&b.domain)));
    removed.sort_by(|a, b| b.severity.cmp(&a.severity).then(a.domain.cmp(&b.domain)));
    changed.sort_by(|a, b| a.domain.cmp(&b.domain));

    CaseDiff {
        left_id: left_id.to_string(),
        right_id: right_id.to_string(),
        left_target: left.target.clone(),
        right_target: right.target.clone(),
        added,
        removed,
        changed,
        unchanged_count,
    }
}

/// Best-effort auto-save used by ScanService; never fails the scan itself.
pub fn autosave_report(report: &ScanReport) -> Option<CaseSummary> {
    match CaseStore::open_default() {
        Ok(store) => match store.save_report(report, None) {
            Ok(summary) => {
                tracing::info!("case saved: {} ({})", summary.id, store.path().display());
                Some(summary)
            }
            Err(e) => {
                tracing::warn!("failed to save case history: {e}");
                None
            }
        },
        Err(e) => {
            tracing::warn!("failed to open case store: {e}");
            None
        }
    }
}
