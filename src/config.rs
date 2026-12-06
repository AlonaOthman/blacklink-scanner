//! Scan configuration tree (crawler + detect knobs).
//!
//! Bounds are sanitized via `crate::resource::sanitize_config_resource_bounds` at
//! `ScanService` entry so CLI/GUI/API cannot request unbounded work.

use serde::{Deserialize, Serialize};

use crate::detector::heuristics::HeuristicModules;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub crawler: CrawlerConfig,
    pub detect: DetectConfig,
    pub output: OutputConfig,
    pub advanced: AdvancedConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrawlerConfig {
    pub max_depth: usize,
    pub concurrency: usize,
    pub timeout: u64,
    pub max_pages: usize,
    pub retries: usize,
    pub request_delay_ms: u64,
    pub state_db: Option<String>,
    pub resume: bool,
    pub render_js: bool,
    pub render_timeout: u64,
    pub respect_robots: bool,
    pub query_policy: String,
    pub user_agent: String,
    pub proxy: Option<String>,
    /// Optional declarative extract-pack JSON paths (blacklink.extract-pack.v1).
    /// Applied after core HTML/JS extract on each page (CLI/GUI/live scan parity).
    #[serde(default)]
    pub extract_packs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectConfig {
    pub enable_heuristic: bool,
    /// Named heuristic modules (master + enable/disable lists).
    /// `enable_heuristic` remains the master switch for backward compatibility.
    #[serde(default)]
    pub heuristic_modules: HeuristicModules,
    /// Declarative heuristic-pack JSON paths (blacklink.heuristic-pack.v1).
    #[serde(default)]
    pub heuristic_packs: Vec<String>,
    /// Optional HMAC key file for heuristic-pack integrity (env: BLACKLINK_HPACK_SIGNING_KEY / BLACKLINK_TIP_SIGNING_KEY).
    #[serde(default)]
    pub heuristic_pack_signing_key: Option<String>,
    /// Require valid HMAC on every loaded heuristic-pack (enterprise gate).
    #[serde(default)]
    pub heuristic_pack_require_signature: bool,
    pub check_external: bool,
    pub ignore_static: bool,
    pub enable_dns_resolution: bool,
    pub dns_timeout: u64,
    pub max_dns_lookups: usize,
    pub verify_external_redirects: bool,
    pub external_verify_timeout: u64,
    pub max_external_verifications: usize,
    /// Stop following external redirect hops into private/link-local/loopback targets.
    #[serde(default = "default_true")]
    pub block_private_redirects: bool,
    /// Fetch leaf TLS certificate metadata for HTTPS final URLs during external verify.
    #[serde(default = "default_true")]
    pub enrich_tls_certs: bool,
    pub allowlist_file: Option<String>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    pub format: String,
    pub output_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedConfig {
    pub follow_redirects: bool,
    pub verify_ssl: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            crawler: CrawlerConfig {
                max_depth: 5,
                concurrency: 20,
                timeout: 10,
                max_pages: 50000,
                retries: 1,
                request_delay_ms: 0,
                state_db: None,
                resume: false,
                render_js: false,
                render_timeout: 12,
                respect_robots: true,
                query_policy: "smart".to_string(),
                user_agent: "BlackLink-Scanner/1.0 (Security Audit)".to_string(),
                proxy: None,
                extract_packs: Vec::new(),
            },
            detect: DetectConfig {
                enable_heuristic: true,
                heuristic_modules: HeuristicModules::default(),
                heuristic_packs: Vec::new(),
                heuristic_pack_signing_key: None,
                heuristic_pack_require_signature: false,
                check_external: true,
                ignore_static: false,
                enable_dns_resolution: true,
                dns_timeout: 3,
                max_dns_lookups: 1000,
                verify_external_redirects: true,
                external_verify_timeout: 5,
                max_external_verifications: 300,
                block_private_redirects: true,
                enrich_tls_certs: true,
                allowlist_file: None,
            },
            output: OutputConfig {
                format: "all".to_string(),
                output_dir: "./reports".to_string(),
            },
            advanced: AdvancedConfig {
                follow_redirects: false,
                verify_ssl: false,
            },
        }
    }
}

impl DetectConfig {
    /// Effective module config: `enable_heuristic` is the master switch and
    /// is synchronized into `heuristic_modules.master` for callers.
    pub fn heuristic_modules_effective(&self) -> HeuristicModules {
        let mut m = self.heuristic_modules.clone();
        m.master = self.enable_heuristic && m.master;
        m
    }

    pub fn set_heuristic_master(&mut self, on: bool) {
        self.enable_heuristic = on;
        self.heuristic_modules.master = on;
    }

    pub fn set_heuristic_enabled_modules(&mut self, ids: Vec<String>) {
        self.heuristic_modules.enabled = ids;
    }

    pub fn set_heuristic_disabled_modules(&mut self, ids: Vec<String>) {
        self.heuristic_modules.disabled = ids;
    }
}
