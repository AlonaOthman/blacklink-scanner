//! Named heuristic modules (Phase 4 plugin boundary).
//!
//! Detection-as-code with stable module IDs for:
//! - selective enable/disable (CLI/GUI/profile)
//! - policy_audit reproducibility
//! - future external plugin packs without changing core pipeline wiring
//!
//! Modules are pure URL/context checks (no network). Placement heuristics
//! (hidden external without intel) live in detector::mod and share the same
//! master enable switch.

use serde::{Deserialize, Serialize};

/// Stable heuristic module identifiers (snake_case, API-stable).
pub const MODULE_IDS: &[&str] = &[
    "suspicious_tld",
    "direct_ip",
    "long_domain",
    "high_entropy",
    "suspicious_port",
    "userinfo",
    "url_obfuscation",
    "suspicious_keywords",
    "placement",
];

/// Configuration for which built-in heuristic modules are active.
///
/// When `master` is false, no heuristic modules run (parity with historical
/// `enable_heuristic = false` / `--no-heuristic`).
/// When `enabled` is empty, all known modules are treated as enabled (default).
/// When non-empty, only listed module IDs run (intersection with known modules).
/// `disabled` always wins over `enabled` for a given module ID.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HeuristicModules {
    /// Master switch (maps to DetectConfig.enable_heuristic for compatibility).
    #[serde(default = "default_true")]
    pub master: bool,
    /// Explicit allow-list of module IDs. Empty = all modules allowed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enabled: Vec<String>,
    /// Explicit deny-list of module IDs (wins over enabled).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled: Vec<String>,
}

fn default_true() -> bool {
    true
}

impl Default for HeuristicModules {
    fn default() -> Self {
        Self {
            master: true,
            enabled: Vec::new(),
            disabled: Vec::new(),
        }
    }
}

impl HeuristicModules {
    pub fn all_enabled() -> Self {
        Self::default()
    }

    pub fn none() -> Self {
        Self {
            master: false,
            enabled: Vec::new(),
            disabled: Vec::new(),
        }
    }

    /// Parse comma/space/semicolon separated module IDs; invalid IDs are ignored
    /// and returned for operator feedback.
    pub fn parse_module_list(raw: &str) -> (Vec<String>, Vec<String>) {
        let mut ok = Vec::new();
        let mut bad = Vec::new();
        for part in raw
            .split([',', ';', ' ', '\n', '\r', '\t'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let id = normalize_module_id(part);
            if is_known_module(&id) {
                if !ok.iter().any(|e: &String| e == &id) {
                    ok.push(id);
                }
            } else if !bad.iter().any(|e: &String| e == part) {
                bad.push(part.to_string());
            }
        }
        (ok, bad)
    }

    pub fn with_enabled_list(mut self, ids: Vec<String>) -> Self {
        self.enabled = ids;
        self
    }

    pub fn with_disabled_list(mut self, ids: Vec<String>) -> Self {
        self.disabled = ids;
        self
    }

    pub fn set_master(&mut self, on: bool) {
        self.master = on;
    }

    /// Whether any heuristic path should run at all.
    pub fn is_master_on(&self) -> bool {
        self.master
    }

    /// Whether a specific named module may fire.
    pub fn is_enabled(&self, module_id: &str) -> bool {
        if !self.master {
            return false;
        }
        let id = normalize_module_id(module_id);
        if !is_known_module(&id) {
            return false;
        }
        if self.disabled.iter().any(|d| normalize_module_id(d) == id) {
            return false;
        }
        if self.enabled.is_empty() {
            return true;
        }
        self.enabled.iter().any(|e| normalize_module_id(e) == id)
    }

    /// Compact summary for policy_audit / terminal / GUI (sorted unique active IDs).
    pub fn active_module_ids(&self) -> Vec<String> {
        if !self.master {
            return Vec::new();
        }
        MODULE_IDS
            .iter()
            .filter(|id| self.is_enabled(id))
            .map(|s| (*s).to_string())
            .collect()
    }

    /// Human-readable policy line, e.g. `all` or `tld,direct_ip,-keywords`.
    pub fn summary_line(&self) -> String {
        if !self.master {
            return "off".to_string();
        }
        let active = self.active_module_ids();
        if active.len() == MODULE_IDS.len() && self.disabled.is_empty() && self.enabled.is_empty() {
            return "all".to_string();
        }
        if active.is_empty() {
            return "none".to_string();
        }
        active.join(",")
    }

    /// Sync legacy boolean into master (and vice versa for DetectConfig).
    pub fn from_legacy_enable(enable: bool) -> Self {
        let mut m = Self::default();
        m.master = enable;
        m
    }
}

pub fn normalize_module_id(raw: &str) -> String {
    let s = raw.trim().to_ascii_lowercase().replace('-', "_");
    match s.as_str() {
        "tld" | "suspicious_tlds" => "suspicious_tld".into(),
        "ip" | "direct_ip_url" => "direct_ip".into(),
        "entropy" | "dga" => "high_entropy".into(),
        "long" | "long_label" => "long_domain".into(),
        "port" | "ports" => "suspicious_port".into(),
        "user_info" | "userinfo_obfuscation" | "phishing_userinfo" => "userinfo".into(),
        "obfuscation" | "url_obfusc" | "percent" => "url_obfuscation".into(),
        "keywords" | "keyword" | "seo_keywords" => "suspicious_keywords".into(),
        "hidden" | "placement_hidden" | "hidden_external" => "placement".into(),
        other => other.to_string(),
    }
}

pub fn is_known_module(id: &str) -> bool {
    let n = normalize_module_id(id);
    MODULE_IDS.iter().any(|k| *k == n)
}

pub fn module_label_zh(id: &str) -> &'static str {
    match normalize_module_id(id).as_str() {
        "suspicious_tld" => "可疑 TLD",
        "direct_ip" => "直连 IP",
        "long_domain" => "超长域名标签",
        "high_entropy" => "高熵域名",
        "suspicious_port" => "可疑端口",
        "userinfo" => "URL 用户信息伪装",
        "url_obfuscation" => "URL 混淆编码",
        "suspicious_keywords" => "可疑关键词",
        "placement" => "隐藏/注入位置",
        _ => "未知模块",
    }
}

pub fn module_label_en(id: &str) -> &'static str {
    match normalize_module_id(id).as_str() {
        "suspicious_tld" => "Suspicious TLD",
        "direct_ip" => "Direct IP",
        "long_domain" => "Long domain label",
        "high_entropy" => "High-entropy domain",
        "suspicious_port" => "Suspicious port",
        "userinfo" => "URL userinfo disguise",
        "url_obfuscation" => "URL obfuscation",
        "suspicious_keywords" => "Suspicious keywords",
        "placement" => "Hidden/injection placement",
        _ => "Unknown module",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_enables_all_modules() {
        let m = HeuristicModules::default();
        assert!(m.is_master_on());
        assert!(m.is_enabled("suspicious_tld"));
        assert!(m.is_enabled("placement"));
        assert_eq!(m.summary_line(), "all");
        assert_eq!(m.active_module_ids().len(), MODULE_IDS.len());
    }

    #[test]
    fn master_off_disables_everything() {
        let m = HeuristicModules::none();
        assert!(!m.is_enabled("direct_ip"));
        assert_eq!(m.summary_line(), "off");
        assert!(m.active_module_ids().is_empty());
    }

    #[test]
    fn disabled_wins_over_enabled() {
        let m = HeuristicModules::default()
            .with_enabled_list(vec!["direct_ip".into(), "placement".into()])
            .with_disabled_list(vec!["placement".into()]);
        assert!(m.is_enabled("direct_ip"));
        assert!(!m.is_enabled("placement"));
        assert!(!m.is_enabled("suspicious_tld")); // not in allow-list
    }

    #[test]
    fn parse_aliases_and_unknown() {
        let (ok, bad) = HeuristicModules::parse_module_list("tld, IP, keywords, not-a-mod");
        assert!(ok.contains(&"suspicious_tld".to_string()));
        assert!(ok.contains(&"direct_ip".to_string()));
        assert!(ok.contains(&"suspicious_keywords".to_string()));
        assert_eq!(bad, vec!["not-a-mod".to_string()]);
    }

    #[test]
    fn normalize_aliases() {
        assert_eq!(normalize_module_id("hidden"), "placement");
        assert_eq!(normalize_module_id("user-info"), "userinfo");
    }
}
