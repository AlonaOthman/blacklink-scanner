//! Built-in scan profiles (v2) + optional on-disk TOML overlays.
//!
//! Profiles provide analyst-friendly presets. Explicit CLI/GUI options still
//! override profile defaults via `apply_to` + later field assignments.
//!
//! Optional file format (partial overlay):
//! ```toml
//! name = "incident-strict"
//! base = "incident"
//! max_depth = 4
//! concurrency = 12
//! max_pages = 10000
//! timeout = 12
//! request_delay_ms = 20
//! render_js = false
//! enable_dns = true
//! verify_external = true
//! respect_robots = true
//! ```

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::Config;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileKind {
    Quick,
    Incident,
    Deep,
    Offline,
    Custom,
}

impl ProfileKind {
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "quick" => Some(Self::Quick),
            "incident" | "ir" | "default" => Some(Self::Incident),
            "deep" => Some(Self::Deep),
            "offline" | "airgap" | "offline-airgap" => Some(Self::Offline),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Quick => "quick",
            Self::Incident => "incident",
            Self::Deep => "deep",
            Self::Offline => "offline",
            Self::Custom => "custom",
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::Quick => "快速分诊",
            Self::Incident => "应急默认",
            Self::Deep => "深度排查",
            Self::Offline => "离线隔离网",
            Self::Custom => "自定义",
        }
    }

    pub fn label_en(self) -> &'static str {
        match self {
            // v3 #992: profile selectable residual markers (GUI/CLI operator chrome).
            Self::Quick => "Quick Triage Option",
            Self::Incident => "Incident Default Option",
            Self::Deep => "Deep Investigation Option",
            Self::Offline => "Offline / Air-Gap Option",
            Self::Custom => "Custom",
        }
    }

    pub fn description_zh(self) -> &'static str {
        match self {
            Self::Quick => "浅层爬取，快速确认是否存在明显黑链/跳转。",
            Self::Incident => "应急推荐：外链核实与 DNS 开启，适合授权应急响应。",
            Self::Deep => "更深页面预算，适合全面排查与归档取证。",
            Self::Offline => "无在线更新假设，保守并发，适合隔离网。",
            Self::Custom => "保留当前全部自定义参数。",
        }
    }

    pub fn description_en(self) -> &'static str {
        match self {
            Self::Quick => "Shallow crawl for rapid confirmation of obvious blacklinks/redirects.",
            Self::Incident => "IR default: external verify + DNS enabled for authorized response.",
            Self::Deep => "Higher page budget for thorough investigation and evidence capture.",
            Self::Offline => "Conservative concurrency for air-gapped environments.",
            Self::Custom => "Keep all custom parameters as configured.",
        }
    }

    pub fn all() -> &'static [ProfileKind] {
        &[
            Self::Quick,
            Self::Incident,
            Self::Deep,
            Self::Offline,
            Self::Custom,
        ]
    }

    /// Apply profile defaults onto a config base (usually `Config::default()`).
    pub fn apply_to(self, config: &mut Config) {
        match self {
            Self::Quick => {
                config.crawler.max_depth = 2;
                config.crawler.max_pages = 200;
                config.crawler.concurrency = 10;
                config.crawler.timeout = 8;
                config.crawler.render_js = false;
                config.detect.verify_external_redirects = true;
                config.detect.max_external_verifications = 80;
                config.detect.enable_dns_resolution = true;
                config.detect.max_dns_lookups = 200;
            }
            Self::Incident => {
                // Close to product defaults with IR-oriented verify enabled.
                config.crawler.max_depth = 5;
                config.crawler.max_pages = 50000;
                config.crawler.concurrency = 20;
                config.crawler.timeout = 10;
                config.detect.enable_heuristic = true;
                config.detect.enable_dns_resolution = true;
                config.detect.verify_external_redirects = true;
            }
            Self::Deep => {
                config.crawler.max_depth = 8;
                config.crawler.max_pages = 100_000;
                config.crawler.concurrency = 16;
                config.crawler.timeout = 15;
                config.crawler.render_js = true;
                config.crawler.render_timeout = 15;
                config.detect.enable_heuristic = true;
                config.detect.enable_dns_resolution = true;
                config.detect.verify_external_redirects = true;
                config.detect.max_external_verifications = 500;
                config.detect.max_dns_lookups = 3000;
            }
            Self::Offline => {
                config.crawler.max_depth = 4;
                config.crawler.max_pages = 20000;
                config.crawler.concurrency = 8;
                config.crawler.request_delay_ms = 50;
                config.crawler.render_js = false;
                config.detect.enable_dns_resolution = true;
                config.detect.verify_external_redirects = true;
                config.detect.max_external_verifications = 150;
            }
            Self::Custom => {}
        }
    }

    pub fn build_config(self) -> Config {
        let mut config = Config::default();
        self.apply_to(&mut config);
        config
    }
}

/// Partial profile overlay loaded from TOML.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProfileFile {
    pub name: Option<String>,
    /// Base built-in profile: quick|incident|deep|offline|custom
    pub base: Option<String>,
    pub max_depth: Option<usize>,
    pub concurrency: Option<usize>,
    pub max_pages: Option<usize>,
    pub timeout: Option<u64>,
    pub request_delay_ms: Option<u64>,
    pub render_js: Option<bool>,
    pub enable_dns: Option<bool>,
    pub verify_external: Option<bool>,
    pub respect_robots: Option<bool>,
    pub enable_heuristic: Option<bool>,
    /// Comma-separated heuristic module allow-list (empty/omit = all).
    pub heuristic_modules: Option<String>,
    /// Comma-separated heuristic module deny-list.
    pub disable_heuristic_modules: Option<String>,
    /// Comma-separated heuristic-pack JSON paths.
    pub heuristic_packs: Option<String>,
    pub max_external_verifications: Option<usize>,
    pub max_dns_lookups: Option<usize>,
}

impl ProfileFile {
    pub fn load(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let raw = std::fs::read_to_string(path.as_ref())?;
        let parsed: Self = toml::from_str(&raw)?;
        Ok(parsed)
    }

    pub fn base_kind(&self) -> ProfileKind {
        self.base
            .as_deref()
            .and_then(ProfileKind::parse)
            .unwrap_or(ProfileKind::Incident)
    }

    pub fn apply_to(&self, config: &mut Config) {
        if let Some(v) = self.max_depth {
            config.crawler.max_depth = v;
        }
        if let Some(v) = self.concurrency {
            config.crawler.concurrency = v;
        }
        if let Some(v) = self.max_pages {
            config.crawler.max_pages = v;
        }
        if let Some(v) = self.timeout {
            config.crawler.timeout = v;
        }
        if let Some(v) = self.request_delay_ms {
            config.crawler.request_delay_ms = v;
        }
        if let Some(v) = self.render_js {
            config.crawler.render_js = v;
        }
        if let Some(v) = self.respect_robots {
            config.crawler.respect_robots = v;
        }
        if let Some(v) = self.enable_dns {
            config.detect.enable_dns_resolution = v;
        }
        if let Some(v) = self.verify_external {
            config.detect.verify_external_redirects = v;
        }
        if let Some(v) = self.enable_heuristic {
            config.detect.set_heuristic_master(v);
        }
        if let Some(raw) = self.heuristic_modules.as_ref() {
            let (ok, _) = crate::detector::heuristics::HeuristicModules::parse_module_list(raw);
            config.detect.set_heuristic_enabled_modules(ok);
        }
        if let Some(raw) = self.disable_heuristic_modules.as_ref() {
            let (ok, _) = crate::detector::heuristics::HeuristicModules::parse_module_list(raw);
            config.detect.set_heuristic_disabled_modules(ok);
        }
        if let Some(raw) = self.heuristic_packs.as_ref() {
            let packs: Vec<String> = raw
                .split([',', ';', '\n', '\r'])
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .collect();
            if !packs.is_empty() {
                config.detect.heuristic_packs = packs;
            }
        }
        if let Some(v) = self.max_external_verifications {
            config.detect.max_external_verifications = v;
        }
        if let Some(v) = self.max_dns_lookups {
            config.detect.max_dns_lookups = v;
        }
    }

    pub fn build_config(&self) -> Config {
        let mut config = self.base_kind().build_config();
        self.apply_to(&mut config);
        config
    }
}

/// Resolve profile config from built-in name and optional TOML overlay path.
pub fn resolve_profile_config(
    profile_name: &str,
    profile_file: Option<&str>,
) -> anyhow::Result<(ProfileKind, Config, Option<String>)> {
    if let Some(path) = profile_file {
        let file = ProfileFile::load(path)?;
        let kind = file.base_kind();
        let cfg = file.build_config();
        let label = file.name.clone().unwrap_or_else(|| {
            PathBuf::from(path)
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "file".into())
        });
        return Ok((kind, cfg, Some(label)));
    }
    let kind = ProfileKind::parse(profile_name).unwrap_or(ProfileKind::Incident);
    Ok((kind, kind.build_config(), None))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_aliases() {
        assert_eq!(ProfileKind::parse("IR"), Some(ProfileKind::Incident));
        assert_eq!(
            ProfileKind::parse("offline-airgap"),
            Some(ProfileKind::Offline)
        );
        assert_eq!(ProfileKind::parse("nope"), None);
    }

    #[test]
    fn quick_is_shallower_than_deep() {
        let quick = ProfileKind::Quick.build_config();
        let deep = ProfileKind::Deep.build_config();
        assert!(quick.crawler.max_depth < deep.crawler.max_depth);
        assert!(quick.crawler.max_pages < deep.crawler.max_pages);
    }

    #[test]
    fn profile_file_overlay_overrides_base() {
        let toml = r#"
base = "quick"
max_depth = 3
concurrency = 7
name = "quick-plus"
"#;
        let file: ProfileFile = toml::from_str(toml).unwrap();
        assert_eq!(file.base_kind(), ProfileKind::Quick);
        let cfg = file.build_config();
        assert_eq!(cfg.crawler.max_depth, 3);
        assert_eq!(cfg.crawler.concurrency, 7);
        // still inherits quick-ish pages budget unless overridden
        assert_eq!(cfg.crawler.max_pages, 200);
    }
}
