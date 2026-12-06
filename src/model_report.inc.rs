// Policy audit, ScanReport, inventory types/impls for crate::model.
// Included into model.rs (#2144). Same module — private helpers stay visible.
// **No behavior change.**

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyAudit {
    /// Effective profile name if any (quick/incident/deep/offline/custom).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    pub max_depth: usize,
    pub concurrency: usize,
    pub respect_robots: bool,
    pub render_js: bool,
    /// Declarative extract-pack paths applied during crawl extract (if any).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extract_packs: Vec<String>,
    pub enable_heuristic: bool,
    /// Active heuristic module IDs (empty when master off).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub heuristic_modules: Vec<String>,
    /// Compact summary: `all` / `off` / comma-separated IDs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heuristic_modules_summary: Option<String>,
    /// Declarative heuristic-pack paths applied during detect (if any).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub heuristic_packs: Vec<String>,
    /// True when enterprise gate requires signed heuristic-packs.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub heuristic_pack_require_signature: bool,
    /// Compact integrity summary from loaded packs (signed_ok/unsigned/...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heuristic_pack_integrity: Option<String>,
    pub enable_dns_resolution: bool,
    pub verify_external_redirects: bool,
    /// When true, external redirect verification will not follow hops into private space.
    #[serde(default = "default_true_policy")]
    pub block_private_redirects: bool,
    pub ignore_static: bool,
    pub follow_redirects: bool,
    pub verify_ssl: bool,
    /// When true, HTTPS final targets may include leaf TLS cert metadata.
    #[serde(default = "default_true_policy")]
    pub enrich_tls_certs: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowlist_file: Option<String>,
    /// Local threat package entry count when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threat_package_entries: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threat_package_age_hours: Option<u64>,
    pub tool_version: String,
    /// Operator confirmed authorized scanning of the target(s).
    #[serde(default)]
    pub authorization_acknowledged: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanReport {
    /// Report schema for consumers (v2 adds findings metadata + policy audit).
    #[serde(default = "default_report_schema")]
    pub schema_version: String,
    pub target: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub duration_secs: f64,
    pub total_pages: usize,
    pub total_links: usize,
    pub internal_links: usize,
    pub external_links: usize,
    #[serde(default)]
    pub observed_external_links: Vec<String>,
    /// Install-package URLs observed (same-site or external): .wgt/.apk/.ipa/.exe…
    /// Complements findings so IR can inventory update channels even at Low severity.
    #[serde(default)]
    pub observed_package_urls: Vec<String>,
    /// Primary findings list (legacy field name kept for compatibility).
    pub suspicious_domains: Vec<DetectionResult>,
    pub overall_severity: Severity,
    pub incident_response: IncidentResponse,
    pub errors: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline_diff: Option<BaselineDiff>,
    /// Effective scan policy snapshot for audit/reproducibility.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_audit: Option<PolicyAudit>,
    /// Highest pipeline stage reached during the scan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_stage: Option<ScanStage>,
    /// Discovery/seed quality metrics for analyst reproducibility.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discovery: Option<DiscoveryStats>,
}

fn default_report_schema() -> String {
    "blacklink.report.v2".to_string()
}

fn default_true_policy() -> bool {
    true
}

impl ScanReport {
    pub fn rebuild_incident_response(&mut self) {
        let actionable: Vec<DetectionResult> = self
            .suspicious_domains
            .iter()
            .filter(|f| f.is_actionable())
            .cloned()
            .collect();
        self.incident_response = IncidentResponse::from_findings(&actionable, &self.errors);
        self.overall_severity = actionable
            .iter()
            .map(|d| d.severity.clone())
            .max()
            .unwrap_or(Severity::Low);
    }

    pub fn findings(&self) -> &[DetectionResult] {
        &self.suspicious_domains
    }

    pub fn findings_mut(&mut self) -> &mut Vec<DetectionResult> {
        &mut self.suspicious_domains
    }

    pub fn ensure_finding_fingerprints(&mut self) {
        for finding in &mut self.suspicious_domains {
            finding.ensure_fingerprint();
        }
    }

}

/// Lightweight retained-evidence stats after/before reclaim (GUI / ops hygiene).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RetainedEvidenceWeight {
    pub findings: usize,
    pub occurrences: usize,
    pub observed_external_links: usize,
    pub errors: usize,
    pub snippet_chars: usize,
}

impl ScanReport {
    /// Shrink report-owned buffers after scan so GUI/CLI RSS can fall (v3 Phase C/C++).
    ///
    /// Does **not** drop findings. Truncates oversized evidence snippets / redirect
    /// chains, caps occurrences/explanations, and caps observed-external URL inventory.
    pub fn reclaim_heavy_buffers(&mut self) {
        use crate::resource::{
            MAX_FINDING_EXPLANATIONS, MAX_FINDING_RECOMMENDED_BLOCKS, MAX_FINDING_TEXT_CHARS,
            MAX_GUI_OBSERVED_EXTERNAL_LINKS, MAX_OCCURRENCES_PER_FINDING,
            MAX_OCCURRENCE_SNIPPET_CHARS, MAX_REDIRECT_CHAIN_STEPS, MAX_REPORT_ERRORS,
        };

        fn truncate_chars(s: &mut String, max_chars: usize) {
            if s.chars().count() > max_chars {
                let trimmed: String = s.chars().take(max_chars.saturating_sub(1)).collect();
                *s = format!("{trimmed}…");
            }
            s.shrink_to_fit();
        }

        if self.observed_external_links.len() > MAX_GUI_OBSERVED_EXTERNAL_LINKS {
            self.observed_external_links
                .truncate(MAX_GUI_OBSERVED_EXTERNAL_LINKS);
        }
        self.observed_external_links.shrink_to_fit();
        self.observed_package_urls.shrink_to_fit();

        if self.errors.len() > MAX_REPORT_ERRORS {
            self.errors.truncate(MAX_REPORT_ERRORS);
        }
        for err in &mut self.errors {
            truncate_chars(err, MAX_FINDING_TEXT_CHARS);
        }
        self.errors.shrink_to_fit();

        for finding in &mut self.suspicious_domains {
            finding.ensure_fingerprint();

            if finding.occurrences.len() > MAX_OCCURRENCES_PER_FINDING {
                // Keep earliest evidence; later duplicates are lower value for in-memory triage.
                finding.occurrences.truncate(MAX_OCCURRENCES_PER_FINDING);
            }
            if finding.explanations.len() > MAX_FINDING_EXPLANATIONS {
                finding.explanations.truncate(MAX_FINDING_EXPLANATIONS);
            }
            if finding.recommended_blocks.len() > MAX_FINDING_RECOMMENDED_BLOCKS {
                finding
                    .recommended_blocks
                    .truncate(MAX_FINDING_RECOMMENDED_BLOCKS);
            }
            for exp in &mut finding.explanations {
                truncate_chars(exp, MAX_FINDING_TEXT_CHARS);
            }
            for blk in &mut finding.recommended_blocks {
                truncate_chars(blk, MAX_FINDING_TEXT_CHARS);
            }
            finding.explanations.shrink_to_fit();
            finding.recommended_blocks.shrink_to_fit();

            for occ in &mut finding.occurrences {
                if let Some(snip) = occ.snippet.as_mut() {
                    if snip.chars().count() > MAX_OCCURRENCE_SNIPPET_CHARS {
                        let trimmed: String = snip
                            .chars()
                            .take(MAX_OCCURRENCE_SNIPPET_CHARS.saturating_sub(1))
                            .collect();
                        *snip = format!("{trimmed}…");
                    }
                    snip.shrink_to_fit();
                }
                if let Some(ver) = occ.verification.as_mut() {
                    if ver.redirect_chain.len() > MAX_REDIRECT_CHAIN_STEPS {
                        ver.redirect_chain.truncate(MAX_REDIRECT_CHAIN_STEPS);
                    }
                    ver.redirect_chain.shrink_to_fit();
                    ver.resolved_ips.shrink_to_fit();
                }
                occ.page_url.shrink_to_fit();
                occ.link_url.shrink_to_fit();
                occ.source_tag.shrink_to_fit();
                occ.source_file.shrink_to_fit();
            }
            finding.occurrences.shrink_to_fit();
            finding.domain.shrink_to_fit();
            truncate_chars(&mut finding.matched_rule, MAX_FINDING_TEXT_CHARS);
            truncate_chars(&mut finding.recommendation, MAX_FINDING_TEXT_CHARS);
            finding.fingerprint.shrink_to_fit();
        }
        self.suspicious_domains.shrink_to_fit();
        self.target.shrink_to_fit();
    }

    /// Approximate retained evidence weight for RSS / reclaim UX (not precise RSS).
    pub fn retained_evidence_weight(&self) -> RetainedEvidenceWeight {
        let mut occurrences = 0usize;
        let mut snippet_chars = 0usize;
        for f in &self.suspicious_domains {
            occurrences += f.occurrences.len();
            for o in &f.occurrences {
                if let Some(s) = &o.snippet {
                    snippet_chars = snippet_chars.saturating_add(s.chars().count());
                }
            }
        }
        RetainedEvidenceWeight {
            findings: self.suspicious_domains.len(),
            occurrences,
            observed_external_links: self.observed_external_links.len(),
            errors: self.errors.len(),
            snippet_chars,
        }
    }

    pub fn set_finding_status(&mut self, fingerprint: &str, status: FindingStatus) -> bool {
        if let Some(finding) = self.suspicious_domains.iter_mut().find(|f| {
            f.fingerprint == fingerprint || (f.fingerprint.is_empty() && f.domain == fingerprint)
        }) {
            finding.status = status;
            self.rebuild_incident_response();
            true
        } else {
            false
        }
    }

    pub fn set_finding_note(&mut self, fingerprint: &str, note: Option<String>) -> bool {
        if let Some(finding) = self.suspicious_domains.iter_mut().find(|f| {
            f.fingerprint == fingerprint || (f.fingerprint.is_empty() && f.domain == fingerprint)
        }) {
            finding.analyst_note = note.filter(|s| !s.trim().is_empty());
            true
        } else {
            false
        }
    }

    pub fn apply_finding_triage(
        &mut self,
        fingerprint: &str,
        status: Option<FindingStatus>,
        note: Option<String>,
    ) -> bool {
        let mut hit = false;
        if let Some(status) = status {
            hit |= self.set_finding_status(fingerprint, status);
        }
        if note.is_some() {
            hit |= self.set_finding_note(fingerprint, note);
        }
        if hit {
            self.rebuild_incident_response();
        }
        hit
    }

    /// Apply the same triage status/note to many findings (fingerprint or domain match).
    /// Returns number of findings updated.
    pub fn bulk_apply_finding_triage(
        &mut self,
        selectors: &[String],
        status: Option<FindingStatus>,
        note: Option<String>,
    ) -> usize {
        let mut count = 0usize;
        for selector in selectors {
            if self.apply_finding_triage(selector, status.clone(), note.clone()) {
                count += 1;
            }
        }
        count
    }

    /// Collect fingerprints matching optional status + free-text contains filter.
    pub fn finding_fingerprints_matching(
        &self,
        only_status: Option<&FindingStatus>,
        contains: Option<&str>,
    ) -> Vec<String> {
        self.finding_fingerprints_matching_ex(only_status, contains, false, false, None, None)
    }

    /// Fingerprints matching status/text plus optional placement/source filters (CLI/GUI parity).
    pub fn finding_fingerprints_matching_ex(
        &self,
        only_status: Option<&FindingStatus>,
        contains: Option<&str>,
        hidden_only: bool,
        injection_only: bool,
        min_severity: Option<&Severity>,
        source_tag: Option<&str>,
    ) -> Vec<String> {
        self.findings_matching_ex(
            only_status,
            contains,
            hidden_only,
            injection_only,
            min_severity,
            source_tag,
        )
        .into_iter()
        .map(|f| {
            if f.fingerprint.is_empty() {
                f.domain.clone()
            } else {
                f.fingerprint.clone()
            }
        })
        .collect()
    }

    /// Findings matching the same filter set used by CLI `case findings` / GUI Findings queue.
    pub fn findings_matching_ex(
        &self,
        only_status: Option<&FindingStatus>,
        contains: Option<&str>,
        hidden_only: bool,
        injection_only: bool,
        min_severity: Option<&Severity>,
        source_tag: Option<&str>,
    ) -> Vec<&DetectionResult> {
        let q = contains
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty());
        let tag_q = source_tag
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty());
        self.suspicious_domains
            .iter()
            .filter(|f| {
                if let Some(status) = only_status {
                    if &f.status != status {
                        return false;
                    }
                }
                if let Some(min) = min_severity {
                    if &f.severity < min {
                        return false;
                    }
                }
                if hidden_only && !f.has_hidden_occurrence() {
                    return false;
                }
                if injection_only && !f.has_injection_occurrence() {
                    return false;
                }
                if let Some(tag) = &tag_q {
                    if !f.has_source_tag_containing(tag) {
                        return false;
                    }
                }
                if let Some(q) = &q {
                    let sources = f
                        .occurrences
                        .iter()
                        .map(|o| o.source_tag.as_str())
                        .collect::<Vec<_>>()
                        .join(" ");
                    let hay = format!(
                        "{} {} {} {} {}",
                        f.domain, f.matched_rule, f.fingerprint, f.threat_type, sources
                    )
                    .to_ascii_lowercase();
                    if !hay.contains(q) {
                        return false;
                    }
                }
                true
            })
            .collect()
    }

    /// Collect unique IOC domains/URLs (+ fingerprints) from filtered findings.
    /// Shared by CLI `case iocs` and GUI Copy/Export filtered IOCs.
    pub fn collect_iocs_matching_ex(
        &self,
        only_status: Option<&FindingStatus>,
        contains: Option<&str>,
        hidden_only: bool,
        injection_only: bool,
        min_severity: Option<&Severity>,
        source_tag: Option<&str>,
    ) -> FilteredIocs {
        collect_iocs_from_findings(self.findings_matching_ex(
            only_status,
            contains,
            hidden_only,
            injection_only,
            min_severity,
            source_tag,
        ))
    }

    pub fn open_finding_count(&self) -> usize {
        self.suspicious_domains
            .iter()
            .filter(|f| f.is_actionable())
            .count()
    }

    /// Build external host inventory from observed links + findings.
    pub fn inventory(&self) -> ScanInventory {
        use std::collections::BTreeMap;
        #[derive(Default)]
        struct Acc {
            url_count: usize,
            sample_urls: Vec<String>,
        }
        let mut by_host: BTreeMap<String, Acc> = BTreeMap::new();
        for raw in &self.observed_external_links {
            let host = extract_host_from_url(raw);
            if host.is_empty() {
                continue;
            }
            let entry = by_host.entry(host).or_default();
            entry.url_count += 1;
            if entry.sample_urls.len() < 5 {
                entry.sample_urls.push(raw.clone());
            }
        }

        // Also include finding-only hosts (exact domain indicators) so triage assets appear even if
        // the raw URL inventory missed them.
        for finding in &self.suspicious_domains {
            let host = finding.domain.trim().to_ascii_lowercase();
            if host.is_empty() {
                continue;
            }
            by_host.entry(host).or_default();
        }

        let mut hosts = Vec::with_capacity(by_host.len());
        let mut suspicious_hosts = 0usize;
        let mut open_suspicious_hosts = 0usize;
        for (host, acc) in by_host {
            let related: Vec<&DetectionResult> = self
                .suspicious_domains
                .iter()
                .filter(|f| {
                    let d = f.domain.trim().to_ascii_lowercase();
                    d == host
                        || host.ends_with(&format!(".{d}"))
                        || d.ends_with(&format!(".{host}"))
                })
                .collect();
            let finding_count = related.len();
            let open_finding_count = related.iter().filter(|f| f.is_actionable()).count();
            let max_severity = related.iter().map(|f| f.severity.clone()).max();
            if finding_count > 0 {
                suspicious_hosts += 1;
            }
            if open_finding_count > 0 {
                open_suspicious_hosts += 1;
            }
            hosts.push(InventoryHost {
                host,
                url_count: acc.url_count,
                sample_urls: acc.sample_urls,
                finding_count,
                open_finding_count,
                max_severity,
                finding_fingerprints: related
                    .iter()
                    .map(|f| {
                        if f.fingerprint.is_empty() {
                            finding_fingerprint(&f.domain, &f.threat_type, &f.matched_rule)
                        } else {
                            f.fingerprint.clone()
                        }
                    })
                    .collect(),
            });
        }

        hosts.sort_by(|a, b| {
            b.open_finding_count
                .cmp(&a.open_finding_count)
                .then(b.finding_count.cmp(&a.finding_count))
                .then(b.url_count.cmp(&a.url_count))
                .then(a.host.cmp(&b.host))
        });

        ScanInventory {
            external_urls: self.observed_external_links.len(),
            external_hosts: hosts.len(),
            suspicious_hosts,
            open_suspicious_hosts,
            hosts,
        }
    }
}

/// Aggregated external asset inventory derived from a scan report (v2 Analyst Workspace).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ScanInventory {
    pub external_urls: usize,
    pub external_hosts: usize,
    pub suspicious_hosts: usize,
    pub open_suspicious_hosts: usize,
    pub hosts: Vec<InventoryHost>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryHost {
    pub host: String,
    pub url_count: usize,
    pub sample_urls: Vec<String>,
    pub finding_count: usize,
    pub open_finding_count: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_severity: Option<Severity>,
    /// Fingerprints of related findings (for triage jump).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub finding_fingerprints: Vec<String>,
}

fn extract_host_from_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Ok(u) = url::Url::parse(trimmed) {
        if let Some(host) = u.host_str() {
            return host.trim_end_matches('.').to_ascii_lowercase();
        }
    }
    // Fallback for schemeless or partially malformed values.
    let candidate = trimmed
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split(['/', '?', '#', ' '])
        .next()
        .unwrap_or("")
        .split('@')
        .last()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .trim()
        .trim_end_matches('.');
    if candidate.is_empty() || !candidate.contains('.') {
        return String::new();
    }
    candidate.to_ascii_lowercase()
}
