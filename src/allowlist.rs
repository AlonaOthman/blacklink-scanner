//! Enterprise `.blallow` allowlist (domain/URL/IP/CIDR/regex) with reason/owner/expiry.
//!
//! Applied at scan time before threat match; shared by CLI/GUI/data allow commands.

use anyhow::Result;
use chrono::{DateTime, Utc};
use ipnet::IpNet;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use std::path::Path;
use url::Url;

const ALLOWLIST_MAGIC: &str = "BLACKLINK-ALLOWLIST";
const ALLOWLIST_SCHEMA: &str = "blacklink.allowlist.v1";
const ALLOWLIST_EXTENSION: &str = "blallow";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllowlistPackage {
    pub magic: String,
    pub schema: String,
    pub generated_at: DateTime<Utc>,
    pub entries: Vec<AllowEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllowEntry {
    pub value: String,
    pub indicator_type: String,
    #[serde(default = "default_allow_mode")]
    pub mode: String,
    pub reason: String,
    #[serde(default)]
    pub owner: String,
    pub added_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default)]
pub struct Allowlist {
    entries: Vec<AllowEntry>,
}

impl Allowlist {
    pub fn empty() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn load(path: &str) -> Result<Self> {
        ensure_allowlist_extension(path)?;
        if !Path::new(path).exists() {
            return Ok(Self::empty());
        }

        let content = std::fs::read(path)?;
        let package: AllowlistPackage = serde_json::from_slice(&content)?;
        if package.magic != ALLOWLIST_MAGIC || package.schema != ALLOWLIST_SCHEMA {
            anyhow::bail!("Unsupported BlackLink allowlist file");
        }

        Ok(Self {
            entries: package.entries,
        })
    }

    pub fn save(&self, path: &str) -> Result<()> {
        ensure_allowlist_extension(path)?;
        if let Some(parent) = Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }

        let package = AllowlistPackage {
            magic: ALLOWLIST_MAGIC.to_string(),
            schema: ALLOWLIST_SCHEMA.to_string(),
            generated_at: Utc::now(),
            entries: self.entries.clone(),
        };
        std::fs::write(path, serde_json::to_vec_pretty(&package)?)?;
        Ok(())
    }

    pub fn entries(&self) -> &[AllowEntry] {
        &self.entries
    }

    pub fn add_or_update_with(
        &mut self,
        value: &str,
        mode: &str,
        reason: &str,
        owner: &str,
        expires_at: Option<DateTime<Utc>>,
    ) {
        let normalized = normalize_allow_value(value);
        let indicator_type = indicator_type_for_value(&normalized).to_string();

        self.entries.retain(|entry| entry.value != normalized);
        self.entries.push(AllowEntry {
            value: normalized,
            indicator_type,
            mode: normalize_mode(mode),
            reason: reason.to_string(),
            owner: owner.to_string(),
            added_at: Utc::now(),
            expires_at,
        });
        self.entries.sort_by(|a, b| a.value.cmp(&b.value));
    }

    pub fn remove(&mut self, value: &str) -> bool {
        let normalized = normalize_allow_value(value);
        let before = self.entries.len();
        self.entries.retain(|entry| entry.value != normalized);
        self.entries.len() != before
    }

    pub fn match_url(&self, raw_url: &str) -> Option<&AllowEntry> {
        let parsed = Url::parse(raw_url).ok()?;
        let normalized_url = normalize_url(&parsed);
        let host = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
        let host_ip = host.parse::<IpAddr>().ok();
        let now = Utc::now();

        self.entries
            .iter()
            .find(|entry| match entry.indicator_type.as_str() {
                _ if entry
                    .expires_at
                    .map(|expires| expires <= now)
                    .unwrap_or(false) =>
                {
                    false
                }
                "url" => normalize_allow_value(&entry.value) == normalized_url,
                "domain" => domain_matches(&host, &entry.value),
                "ip" => host_ip
                    .map(|ip| entry.value.parse::<IpAddr>().ok() == Some(ip))
                    .unwrap_or(false),
                "cidr" => host_ip
                    .and_then(|ip| {
                        entry
                            .value
                            .parse::<IpNet>()
                            .ok()
                            .map(|range| range.contains(&ip))
                    })
                    .unwrap_or(false),
                "regex" => Regex::new(entry.value.strip_prefix("REGEX:").unwrap_or(&entry.value))
                    .map(|regex| regex.is_match(raw_url))
                    .unwrap_or(false),
                _ => false,
            })
    }
}

pub fn default_allowlist_path() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join("allowlist.blallow")))
        .unwrap_or_else(|| Path::new("allowlist.blallow").to_path_buf())
        .to_string_lossy()
        .to_string()
}

fn ensure_allowlist_extension(path: &str) -> Result<()> {
    let extension = Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    if extension != ALLOWLIST_EXTENSION {
        anyhow::bail!(
            "BlackLink allowlist must use the .{} extension",
            ALLOWLIST_EXTENSION
        );
    }

    Ok(())
}

fn normalize_allow_value(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.to_ascii_lowercase().starts_with("regex:") {
        return format!("REGEX:{}", trimmed.get(6..).unwrap_or_default().trim());
    }

    if let Ok(url) = Url::parse(trimmed) {
        return normalize_url(&url);
    }

    trimmed
        .trim_matches('"')
        .trim_matches('\'')
        .trim_matches('.')
        .to_ascii_lowercase()
}

fn normalize_url(url: &Url) -> String {
    let mut normalized = url.clone();
    normalized.set_fragment(None);
    normalized.to_string()
}

fn indicator_type_for_value(value: &str) -> &'static str {
    if value.to_ascii_lowercase().starts_with("regex:") {
        "regex"
    } else if value.parse::<IpAddr>().is_ok() {
        "ip"
    } else if value.parse::<IpNet>().is_ok() {
        "cidr"
    } else if Url::parse(value).is_ok() {
        "url"
    } else {
        "domain"
    }
}

fn default_allow_mode() -> String {
    "allow".to_string()
}

fn normalize_mode(mode: &str) -> String {
    match mode.to_ascii_lowercase().as_str() {
        "gray" | "grey" | "graylist" | "greylist" => "gray".to_string(),
        _ => "allow".to_string(),
    }
}

fn domain_matches(host: &str, value: &str) -> bool {
    let value = value.trim().trim_start_matches("*.").to_ascii_lowercase();
    host == value || host.ends_with(&format!(".{}", value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_matches_domain_suffixes() {
        let mut allowlist = Allowlist::empty();
        allowlist.add_or_update_with("trusted.example", "allow", "business partner", "", None);

        assert!(allowlist
            .match_url("https://cdn.trusted.example/script.js")
            .is_some());
        assert!(allowlist
            .match_url("https://untrusted.example/script.js")
            .is_none());
    }

    #[test]
    fn allowlist_matches_exact_urls_without_fragments() {
        let mut allowlist = Allowlist::empty();
        allowlist.add_or_update_with(
            "https://example.com/path?a=1#frag",
            "allow",
            "known link",
            "",
            None,
        );

        assert!(allowlist
            .match_url("https://example.com/path?a=1#other")
            .is_some());
        assert!(allowlist
            .match_url("https://example.com/path?a=2")
            .is_none());
    }
}
