//! Local `.bltip` threat package load/save/merge/update (binary envelope + integrity).
//!
//! Package IO is offline-friendly; live scan match budgets still honor `crate::resource`.
//!
//! Remote fetch/parse: `blacklist_remote.inc.rs` (include!). Tests: `blacklist_tests.rs` (#2138).

use anyhow::Result;
use chrono::{DateTime, Utc};
use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use ipnet::IpNet;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Write};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use tokio::task::JoinSet;

const PACKAGE_MAGIC: &str = "BLACKLINK-TI-PACKAGE";
const PACKAGE_BINARY_MAGIC: &[u8] = b"BLTIP\x1A\x02";
const PACKAGE_SCHEMA: &str = "blacklink.tip.v1";
const PACKAGE_EXTENSION: &str = "bltip";
const SOURCE_RETRIES: usize = 2;
const BOOTSTRAP_RETRIES: usize = 1;
const RETIRED_BUILTIN_SOURCES: &[&str] = &[
    "abuse.ch URLhaus recent URL list",
    "Phishing Army blocklist extended",
    "Spamhaus EDROP",
    "360 Netlab DGA feed",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlacklistStore {
    pub version: String,
    pub updated_at: DateTime<Utc>,
    pub sources: Vec<DataSource>,
    pub entries: Vec<BlacklistEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataSource {
    pub name: String,
    pub url: Option<String>,
    #[serde(default)]
    pub homepage: Option<String>,
    #[serde(default)]
    pub authority: Option<String>,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub refresh_hint: Option<String>,
    pub updated_at: DateTime<Utc>,
    pub entry_count: usize,
    #[serde(default)]
    pub previous_entry_count: Option<usize>,
    #[serde(default)]
    pub last_error: Option<String>,
    #[serde(default)]
    pub last_success_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub consecutive_failures: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlacklistEntry {
    pub domain: String,
    #[serde(default = "default_indicator_type")]
    pub indicator_type: String,
    pub threat_type: String,
    pub severity: String,
    pub description: String,
    pub source: String,
    pub added_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub confidence: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreatIntelPackage {
    pub magic: String,
    pub schema: String,
    pub package_id: String,
    pub generated_at: DateTime<Utc>,
    pub producer: String,
    #[serde(default)]
    pub producer_host: Option<String>,
    pub classification: String,
    #[serde(default)]
    pub payload_sha256: Option<String>,
    /// Optional enterprise signature algorithm (currently `hmac-sha256`).
    #[serde(default)]
    pub signature_alg: Option<String>,
    /// Optional HMAC over the hex payload_sha256 (not over raw JSON serialization).
    #[serde(default)]
    pub signature: Option<String>,
    #[serde(default)]
    pub source_summary: Vec<String>,
    pub payload: BlacklistStore,
}

impl Default for BlacklistStore {
    fn default() -> Self {
        Self::new()
    }
}

impl BlacklistStore {
    pub fn new() -> Self {
        Self {
            version: "1.0.0".to_string(),
            updated_at: Utc::now(),
            sources: Vec::new(),
            entries: Vec::new(),
        }
    }

    pub fn data_dir() -> PathBuf {
        dirs()
    }

    pub fn data_file() -> PathBuf {
        Self::data_dir().join(format!("blacklist.{}", PACKAGE_EXTENSION))
    }

    pub fn local_package_exists() -> bool {
        Self::data_file().exists()
    }

    pub fn package_schema() -> &'static str {
        PACKAGE_SCHEMA
    }

    pub fn load_local() -> Result<Self> {
        let package_path = Self::data_file();
        if package_path.exists() {
            return Self::import_from_file(package_path.to_string_lossy().as_ref());
        }

        Ok(Self::new())
    }

    pub fn save_local(&self) -> Result<()> {
        let dir = Self::data_dir();
        std::fs::create_dir_all(&dir)?;

        let content = self.to_enterprise_package_bytes()?;
        atomic_write_package(&Self::data_file(), &content)?;

        Ok(())
    }

    pub async fn update_from_remote(&mut self) -> Result<UpdateResult> {
        self.update_from_remote_with_retries(SOURCE_RETRIES).await
    }

    async fn update_from_remote_with_retries(&mut self, retries: usize) -> Result<UpdateResult> {
        let mut result = UpdateResult::new();
        let sources = builtin_sources();

        let client = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(6))
            .timeout(std::time::Duration::from_secs(45))
            .tcp_keepalive(std::time::Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::limited(5))
            .http1_only()
            .no_gzip()
            .no_brotli()
            .no_deflate()
            .user_agent("BlackLink-Scanner/1.0")
            .build()?;

        let mut tasks = JoinSet::new();
        for source in sources {
            let client = client.clone();
            tasks.spawn(async move {
                let fetched = fetch_source(&client, &source, retries).await;
                (source, fetched)
            });
        }

        while let Some(joined) = tasks.join_next().await {
            match joined {
                Ok((source, Ok(fetched))) => {
                    let count = self.apply_fetched_source(&source, &fetched)?;
                    result.success += count;
                    result.sources_updated.push(source.name.clone());
                }
                Ok((source, Err(e))) => {
                    let error = e.to_string();
                    self.mark_source_failure(&source.name, &error);
                    result.errors.push(format!("{}: {}", source.name, error));
                }
                Err(e) => {
                    result.errors.push(format!("source worker failed: {}", e));
                }
            }
        }

        self.remove_retired_builtin_sources();
        self.updated_at = Utc::now();
        self.save_local()?;

        Ok(result)
    }

    pub async fn bootstrap_from_remote_if_missing() -> Result<Option<UpdateResult>> {
        if Self::local_package_exists() {
            return Ok(None);
        }

        let mut store = Self::new();
        let result = store
            .update_from_remote_with_retries(BOOTSTRAP_RETRIES)
            .await?;
        if result.sources_updated.is_empty() {
            let package_path = Self::data_file();
            if package_path.exists() {
                let local_is_empty = Self::load_local()
                    .map(|local| local.entries.is_empty() && local.sources.is_empty())
                    .unwrap_or(false);
                if local_is_empty {
                    let _ = std::fs::remove_file(package_path);
                }
            }
            anyhow::bail!("no online threat sources were updated");
        }

        Ok(Some(result))
    }

    fn apply_fetched_source(
        &mut self,
        source: &RemoteSource,
        fetched: &FetchedSource,
    ) -> Result<usize> {
        if let SourcePayload::Entries(entries) = &fetched.payload {
            let count = entries.len();
            if count == 0 {
                anyhow::bail!("no entries parsed");
            }
            self.remove_entries_from_source(&source.name);
            self.upsert_source(source, count, &fetched.url);
            for entry in entries {
                self.insert_entry(entry.clone());
            }
            return Ok(count);
        }

        let SourcePayload::Indicators(indicators) = &fetched.payload else {
            unreachable!();
        };
        let count = indicators.len();
        if count == 0 {
            anyhow::bail!("no indicators parsed");
        }
        self.remove_entries_from_source(&source.name);
        for indicator in indicators {
            self.insert_entry(BlacklistEntry {
                indicator_type: source.format.indicator_type().to_string(),
                domain: indicator.clone(),
                threat_type: source.threat_type.to_string(),
                severity: source.severity.to_string(),
                description: source.description.to_string(),
                source: source.name.clone(),
                added_at: Utc::now(),
                expires_at: None,
                confidence: source.confidence,
            });
        }

        self.upsert_source(source, count, &fetched.url);
        Ok(count)
    }

    pub fn cleanup_expired(&mut self) -> usize {
        let now = Utc::now();
        let before = self.entries.len();

        self.entries.retain(|entry| {
            if let Some(expires_at) = entry.expires_at {
                expires_at > now
            } else {
                true
            }
        });

        before - self.entries.len()
    }

    pub fn export_to_file(&self, path: &str) -> Result<()> {
        self.export_to_file_with_options(path, None)
    }

    /// Export package; when `signing_key` is Some, attach HMAC-SHA256 signature.
    pub fn export_to_file_with_options(
        &self,
        path: &str,
        signing_key: Option<&[u8]>,
    ) -> Result<()> {
        ensure_package_extension(path)?;

        if let Some(parent) = Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }

        let content = self.to_enterprise_package_bytes_with_options(signing_key)?;
        atomic_write_package(Path::new(path), &content)?;
        Ok(())
    }

    pub fn import_from_file(path: &str) -> Result<Self> {
        Self::import_from_file_with_options(
            path,
            &crate::detector::package_sign::PackageVerifyOptions::default(),
        )
        .map(|verified| verified.store)
    }

    /// Import with optional signature verification.
    pub fn import_from_file_with_options(
        path: &str,
        options: &crate::detector::package_sign::PackageVerifyOptions,
    ) -> Result<VerifiedPackageImport> {
        ensure_package_extension(path)?;

        let content = std::fs::read(path)?;
        let report = Self::verify_package_bytes(path, &content, options)?;
        if !report.overall_ok {
            anyhow::bail!(
                "threat package verification failed: {}",
                report.notes.join("; ")
            );
        }

        let store = Self::decode_package_bytes(&content)?;
        Ok(VerifiedPackageImport { store, report })
    }

    /// Verify a package file without applying it.
    pub fn verify_package_file(
        path: &str,
        options: &crate::detector::package_sign::PackageVerifyOptions,
    ) -> Result<crate::detector::package_sign::PackageVerifyReport> {
        ensure_package_extension(path)?;
        let content = std::fs::read(path)?;
        Self::verify_package_bytes(path, &content, options)
    }

    fn decode_package_bytes(content: &[u8]) -> Result<Self> {
        if let Some(payload) = content.strip_prefix(PACKAGE_BINARY_MAGIC) {
            let mut decoder = GzDecoder::new(payload);
            let mut json = String::new();
            decoder.read_to_string(&mut json)?;
            return Self::parse_package_json(&json);
        }

        if let Ok(json) = String::from_utf8(content.to_vec()) {
            return Self::parse_package_json(&json);
        }

        anyhow::bail!("invalid BlackLink threat intelligence package")
    }

    fn verify_package_bytes(
        path: &str,
        content: &[u8],
        options: &crate::detector::package_sign::PackageVerifyOptions,
    ) -> Result<crate::detector::package_sign::PackageVerifyReport> {
        use crate::detector::package_sign::{self, PackageVerifyReport, SIG_ALG_HMAC_SHA256};

        let mut notes = Vec::new();
        let envelope = match Self::parse_package_envelope(content) {
            Ok(env) => env,
            Err(e) => {
                return Ok(PackageVerifyReport {
                    path: path.to_string(),
                    package_id: String::new(),
                    schema: String::new(),
                    payload_sha256: None,
                    payload_hash_ok: false,
                    signature_alg: None,
                    signature_present: false,
                    signature_valid: None,
                    require_signature: options.require_signature,
                    overall_ok: false,
                    notes: vec![format!("parse failed: {e}")],
                });
            }
        };

        let payload_sha256 = envelope.payload_sha256.clone();
        let mut payload_hash_ok = true;
        if let Some(expected) = &payload_sha256 {
            let actual = sha256_hex(&serde_json::to_vec(&envelope.payload)?);
            if !expected.eq_ignore_ascii_case(&actual) {
                payload_hash_ok = false;
                notes.push("payload_sha256 mismatch (package tampered or corrupt)".into());
            }
        } else {
            notes.push("package has no payload_sha256 (legacy package)".into());
        }

        let signature_present = envelope
            .signature
            .as_ref()
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false);
        let signature_alg = envelope.signature_alg.clone();
        let mut signature_valid: Option<bool> = None;

        if signature_present {
            match options.signing_key.as_deref() {
                Some(key) => {
                    let alg = signature_alg
                        .as_deref()
                        .unwrap_or(SIG_ALG_HMAC_SHA256)
                        .to_ascii_lowercase();
                    if alg != SIG_ALG_HMAC_SHA256 {
                        signature_valid = Some(false);
                        notes.push(format!("unsupported signature algorithm: {alg}"));
                    } else if let Some(hash) = &payload_sha256 {
                        let expected = package_sign::sign_payload_hash(key, hash);
                        let actual = envelope.signature.as_deref().unwrap_or("");
                        let ok = package_sign::signatures_match(&expected, actual);
                        signature_valid = Some(ok);
                        if !ok {
                            notes.push("HMAC signature verification failed".into());
                        } else {
                            notes.push("HMAC signature valid".into());
                        }
                    } else {
                        signature_valid = Some(false);
                        notes.push("signature present but payload_sha256 missing".into());
                    }
                }
                None => {
                    notes.push(
                        "package is signed but no verification key provided (signature not checked)"
                            .into(),
                    );
                }
            }
        } else if options.require_signature {
            notes.push("signature required but package is unsigned".into());
        }

        let signature_ok = match (
            options.require_signature,
            signature_present,
            signature_valid,
        ) {
            (true, false, _) => false,
            (true, true, Some(false)) => false,
            (true, true, None) => false,
            (true, true, Some(true)) => true,
            (false, true, Some(false)) => false,
            _ => true,
        };

        let overall_ok = payload_hash_ok && signature_ok;
        if overall_ok && notes.is_empty() {
            notes.push("integrity checks passed".into());
        }

        Ok(PackageVerifyReport {
            path: path.to_string(),
            package_id: envelope.package_id,
            schema: envelope.schema,
            payload_sha256,
            payload_hash_ok,
            signature_alg,
            signature_present,
            signature_valid,
            require_signature: options.require_signature,
            overall_ok,
            notes,
        })
    }

    fn parse_package_envelope(content: &[u8]) -> Result<ThreatIntelPackage> {
        let json = if let Some(payload) = content.strip_prefix(PACKAGE_BINARY_MAGIC) {
            let mut decoder = GzDecoder::new(payload);
            let mut json = String::new();
            decoder.read_to_string(&mut json)?;
            json
        } else if let Ok(json) = String::from_utf8(content.to_vec()) {
            json
        } else {
            anyhow::bail!("invalid BlackLink threat intelligence package")
        };

        let package: ThreatIntelPackage = serde_json::from_str(&json)
            .map_err(|e| anyhow::anyhow!("invalid package envelope: {e}"))?;
        if package.magic != PACKAGE_MAGIC || package.schema != PACKAGE_SCHEMA {
            anyhow::bail!(
                "unsupported threat package: magic={}, schema={}",
                package.magic,
                package.schema
            );
        }
        Ok(package)
    }

    pub fn merge(&mut self, other: Self) {
        let mut custom_entries = Vec::new();

        self.entries.retain(|entry| entry.source == "custom");
        self.sources.retain(|source| source.name == "custom");

        for entry in other.entries {
            if entry.source == "custom" {
                custom_entries.push(entry);
            } else {
                self.insert_entry(entry);
            }
        }

        for entry in custom_entries {
            self.entries
                .retain(|local| !(local.source == "custom" && local.domain == entry.domain));
            self.insert_entry(entry);
        }

        for source in other.sources {
            if source.name != "custom" && !self.sources.iter().any(|s| s.name == source.name) {
                self.sources.push(source);
            }
        }

        self.updated_at = Utc::now();
        self.refresh_custom_source();
    }

    pub fn status(&self) -> DataStatus {
        let now = Utc::now();
        let age = now.signed_duration_since(self.updated_at);
        let envelope = Self::data_file()
            .exists()
            .then(|| std::fs::read(Self::data_file()).ok())
            .flatten()
            .and_then(|bytes| Self::parse_package_envelope(&bytes).ok());

        DataStatus {
            total_entries: self.entries.len(),
            sources: self.sources.len(),
            last_updated: self.updated_at,
            age_hours: age.num_hours(),
            is_stale: age.num_days() > 7,
            data_file: Self::data_file(),
            package_schema: PACKAGE_SCHEMA.to_string(),
            payload_sha256: envelope.as_ref().and_then(|e| e.payload_sha256.clone()),
            signature_present: envelope
                .as_ref()
                .and_then(|e| e.signature.as_ref())
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false),
            signature_alg: envelope.and_then(|e| e.signature_alg),
        }
    }

    pub fn indicator_type_counts(&self) -> BTreeMap<String, usize> {
        let mut counts = BTreeMap::new();
        for entry in &self.entries {
            *counts.entry(entry.indicator_type.clone()).or_insert(0) += 1;
        }
        counts
    }

    pub fn source_health_warnings(&self) -> Vec<String> {
        self.sources
            .iter()
            .filter_map(source_health_warning)
            .collect()
    }

    pub fn to_rules_text(&self) -> String {
        let mut lines = Vec::new();
        lines.push("# BlackLink Scanner generated rule view".to_string());
        lines.push(format!(
            "# Package schema: {} | Updated at: {}",
            PACKAGE_SCHEMA,
            self.updated_at.format("%Y-%m-%d %H:%M:%S")
        ));
        lines.push(format!("# Entries: {}", self.entries.len()));
        lines.push(String::new());

        for entry in &self.entries {
            let rule_label = if entry.description.trim().is_empty() {
                entry.source.as_str()
            } else {
                entry.description.as_str()
            }
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("_");

            lines.push(format!(
                "{} {} {} {} {}",
                entry.domain, entry.threat_type, entry.severity, rule_label, entry.indicator_type
            ));
        }

        lines.join("\n")
    }

    pub fn custom_entries(&self) -> Vec<&BlacklistEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.source == "custom")
            .collect()
    }

    pub fn upsert_custom_entry(
        &mut self,
        domain: String,
        threat_type: String,
        severity: String,
        description: String,
        confidence: f32,
    ) -> bool {
        let confidence = confidence.clamp(0.0, 1.0);
        let mut inserted = true;

        if let Some(existing) = self.entries.iter_mut().find(|entry| entry.domain == domain) {
            existing.threat_type = threat_type;
            existing.severity = severity;
            existing.description = description;
            existing.source = "custom".to_string();
            existing.indicator_type = indicator_type_for_value(&existing.domain).to_string();
            existing.added_at = Utc::now();
            existing.expires_at = None;
            existing.confidence = confidence;
            inserted = false;
        } else {
            let indicator_type = indicator_type_for_value(&domain).to_string();
            self.entries.push(BlacklistEntry {
                domain,
                indicator_type,
                threat_type,
                severity,
                description,
                source: "custom".to_string(),
                added_at: Utc::now(),
                expires_at: None,
                confidence,
            });
        }

        self.updated_at = Utc::now();
        self.refresh_custom_source();
        inserted
    }

    pub fn remove_custom_entry(&mut self, domain: &str) -> bool {
        let before = self.entries.len();
        self.entries
            .retain(|entry| !(entry.domain == domain && entry.source == "custom"));
        let removed = self.entries.len() != before;
        if removed {
            self.updated_at = Utc::now();
            self.refresh_custom_source();
        }
        removed
    }

    pub fn replace_enterprise_source_entries(
        &mut self,
        source_name: &str,
        mut entries: Vec<BlacklistEntry>,
    ) -> usize {
        self.entries.retain(|entry| entry.source != source_name);
        let count = entries.len();
        for entry in entries.drain(..) {
            self.insert_entry(entry);
        }
        self.sources.retain(|source| source.name != source_name);
        self.sources.push(DataSource {
            name: source_name.to_string(),
            url: None,
            homepage: None,
            authority: Some("enterprise adapter".to_string()),
            format: Some("enterprise".to_string()),
            refresh_hint: Some("configured".to_string()),
            updated_at: Utc::now(),
            entry_count: count,
            previous_entry_count: None,
            last_error: None,
            last_success_at: Some(Utc::now()),
            consecutive_failures: 0,
        });
        self.updated_at = Utc::now();
        count
    }

    fn to_enterprise_package_bytes(&self) -> Result<Vec<u8>> {
        self.to_enterprise_package_bytes_with_options(None)
    }

    fn to_enterprise_package_bytes_with_options(
        &self,
        signing_key: Option<&[u8]>,
    ) -> Result<Vec<u8>> {
        let json = self.to_enterprise_package_json_with_options(signing_key)?;
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(json.as_bytes())?;
        let compressed = encoder.finish()?;

        let mut bytes = Vec::with_capacity(PACKAGE_BINARY_MAGIC.len() + compressed.len());
        bytes.extend_from_slice(PACKAGE_BINARY_MAGIC);
        bytes.extend_from_slice(&compressed);
        Ok(bytes)
    }

    fn to_enterprise_package_json_with_options(
        &self,
        signing_key: Option<&[u8]>,
    ) -> Result<String> {
        let generated_at = Utc::now();
        let payload_json = serde_json::to_vec(self)?;
        let payload_sha256 = sha256_hex(&payload_json);
        let (signature_alg, signature) = if let Some(key) = signing_key {
            (
                Some(crate::detector::package_sign::SIG_ALG_HMAC_SHA256.to_string()),
                Some(crate::detector::package_sign::sign_payload_hash(
                    key,
                    &payload_sha256,
                )),
            )
        } else {
            (None, None)
        };
        let package = ThreatIntelPackage {
            magic: PACKAGE_MAGIC.to_string(),
            schema: PACKAGE_SCHEMA.to_string(),
            package_id: format!("bltip-{}", generated_at.format("%Y%m%d%H%M%S")),
            generated_at,
            producer: "BlackLink Scanner".to_string(),
            producer_host: producer_host(),
            classification: "internal-use".to_string(),
            payload_sha256: Some(payload_sha256),
            signature_alg,
            signature,
            source_summary: self
                .sources
                .iter()
                .map(|source| format!("{}:{}", source.name, source.entry_count))
                .collect(),
            payload: self.clone(),
        };

        Ok(serde_json::to_string_pretty(&package)?)
    }

    fn parse_package_json(content: &str) -> Result<Self> {
        if let Ok(package) = serde_json::from_str::<ThreatIntelPackage>(content) {
            if package.magic != PACKAGE_MAGIC || package.schema != PACKAGE_SCHEMA {
                anyhow::bail!(
                    "unsupported threat package: magic={}, schema={}",
                    package.magic,
                    package.schema
                );
            }
            if let Some(expected) = &package.payload_sha256 {
                let actual = sha256_hex(&serde_json::to_vec(&package.payload)?);
                if !expected.eq_ignore_ascii_case(&actual) {
                    anyhow::bail!("threat package integrity check failed");
                }
            }
            return Ok(package.payload);
        }

        anyhow::bail!("invalid BlackLink threat intelligence package")
    }

    fn insert_entry(&mut self, entry: BlacklistEntry) {
        if !self
            .entries
            .iter()
            .any(|e| e.domain == entry.domain && e.source == entry.source)
        {
            self.entries.push(entry);
        }
    }

    fn remove_entries_from_source(&mut self, source_name: &str) {
        if source_name == "custom" {
            return;
        }
        self.entries.retain(|entry| entry.source != source_name);
    }

    fn remove_retired_builtin_sources(&mut self) {
        self.entries
            .retain(|entry| !RETIRED_BUILTIN_SOURCES.contains(&entry.source.as_str()));
        self.sources
            .retain(|source| !RETIRED_BUILTIN_SOURCES.contains(&source.name.as_str()));
    }

    fn refresh_custom_source(&mut self) {
        let count = self
            .entries
            .iter()
            .filter(|entry| entry.source == "custom")
            .count();

        self.sources.retain(|source| source.name != "custom");
        if count > 0 {
            self.sources.push(DataSource {
                name: "custom".to_string(),
                url: None,
                homepage: None,
                authority: Some("local analyst".to_string()),
                format: Some("manual".to_string()),
                refresh_hint: None,
                updated_at: Utc::now(),
                entry_count: count,
                previous_entry_count: None,
                last_error: None,
                last_success_at: Some(Utc::now()),
                consecutive_failures: 0,
            });
        }
    }

    fn upsert_source(&mut self, source: &RemoteSource, entry_count: usize, url: &str) {
        let previous = self.sources.iter().find(|s| s.name == source.name).cloned();
        self.sources.retain(|s| s.name != source.name);
        self.sources.push(DataSource {
            name: source.name.clone(),
            url: Some(url.to_string()),
            homepage: Some(source.homepage.to_string()),
            authority: Some(source.authority.to_string()),
            format: Some(source.format.name().to_string()),
            refresh_hint: Some(source.refresh_hint.to_string()),
            updated_at: Utc::now(),
            entry_count,
            previous_entry_count: previous.as_ref().map(|s| s.entry_count),
            last_error: None,
            last_success_at: Some(Utc::now()),
            consecutive_failures: 0,
        });
    }

    fn mark_source_failure(&mut self, name: &str, error: &str) {
        if let Some(source) = self.sources.iter_mut().find(|source| source.name == name) {
            source.last_error = Some(error.to_string());
            source.consecutive_failures = source.consecutive_failures.saturating_add(1);
            source.updated_at = Utc::now();
        }
    }
}

pub fn source_health_warning(source: &DataSource) -> Option<String> {
    if source.consecutive_failures >= 3 {
        return Some(format!(
            "{} has failed {} consecutive update(s)",
            source.name, source.consecutive_failures
        ));
    }

    if let Some(previous) = source.previous_entry_count {
        if previous >= 100 {
            let current = source.entry_count;
            if current < previous / 2 {
                return Some(format!(
                    "{} entries dropped sharply: {} -> {}",
                    source.name, previous, current
                ));
            }
            if current > previous.saturating_mul(2) {
                return Some(format!(
                    "{} entries increased sharply: {} -> {}",
                    source.name, previous, current
                ));
            }
        }
    }

    if let Some(last_success_at) = source.last_success_at {
        let age_days = Utc::now().signed_duration_since(last_success_at).num_days();
        if age_days >= 7 {
            return Some(format!(
                "{} has not updated successfully for {} day(s)",
                source.name, age_days
            ));
        }
    }

    None
}

include!("blacklist_remote.inc.rs");

#[cfg(test)]
#[path = "blacklist_tests.rs"]
mod tests;
