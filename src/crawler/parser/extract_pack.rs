//! Declarative extract-pack (v1): offline absolute-URL regex peels.
//!
//! Packs are defensive IR data only — they recover URL indicators from fixtures/page dumps.
//! They never execute remote content and do not generate exploits.

use regex::Regex;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use url::Url;

use super::util::{push_link, site_scope_domain};
use crate::model::*;

pub const EXTRACT_PACK_SCHEMA: &str = "blacklink.extract-pack.v1";

#[derive(Debug, Clone, Deserialize)]
pub struct ExtractPackFile {
    pub schema: String,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub rules: Vec<ExtractPackRule>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExtractPackRule {
    pub id: String,
    #[serde(default = "default_pack_tag")]
    pub source_tag: String,
    /// Rust/regex crate pattern; must capture absolute URL in group 1.
    pub pattern: String,
}

fn default_pack_tag() -> String {
    "pack-rule".to_string()
}

#[derive(Debug)]
pub struct CompiledExtractPack {
    pub id: String,
    pub description: String,
    rules: Vec<CompiledRule>,
}

#[derive(Debug)]
struct CompiledRule {
    /// Rule id retained for diagnostics / future pack audit trails.
    #[allow(dead_code)]
    id: String,
    source_tag: String,
    re: Regex,
}

impl CompiledExtractPack {
    pub fn load_path(path: &Path) -> anyhow::Result<Self> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("read extract-pack {}: {}", path.display(), e))?;
        Self::from_str(&raw)
    }

    pub fn from_str(raw: &str) -> anyhow::Result<Self> {
        let file: ExtractPackFile = serde_json::from_str(raw)
            .map_err(|e| anyhow::anyhow!("parse extract-pack JSON: {e}"))?;
        if file.schema != EXTRACT_PACK_SCHEMA {
            anyhow::bail!(
                "unsupported extract-pack schema '{}' (expected {})",
                file.schema,
                EXTRACT_PACK_SCHEMA
            );
        }
        let mut rules = Vec::new();
        for rule in file.rules {
            if rule.pattern.trim().is_empty() {
                continue;
            }
            let re = Regex::new(&rule.pattern)
                .map_err(|e| anyhow::anyhow!("invalid pack rule '{}': {e}", rule.id))?;
            let tag = if rule.source_tag.trim().is_empty() {
                "pack-rule".to_string()
            } else {
                rule.source_tag
            };
            rules.push(CompiledRule {
                id: rule.id,
                source_tag: tag,
                re,
            });
        }
        Ok(Self {
            id: if file.id.is_empty() {
                "unnamed".into()
            } else {
                file.id
            },
            description: file.description,
            rules,
        })
    }

    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    /// Apply pack rules to raw text and push recovered absolute URLs.
    pub fn apply(&self, content: &str, base_url: &str, links: &mut Vec<ExtractedLink>) {
        let Ok(base) = Url::parse(base_url) else {
            return;
        };
        let base_host = base.host_str().unwrap_or_default();
        let site_domain = site_scope_domain(base_host);
        let mut n = 0usize;
        for rule in &self.rules {
            for caps in rule.re.captures_iter(content) {
                if n >= 96 {
                    return;
                }
                let Some(m) = caps.get(1) else {
                    continue;
                };
                let raw = m.as_str().trim();
                if raw.len() < 10 {
                    continue;
                }
                // Allow percent-encoded absolute URLs from urldecode-style pack peels.
                let candidate = if raw.to_ascii_lowercase().starts_with("http%")
                    || raw.to_ascii_lowercase().starts_with("https%")
                {
                    percent_decode_light_pack(raw)
                } else {
                    raw.to_string()
                };
                if !(candidate.starts_with("http://")
                    || candidate.starts_with("https://")
                    || candidate.starts_with("wss://")
                    || candidate.starts_with("ws://")
                    || candidate.starts_with("turn://")
                    || candidate.starts_with("turns://")
                    || candidate.starts_with("stun://")
                    || candidate.starts_with("stuns://"))
                {
                    continue;
                }
                push_link(
                    &candidate,
                    &rule.source_tag,
                    false,
                    &base,
                    &site_domain,
                    links,
                );
                n += 1;
            }
        }
    }
}

fn percent_decode_light_pack(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h1 = bytes[i + 1];
            let h2 = bytes[i + 2];
            let a = match h1 {
                b'0'..=b'9' => h1 - b'0',
                b'a'..=b'f' => h1 - b'a' + 10,
                b'A'..=b'F' => h1 - b'A' + 10,
                _ => {
                    out.push(bytes[i]);
                    i += 1;
                    continue;
                }
            };
            let b = match h2 {
                b'0'..=b'9' => h2 - b'0',
                b'a'..=b'f' => h2 - b'a' + 10,
                b'A'..=b'F' => h2 - b'A' + 10,
                _ => {
                    out.push(bytes[i]);
                    i += 1;
                    continue;
                }
            };
            out.push((a << 4) | b);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Recommended enterprise multi-stack peel pack (discoverability / docs parity).
pub const RECOMMENDED_MULTI_STACK_PACK: &str = "examples/extract-packs/multi-stack-ir-peels.json";

/// Minimal SEO demo pack (discoverability / docs parity).
pub const RECOMMENDED_DEMO_PACK: &str = "examples/extract-packs/demo-seo-sinks.json";

/// Resolve a pack path for enterprise CLI/GUI handoff.
///
/// Search order (first existing file wins):
/// 1. As given (absolute or cwd-relative)
/// 2. Current working directory + path
/// 3. Walk up to 5 parents of cwd (repo-root convenience for examples/...)
/// 4. Executable directory + path
/// 5. Executable parent(s) + path (target/debug|release layout)
/// 6. Executable dir + basename only under examples/extract-packs/
///
/// Does not auto-load packs on every scan — callers still pass explicit paths.
pub fn resolve_extract_pack_path(raw: &str) -> Option<PathBuf> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let as_given = Path::new(trimmed);
    if as_given.is_file() {
        return Some(as_given.to_path_buf());
    }

    let mut candidates: Vec<PathBuf> = Vec::with_capacity(16);
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join(trimmed));
        let mut cur = cwd;
        for _ in 0..5 {
            candidates.push(cur.join(trimmed));
            if let Some(parent) = cur.parent() {
                cur = parent.to_path_buf();
            } else {
                break;
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join(trimmed));
            candidates.push(dir.join("..").join(trimmed));
            candidates.push(dir.join("../..").join(trimmed));
            if let Some(name) = Path::new(trimmed).file_name() {
                candidates.push(dir.join("examples/extract-packs").join(name));
                candidates.push(dir.join("../examples/extract-packs").join(name));
                candidates.push(dir.join("../../examples/extract-packs").join(name));
            }
        }
    }

    for c in candidates {
        if c.is_file() {
            return Some(c);
        }
    }
    None
}

/// Apply optional packs (paths) after core extract.
pub fn apply_extract_packs(
    content: &str,
    base_url: &str,
    pack_paths: &[String],
    links: &mut Vec<ExtractedLink>,
) -> anyhow::Result<Vec<String>> {
    let mut applied = Vec::new();
    for p in pack_paths {
        let path = resolve_extract_pack_path(p).ok_or_else(|| {
            anyhow::anyhow!(
                "extract-pack not found: {p} (searched cwd, repo parents, and executable-adjacent paths)"
            )
        })?;
        let pack = CompiledExtractPack::load_path(&path)?;
        pack.apply(content, base_url, links);
        applied.push(format!("{} ({} rules)", pack.id, pack.rule_count()));
    }
    Ok(applied)
}

#[cfg(test)]
include!("extract_pack_tests.rs");
