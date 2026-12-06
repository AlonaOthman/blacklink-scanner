//! `.blbase` scan baseline save/compare for IR change highlighting.
//!
//! Baseline IO is offline-friendly; live crawl budgets still come from `crate::resource`.

use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;

use crate::model::{BaselineDiff, ScanReport};

const BASELINE_MAGIC: &str = "BLACKLINK-SCAN-BASELINE";
const BASELINE_SCHEMA: &str = "blacklink.baseline.v1";
const BASELINE_EXTENSION: &str = "blbase";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanBaseline {
    pub magic: String,
    pub schema: String,
    pub target: String,
    pub generated_at: DateTime<Utc>,
    pub external_links: Vec<String>,
    pub suspicious_domains: Vec<String>,
}

impl ScanBaseline {
    pub fn from_report(report: &ScanReport) -> Self {
        Self {
            magic: BASELINE_MAGIC.to_string(),
            schema: BASELINE_SCHEMA.to_string(),
            target: report.target.clone(),
            generated_at: Utc::now(),
            external_links: sorted_unique(report.observed_external_links.iter().cloned()),
            suspicious_domains: sorted_unique(
                report
                    .suspicious_domains
                    .iter()
                    .map(|finding| finding.domain.clone()),
            ),
        }
    }
}

pub fn compare_report(report: &ScanReport, path: &str) -> Result<BaselineDiff> {
    let baseline = load(path)?;

    let baseline_external = baseline
        .external_links
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let current_external = report
        .observed_external_links
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();

    let baseline_suspicious = baseline
        .suspicious_domains
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let current_suspicious = report
        .suspicious_domains
        .iter()
        .map(|finding| finding.domain.clone())
        .collect::<BTreeSet<_>>();

    Ok(BaselineDiff {
        baseline_path: path.to_string(),
        baseline_generated_at: baseline.generated_at,
        new_external_links: current_external
            .difference(&baseline_external)
            .cloned()
            .collect(),
        removed_external_links: baseline_external
            .difference(&current_external)
            .cloned()
            .collect(),
        new_suspicious_domains: current_suspicious
            .difference(&baseline_suspicious)
            .cloned()
            .collect(),
        removed_suspicious_domains: baseline_suspicious
            .difference(&current_suspicious)
            .cloned()
            .collect(),
    })
}

pub fn save_report(report: &ScanReport, path: &str) -> Result<()> {
    ensure_baseline_extension(path)?;
    if let Some(parent) = Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let baseline = ScanBaseline::from_report(report);
    let content = serde_json::to_vec_pretty(&baseline)?;
    std::fs::write(path, content)?;
    Ok(())
}

pub fn load(path: &str) -> Result<ScanBaseline> {
    ensure_baseline_extension(path)?;
    let content = std::fs::read(path)?;
    let baseline: ScanBaseline = serde_json::from_slice(&content)?;
    if baseline.magic != BASELINE_MAGIC || baseline.schema != BASELINE_SCHEMA {
        anyhow::bail!("Unsupported BlackLink baseline file");
    }
    Ok(baseline)
}

fn ensure_baseline_extension(path: &str) -> Result<()> {
    let extension = Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    if extension != BASELINE_EXTENSION {
        anyhow::bail!(
            "BlackLink scan baseline must use the .{} extension",
            BASELINE_EXTENSION
        );
    }

    Ok(())
}

fn sorted_unique(values: impl Iterator<Item = String>) -> Vec<String> {
    values.collect::<BTreeSet<_>>().into_iter().collect()
}
