//! Load/compile heuristic packs and match URLs.
use regex::Regex;
use std::path::Path;
use url::Url;

use crate::model::*;

use super::parse::{parse_severity, parse_threat};
use super::sign::verify_heuristic_pack_parsed;
use super::types::{
    CompiledHeuristicPack, CompiledRule, HeuristicPackFile, HeuristicPackLoadOptions,
    HeuristicPackSet, HeuristicPackVerifyReport, MatchKind, HEURISTIC_PACK_SCHEMA,
};

impl HeuristicPackSet {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn load_paths(paths: &[String]) -> anyhow::Result<Self> {
        Self::load_paths_with_options(paths, &HeuristicPackLoadOptions::default())
    }

    pub fn load_paths_with_options(
        paths: &[String],
        options: &HeuristicPackLoadOptions,
    ) -> anyhow::Result<Self> {
        let mut packs = Vec::new();
        for p in paths {
            let path = Path::new(p);
            if !path.exists() {
                anyhow::bail!("heuristic-pack not found: {p}");
            }
            packs.push(CompiledHeuristicPack::load_path_with_options(
                path, options,
            )?);
        }
        Ok(Self { packs })
    }

    pub fn pack_ids(&self) -> Vec<String> {
        self.packs.iter().map(|p| p.id.clone()).collect()
    }

    pub fn rule_count(&self) -> usize {
        self.packs.iter().map(|p| p.rules.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.packs.is_empty()
    }

    /// Integrity summary for policy_audit / operator logs.
    pub fn integrity_summary(&self) -> String {
        if self.packs.is_empty() {
            return "none".into();
        }
        let mut signed_ok = 0usize;
        let mut unsigned = 0usize;
        let mut unchecked = 0usize;
        for p in &self.packs {
            if p.signature_present {
                match p.signature_valid {
                    Some(true) => signed_ok += 1,
                    Some(false) => {} // should not load
                    None => unchecked += 1,
                }
            } else {
                unsigned += 1;
            }
        }
        format!("signed_ok={signed_ok},unsigned={unsigned},sig_unchecked={unchecked}")
    }

    /// First matching pack rule wins (pack order, then rule order).
    pub fn check_url(&self, url: &str) -> Option<DetectionResult> {
        for pack in &self.packs {
            if let Some(hit) = pack.check_url(url) {
                return Some(hit);
            }
        }
        None
    }

    pub fn summary_line(&self) -> String {
        if self.packs.is_empty() {
            return "none".into();
        }
        self.packs
            .iter()
            .map(|p| format!("{}({})", p.id, p.rules.len()))
            .collect::<Vec<_>>()
            .join(",")
    }
}

impl CompiledHeuristicPack {
    pub fn load_path(path: &Path) -> anyhow::Result<Self> {
        Self::load_path_with_options(path, &HeuristicPackLoadOptions::default())
    }

    pub fn load_path_with_options(
        path: &Path,
        options: &HeuristicPackLoadOptions,
    ) -> anyhow::Result<Self> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("read heuristic-pack {}: {}", path.display(), e))?;
        Self::from_str_with_options(&raw, path, options)
    }

    pub fn from_str(raw: &str) -> anyhow::Result<Self> {
        Self::from_str_with_options(
            raw,
            Path::new("<memory>"),
            &HeuristicPackLoadOptions::default(),
        )
    }

    pub fn from_str_with_options(
        raw: &str,
        path: &Path,
        options: &HeuristicPackLoadOptions,
    ) -> anyhow::Result<Self> {
        let file: HeuristicPackFile = serde_json::from_str(raw)
            .map_err(|e| anyhow::anyhow!("parse heuristic-pack JSON: {e}"))?;
        let report = verify_heuristic_pack_parsed(path, &file, options)?;
        if !report.overall_ok {
            let detail = if report.notes.is_empty() {
                "verification failed".to_string()
            } else {
                report.notes.join("; ")
            };
            anyhow::bail!(
                "heuristic-pack integrity check failed for {}: {}",
                path.display(),
                detail
            );
        }
        Self::compile(file, report)
    }

    fn compile(file: HeuristicPackFile, report: HeuristicPackVerifyReport) -> anyhow::Result<Self> {
        if file.schema != HEURISTIC_PACK_SCHEMA {
            anyhow::bail!(
                "unsupported heuristic-pack schema '{}' (expected {})",
                file.schema,
                HEURISTIC_PACK_SCHEMA
            );
        }
        let mut rules = Vec::new();
        for rule in file.rules {
            if rule.pattern.trim().is_empty() || rule.id.trim().is_empty() {
                continue;
            }
            let kind = match rule.match_kind.to_ascii_lowercase().as_str() {
                "contains" | "keyword" | "substr" => {
                    MatchKind::Contains(rule.pattern.to_ascii_lowercase())
                }
                "regex" | "re" => {
                    let re = Regex::new(&rule.pattern).map_err(|e| {
                        anyhow::anyhow!("invalid heuristic-pack regex '{}': {e}", rule.id)
                    })?;
                    MatchKind::Regex(re)
                }
                "host_suffix" | "suffix" | "tld_like" => MatchKind::HostSuffix(
                    rule.pattern
                        .to_ascii_lowercase()
                        .trim_start_matches('.')
                        .to_string(),
                ),
                "host_exact" | "host" | "domain" => {
                    MatchKind::HostExact(rule.pattern.to_ascii_lowercase())
                }
                other => anyhow::bail!(
                    "heuristic-pack rule '{}': unknown match kind '{}'",
                    rule.id,
                    other
                ),
            };
            let threat_type = parse_threat(&rule.threat_type).unwrap_or(ThreatType::Custom);
            let severity = parse_severity(&rule.severity).unwrap_or(Severity::Medium);
            let recommendation = if rule.recommendation.trim().is_empty() {
                format!(
                    "Matched declarative heuristic-pack rule `{}`. Validate destination and business context.",
                    rule.id
                )
            } else {
                rule.recommendation
            };
            rules.push(CompiledRule {
                id: rule.id,
                kind,
                threat_type,
                severity,
                recommendation,
            });
        }
        Ok(Self {
            id: if file.id.is_empty() {
                "unnamed".into()
            } else {
                file.id
            },
            description: file.description,
            payload_sha256: report.payload_sha256,
            signature_present: report.signature_present,
            signature_valid: report.signature_valid,
            rules,
        })
    }

    pub fn check_url(&self, url: &str) -> Option<DetectionResult> {
        let parsed = Url::parse(url).ok();
        let host = parsed
            .as_ref()
            .and_then(|u| u.host_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let url_l = url.to_ascii_lowercase();

        for rule in &self.rules {
            let hit = match &rule.kind {
                MatchKind::Contains(needle) => !needle.is_empty() && url_l.contains(needle),
                MatchKind::Regex(re) => re.is_match(url),
                MatchKind::HostSuffix(suf) => {
                    !host.is_empty()
                        && !suf.is_empty()
                        && (host == *suf || host.ends_with(&format!(".{suf}")))
                }
                MatchKind::HostExact(exact) => host == *exact,
            };
            if !hit {
                continue;
            }
            let domain = if host.is_empty() {
                url.to_string()
            } else {
                host.clone()
            };
            let mut result = DetectionResult::with_context(
                domain,
                rule.threat_type.clone(),
                rule.severity.clone(),
                format!("heuristic-pack:{}: {}", self.id, rule.id),
                rule.recommendation.clone(),
            );
            result.explanations.push(format!(
                "Raised by declarative heuristic-pack `{}` rule `{}`.",
                self.id, rule.id
            ));
            return Some(result);
        }
        None
    }
}
