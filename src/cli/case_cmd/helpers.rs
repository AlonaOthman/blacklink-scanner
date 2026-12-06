//! Shared parsers for case CLI subcommands.
use crate::model::FindingStatus;

pub(super) fn parse_severity(raw: &str) -> anyhow::Result<crate::model::Severity> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "low" | "l" => Ok(crate::model::Severity::Low),
        "medium" | "med" | "m" => Ok(crate::model::Severity::Medium),
        "high" | "h" => Ok(crate::model::Severity::High),
        "critical" | "crit" | "c" => Ok(crate::model::Severity::Critical),
        other => anyhow::bail!("invalid severity `{other}` (low|medium|high|critical)"),
    }
}

pub(super) fn parse_finding_status(raw: &str) -> anyhow::Result<FindingStatus> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "open" | "o" => Ok(FindingStatus::Open),
        "confirmed" | "c" | "confirm" => Ok(FindingStatus::Confirmed),
        "false_positive" | "false-positive" | "falsepositive" | "fp" | "f" => {
            Ok(FindingStatus::FalsePositive)
        }
        "suppressed" | "s" | "suppress" => Ok(FindingStatus::Suppressed),
        other => anyhow::bail!(
            "invalid finding status `{other}` (open|confirmed|false_positive|suppressed)"
        ),
    }
}
