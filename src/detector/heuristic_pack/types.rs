//! Heuristic-pack schema types and compiled representations.
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::model::*;

pub const HEURISTIC_PACK_SCHEMA: &str = "blacklink.heuristic-pack.v1";

/// Env key specific to heuristic-pack signing (preferred).
pub const ENV_HPACK_SIGNING_KEY: &str = "BLACKLINK_HPACK_SIGNING_KEY";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct HeuristicPackFile {
    pub schema: String,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub rules: Vec<HeuristicPackRuleFile>,
    /// Optional integrity hash of the canonical pack body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payload_sha256: Option<String>,
    /// Optional algorithm id (`hmac-sha256`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature_alg: Option<String>,
    /// Optional HMAC over the hex `payload_sha256`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
}

/// Body hashed/signed (excludes integrity/signature fields).
#[derive(Debug, Clone, Serialize)]
pub(super) struct CanonicalHeuristicPackBody<'a> {
    pub(super) schema: &'a str,
    pub(super) id: &'a str,
    pub(super) description: &'a str,
    pub(super) rules: &'a [HeuristicPackRuleFile],
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct HeuristicPackRuleFile {
    pub id: String,
    /// contains | regex | host_suffix | host_exact (default: contains)
    #[serde(default = "default_match", rename = "match")]
    pub match_kind: String,
    /// Pattern / needle (case-insensitive for contains/host_*; regex as-is).
    pub pattern: String,
    #[serde(default = "default_threat")]
    pub threat_type: String,
    #[serde(default = "default_severity")]
    pub severity: String,
    #[serde(default)]
    pub recommendation: String,
}

pub(super) fn default_match() -> String {
    "contains".into()
}
pub(super) fn default_threat() -> String {
    "custom".into()
}
pub(super) fn default_severity() -> String {
    "medium".into()
}

#[derive(Debug, Clone, Default)]
pub struct HeuristicPackLoadOptions {
    pub signing_key: Option<Vec<u8>>,
    /// Fail when a pack has no valid HMAC signature (enterprise gate).
    pub require_signature: bool,
}

#[derive(Debug, Clone)]
pub struct HeuristicPackVerifyReport {
    pub path: String,
    pub pack_id: String,
    pub schema: String,
    pub payload_sha256: Option<String>,
    pub payload_hash_ok: bool,
    pub signature_alg: Option<String>,
    pub signature_present: bool,
    pub signature_valid: Option<bool>,
    pub require_signature: bool,
    pub overall_ok: bool,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone)]
pub(super) enum MatchKind {
    Contains(String),
    Regex(Regex),
    HostSuffix(String),
    HostExact(String),
}

#[derive(Debug, Clone)]
pub(super) struct CompiledRule {
    pub(super) id: String,
    pub(super) kind: MatchKind,
    pub(super) threat_type: ThreatType,
    pub(super) severity: Severity,
    pub(super) recommendation: String,
}

#[derive(Debug, Clone)]
pub struct CompiledHeuristicPack {
    pub id: String,
    pub description: String,
    pub payload_sha256: Option<String>,
    pub signature_present: bool,
    pub signature_valid: Option<bool>,
    pub(super) rules: Vec<CompiledRule>,
}

#[derive(Debug, Clone, Default)]
pub struct HeuristicPackSet {
    pub(super) packs: Vec<CompiledHeuristicPack>,
}
