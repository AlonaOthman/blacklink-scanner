use crate::model::*;

pub fn generate(report: &ScanReport) -> anyhow::Result<String> {
    let json = serde_json::to_string_pretty(report)?;
    Ok(json)
}
