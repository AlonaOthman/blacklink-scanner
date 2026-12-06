//! Authorized enterprise intelligence source import (`.blsrc` → local package entries).
//!
//! Network fetches are operator-triggered; package integrity still follows tip/HMAC policy.

use anyhow::Result;
use chrono::Utc;
use reqwest::header::{ACCEPT, AUTHORIZATION};
use serde::{Deserialize, Serialize};

use crate::detector::blacklist::BlacklistEntry;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnterpriseSourceConfig {
    pub sources: Vec<EnterpriseSource>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnterpriseSource {
    pub name: String,
    pub url: String,
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default)]
    pub token_env: Option<String>,
    #[serde(default = "default_indicator_field")]
    pub indicator_field: String,
    #[serde(default = "default_indicator_type")]
    pub indicator_type: String,
    #[serde(default = "default_threat_type")]
    pub threat_type: String,
    #[serde(default = "default_severity")]
    pub severity: String,
    #[serde(default = "default_confidence")]
    pub confidence: f32,
}

pub async fn fetch_enterprise_entries(
    config_path: &str,
) -> Result<Vec<(String, Vec<BlacklistEntry>)>> {
    let content = std::fs::read_to_string(config_path)?;
    let config: EnterpriseSourceConfig = serde_json::from_str(&content)?;
    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(8))
        .timeout(std::time::Duration::from_secs(45))
        .user_agent("BlackLink-Scanner/1.0")
        .build()?;

    let mut all = Vec::new();
    for source in config.sources {
        let mut request = client
            .get(&source.url)
            .header(ACCEPT, "application/json,text/plain,*/*");
        if let Some(env_name) = &source.token_env {
            if let Ok(token) = std::env::var(env_name) {
                request = request.header(AUTHORIZATION, format!("Bearer {}", token));
            }
        }

        let response = request.send().await?;
        if !response.status().is_success() {
            anyhow::bail!("{} HTTP {}", source.name, response.status());
        }
        let text = response.text().await?;
        let indicators = parse_indicators(&source, &text)?;
        let entries = indicators
            .into_iter()
            .map(|indicator| BlacklistEntry {
                domain: indicator,
                indicator_type: source.indicator_type.clone(),
                threat_type: source.threat_type.clone(),
                severity: source.severity.clone(),
                description: format!("Enterprise source {}", source.name),
                source: source.name.clone(),
                added_at: Utc::now(),
                expires_at: None,
                confidence: source.confidence.clamp(0.0, 1.0),
            })
            .collect::<Vec<_>>();
        all.push((source.name, entries));
    }

    Ok(all)
}

fn parse_indicators(source: &EnterpriseSource, text: &str) -> Result<Vec<String>> {
    let mut indicators: Vec<String> = match source.format.as_str() {
        "json-array" => {
            let value: serde_json::Value = serde_json::from_str(text)?;
            value
                .as_array()
                .unwrap_or(&Vec::new())
                .iter()
                .filter_map(|item| {
                    if item.is_string() {
                        item.as_str().map(ToString::to_string)
                    } else {
                        item.get(&source.indicator_field)
                            .and_then(|v| v.as_str())
                            .map(ToString::to_string)
                    }
                })
                .collect()
        }
        "csv" => text
            .lines()
            .filter_map(|line| line.split(',').next())
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(ToString::to_string)
            .collect(),
        _ => text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(ToString::to_string)
            .collect(),
    };

    indicators.sort();
    indicators.dedup();
    Ok(indicators)
}

fn default_format() -> String {
    "text".to_string()
}

fn default_indicator_field() -> String {
    "indicator".to_string()
}

fn default_indicator_type() -> String {
    "domain".to_string()
}

fn default_threat_type() -> String {
    "custom".to_string()
}

fn default_severity() -> String {
    "high".to_string()
}

fn default_confidence() -> f32 {
    0.85
}
