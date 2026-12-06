//! Shared IR domain model (findings, reports, stages, triage, policy audit).
//!
//! Heavy in-memory report fields reclaim through `resource` caps after scan/export
//! (occurrences, snippets, observed externals). Operator UI labels live in GUI/`labels`.
//!
//! Unit tests live in `model_tests.rs` / `model_reclaim_tests.rs` (#2135 file-size SRP).
//! Report/inventory impls: `model_report.inc.rs` (#2144).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ThreatType {
    Illegal,
    Phishing,
    Malware,
    Redirect,
    Scam,
    SuspiciousTld,
    DirectIp,
    Hidden,
    Obfuscation,
    NetworkAbuse,
    Custom,
}

impl std::fmt::Display for ThreatType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Illegal => write!(f, "Illegal"),
            Self::Phishing => write!(f, "Phishing"),
            Self::Malware => write!(f, "Malware"),
            Self::Redirect => write!(f, "Redirect"),
            Self::Scam => write!(f, "Scam"),
            Self::SuspiciousTld => write!(f, "SuspiciousTld"),
            Self::DirectIp => write!(f, "DirectIp"),
            Self::Hidden => write!(f, "Hidden"),
            Self::Obfuscation => write!(f, "Obfuscation"),
            Self::NetworkAbuse => write!(f, "NetworkAbuse"),
            Self::Custom => write!(f, "Custom"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Low => write!(f, "Low"),
            Self::Medium => write!(f, "Medium"),
            Self::High => write!(f, "High"),
            Self::Critical => write!(f, "Critical"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum IncidentPriority {
    P1,
    P2,
    P3,
    P4,
}

impl std::fmt::Display for IncidentPriority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::P1 => write!(f, "P1 - active compromise likely"),
            Self::P2 => write!(f, "P2 - high risk external injection"),
            Self::P3 => write!(f, "P3 - suspicious exposure"),
            Self::P4 => write!(f, "P4 - no immediate finding"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseAction {
    pub phase: String,
    pub action: String,
    pub owner_hint: String,
    pub evidence_hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentResponse {
    pub priority: IncidentPriority,
    pub confidence: u8,
    pub verdict: String,
    pub immediate_actions: Vec<ResponseAction>,
    pub evidence_to_collect: Vec<String>,
    pub ioc_domains: Vec<String>,
    pub ioc_urls: Vec<String>,
    pub timeline_questions: Vec<String>,
    pub recovery_checks: Vec<String>,
    pub references: Vec<String>,
}

impl IncidentResponse {
    pub fn from_findings(findings: &[DetectionResult], errors: &[String]) -> Self {
        let highest = findings
            .iter()
            .map(|d| &d.severity)
            .max()
            .cloned()
            .unwrap_or(Severity::Low);

        let priority = match highest {
            Severity::Critical => IncidentPriority::P1,
            Severity::High => IncidentPriority::P2,
            Severity::Medium => IncidentPriority::P3,
            Severity::Low => {
                if findings.is_empty() {
                    IncidentPriority::P4
                } else {
                    IncidentPriority::P3
                }
            }
        };

        let mut domains = BTreeSet::new();
        let mut urls = BTreeSet::new();
        let mut has_hidden = false;
        let mut has_redirect = false;
        let mut has_malware_or_phish = false;

        for finding in findings {
            domains.insert(finding.domain.clone());
            has_hidden |= finding.threat_type == ThreatType::Hidden;
            has_redirect |= finding.threat_type == ThreatType::Redirect;
            has_malware_or_phish |= matches!(
                finding.threat_type,
                ThreatType::Malware | ThreatType::Phishing | ThreatType::Scam
            );
            for occurrence in &finding.occurrences {
                urls.insert(occurrence.link_url.clone());
            }
        }

        let mut confidence: u8 = match highest {
            Severity::Critical => 90,
            Severity::High => 80,
            Severity::Medium => 60,
            Severity::Low => 35,
        };
        if findings.is_empty() {
            confidence = 20;
        } else if findings.iter().any(|d| d.matched_rule.contains("TLD")) {
            confidence = confidence.saturating_sub(10);
        }
        if errors.len() > 5 {
            confidence = confidence.saturating_sub(5);
        }

        let verdict = if findings.is_empty() {
            "No suspicious external link was detected in the crawled scope. Keep routine monitoring and review crawler errors.".to_string()
        } else if has_redirect {
            "Suspicious redirect path detected. Treat as a possible web compromise until source code and access logs prove otherwise.".to_string()
        } else if has_hidden {
            "Hidden or abnormal link placement detected. Prioritize source review for injected templates, widgets, and cached content.".to_string()
        } else if has_malware_or_phish {
            "High-risk malicious, phishing, or scam indicator detected. Start incident handling and preserve evidence before cleanup.".to_string()
        } else {
            "Suspicious external indicator detected. Validate business ownership and monitor for repeat appearance.".to_string()
        };

        Self {
            priority,
            confidence,
            verdict,
            immediate_actions: vec![
                ResponseAction {
                    phase: "Identify".to_string(),
                    action: "Confirm the affected URL, source tag, matched rule, and first-seen time from this report.".to_string(),
                    owner_hint: "Incident commander / web owner".to_string(),
                    evidence_hint: "Scan report, page URL, link URL, screenshot if available".to_string(),
                },
                ResponseAction {
                    phase: "Contain".to_string(),
                    action: "Disable or remove the suspicious link, redirect, widget, or compromised template after preserving a copy.".to_string(),
                    owner_hint: "Web operations".to_string(),
                    evidence_hint: "Original file hash, changed file hash, deployment record".to_string(),
                },
                ResponseAction {
                    phase: "Eradicate".to_string(),
                    action: "Search the codebase, CMS database, object storage, and scheduled tasks for the same domains and URLs.".to_string(),
                    owner_hint: "Application / platform team".to_string(),
                    evidence_hint: "Search output, repository commit, CMS audit trail".to_string(),
                },
                ResponseAction {
                    phase: "Recover".to_string(),
                    action: "Redeploy known-good content, purge CDN/cache, rotate credentials if write access is suspicious, then rescan.".to_string(),
                    owner_hint: "Web operations / security".to_string(),
                    evidence_hint: "Recovery ticket, cache purge ID, follow-up clean scan".to_string(),
                },
                ResponseAction {
                    phase: "Lessons learned".to_string(),
                    action: "Document root cause, dwell time, affected assets, detection gap, and a preventive control owner.".to_string(),
                    owner_hint: "Security lead".to_string(),
                    evidence_hint: "Post-incident review notes and control backlog item".to_string(),
                },
            ],
            evidence_to_collect: vec![
                "Raw HTML/page source for each occurrence before cleanup".to_string(),
                "Web server, reverse proxy, CDN, WAF, and CMS audit logs covering at least 24h before first detection".to_string(),
                "Recent deployment history, plugin/theme changes, and admin login events".to_string(),
                "File hashes and timestamps for modified templates, scripts, and configuration".to_string(),
                "Network/DNS logs for outbound callbacks to the listed indicators, if available".to_string(),
            ],
            ioc_domains: domains.into_iter().collect(),
            ioc_urls: urls.into_iter().collect(),
            timeline_questions: vec![
                "When was the suspicious link first visible to users or crawlers?".to_string(),
                "Which account, deployment, plugin, or scheduled job last modified the affected page?".to_string(),
                "Did logs show successful admin login, file upload, or API write activity near that time?".to_string(),
                "Were visitors redirected, or was the link only present in page source?".to_string(),
            ],
            recovery_checks: vec![
                "Run a clean rescan after containment and again after cache/CDN purge".to_string(),
                "Verify search engines and security monitoring no longer observe the indicator".to_string(),
                "Add temporary monitoring for the IOC domains, suspicious TLDs, and modified paths".to_string(),
                "Close the incident only after owner sign-off and a documented root cause".to_string(),
            ],
            references: vec![
                "NIST SP 800-61 Rev.3 incident response lifecycle".to_string(),
                "CISA Cybersecurity Incident and Vulnerability Response Playbooks".to_string(),
                "SANS Incident Handler's Handbook process phases".to_string(),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum LinkType {
    Internal,
    External,
}

impl std::fmt::Display for LinkType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Internal => write!(f, "Internal"),
            Self::External => write!(f, "External"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedLink {
    pub href: String,
    pub resolved_url: Option<String>,
    pub link_type: LinkType,
    pub source_tag: String,
    pub visible: bool,
    pub source_file: String,
    pub line_hint: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct CrawledPage {
    pub url: String,
    pub canonical_url: Option<String>,
    pub links: Vec<ExtractedLink>,
    /// True when headless render was attempted for this page.
    pub render_attempted: bool,
    /// True when headless dump-dom returned a body for this page.
    pub render_succeeded: bool,
}

#[derive(Debug, Clone)]
pub struct CrawlProgress {
    pub pages_scanned: usize,
    pub links_found: usize,
    pub queue_len: usize,
    pub current_url: String,
    pub current_page_url: Option<String>,
    pub elapsed_secs: f64,
    pub suspicious_domains: Vec<DetectionResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Occurrence {
    pub page_url: String,
    pub link_url: String,
    pub source_tag: String,
    pub source_file: String,
    pub line_hint: Option<usize>,
    pub snippet: Option<String>,
    /// Whether the extracted link was considered visible in page context.
    #[serde(default = "default_true_visible")]
    pub visible: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verification: Option<LinkVerification>,
}

fn default_true_visible() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LinkVerification {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub http_status: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_url: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub redirect_chain: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resolved_ips: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network_owner: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cdn_provider: Option<String>,
    /// Leaf certificate subject (CN/O summary).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls_subject: Option<String>,
    /// Leaf certificate issuer summary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls_issuer: Option<String>,
    /// Not-before (RFC3339 / ASN.1 time string).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls_not_before: Option<String>,
    /// Not-after (RFC3339 / ASN.1 time string).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls_not_after: Option<String>,
    /// True when wall-clock is after not_after.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls_is_expired: Option<bool>,
    /// True when subject == issuer (common self-signed signal).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls_is_self_signed: Option<bool>,
    /// Compact SAN / DNS names (capped).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tls_san: Vec<String>,
}

impl LinkVerification {
    /// Compact one-line TLS summary for CLI/GUI.
    pub fn tls_chip_line(&self) -> String {
        let mut parts = Vec::new();
        if let Some(s) = &self.tls_subject {
            parts.push(format!("subject={s}"));
        }
        if let Some(s) = &self.tls_issuer {
            parts.push(format!("issuer={s}"));
        }
        if let Some(s) = &self.tls_not_after {
            parts.push(format!("not_after={s}"));
        }
        if self.tls_is_expired == Some(true) {
            parts.push("EXPIRED".into());
        }
        if self.tls_is_self_signed == Some(true) {
            parts.push("self-signed".into());
        }
        if !self.tls_san.is_empty() {
            parts.push(format!(
                "san={}",
                self.tls_san
                    .iter()
                    .take(3)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        }
        parts.join(" | ")
    }
}

/// Analyst triage status for a finding (v2).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum FindingStatus {
    #[default]
    Open,
    Confirmed,
    FalsePositive,
    Suppressed,
}

impl std::fmt::Display for FindingStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Open => write!(f, "Open"),
            Self::Confirmed => write!(f, "Confirmed"),
            Self::FalsePositive => write!(f, "FalsePositive"),
            Self::Suppressed => write!(f, "Suppressed"),
        }
    }
}

/// Pipeline stage for progress visualization (v2 ScanService).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScanStage {
    Queued,
    Discover,
    Crawl,
    Match,
    Verify,
    Report,
    Finished,
    Cancelled,
}

impl ScanStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Discover => "discover",
            Self::Crawl => "crawl",
            Self::Match => "match",
            Self::Verify => "verify",
            Self::Report => "report",
            Self::Finished => "finished",
            Self::Cancelled => "cancelled",
        }
    }
}

/// Stable finding fingerprint used for baseline/diff and triage identity.
pub fn finding_fingerprint(domain: &str, threat_type: &ThreatType, matched_rule: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    domain.to_ascii_lowercase().hash(&mut hasher);
    threat_type.to_string().hash(&mut hasher);
    matched_rule.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// Analyst-facing evidence density summary for one finding (CLI/GUI/report parity).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct EvidenceDensity {
    pub total_occurrences: usize,
    pub hidden_count: usize,
    pub injection_count: usize,
    pub unique_pages: usize,
    pub unique_source_files: usize,
    /// Top source tags as (tag, count), highest first.
    pub tag_counts: Vec<(String, usize)>,
    /// Up to N representative tags for compact chips.
    pub primary_tags: Vec<String>,
}

/// Default max timeline steps in list/report previews (CLI findings compact,
/// terminal/HTML reports, GUI Findings detail collapsed mode). Full list via
/// case evidence / GUI expand / --timeline with higher limit.
pub const DEFAULT_EVIDENCE_TIMELINE_PREVIEW_STEPS: usize = 8;

/// One step on the analyst evidence timeline (review-ordered occurrence).
/// Shared by CLI `case findings` / `case evidence`, GUI Findings pane, and reports.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EvidenceTimelineStep {
    /// 1-based position in review order (injection → hidden → tag → page).
    pub step: usize,
    pub source_tag: String,
    pub visible: bool,
    pub is_injection: bool,
    pub page_url: String,
    pub link_url: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source_file: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_hint: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

impl EvidenceTimelineStep {
    /// Compact priority badge: I (injection) / H (hidden) / V (visible).
    pub fn priority_badge(&self) -> &'static str {
        if self.is_injection {
            "I"
        } else if !self.visible {
            "H"
        } else {
            "V"
        }
    }

    /// Human priority label for timeline rails.
    pub fn priority_label(&self, zh: bool) -> &'static str {
        if self.is_injection {
            if zh {
                "注入"
            } else {
                "injection"
            }
        } else if !self.visible {
            if zh {
                "隐藏"
            } else {
                "hidden"
            }
        } else if zh {
            "可见"
        } else {
            "visible"
        }
    }

    /// Single-line CLI/report timeline entry.
    /// Example: `[1] [I] server-injection · hidden · https://evil.example/x · page=https://v/a`
    pub fn format_line(&self, zh: bool) -> String {
        let vis = if self.visible {
            if zh {
                "可见"
            } else {
                "visible"
            }
        } else if zh {
            "隐藏"
        } else {
            "hidden"
        };
        let mut line = format!(
            "[{}] [{}] {} · {} · {} · page={}",
            self.step,
            self.priority_badge(),
            crate::labels::source_tag_name(&self.source_tag, zh),
            vis,
            self.link_url,
            self.page_url
        );
        if !self.source_file.is_empty() {
            match self.line_hint {
                Some(n) => line.push_str(&format!(" · file={}:{}", self.source_file, n)),
                None => line.push_str(&format!(" · file={}", self.source_file)),
            }
        } else if let Some(n) = self.line_hint {
            line.push_str(&format!(" · line={}", n));
        }
        if let Some(snip) = self.snippet.as_ref().filter(|s| !s.is_empty()) {
            let short = if snip.chars().count() > 80 {
                let s: String = snip.chars().take(77).collect();
                format!("{s}...")
            } else {
                snip.clone()
            };
            line.push_str(&format!(" · snippet={}", short));
        }
        line
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionResult {
    pub domain: String,
    pub threat_type: ThreatType,
    pub severity: Severity,
    pub occurrences: Vec<Occurrence>,
    pub matched_rule: String,
    pub recommendation: String,
    #[serde(default)]
    pub confidence_score: u8,
    #[serde(default)]
    pub explanations: Vec<String>,
    #[serde(default)]
    pub recommended_blocks: Vec<String>,
    /// Cross-scan stable id (domain + threat + rule).
    #[serde(default)]
    pub fingerprint: String,
    /// Analyst triage status.
    #[serde(default)]
    pub status: FindingStatus,
    /// Optional free-form analyst note (GUI triage).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub analyst_note: Option<String>,
}

impl DetectionResult {
    pub fn with_context(
        domain: String,
        threat_type: ThreatType,
        severity: Severity,
        matched_rule: String,
        recommendation: String,
    ) -> Self {
        let fingerprint = finding_fingerprint(&domain, &threat_type, &matched_rule);
        Self {
            domain,
            threat_type,
            severity,
            occurrences: Vec::new(),
            matched_rule,
            recommendation,
            confidence_score: 0,
            explanations: Vec::new(),
            recommended_blocks: Vec::new(),
            fingerprint,
            status: FindingStatus::Open,
            analyst_note: None,
        }
    }

    pub fn ensure_fingerprint(&mut self) {
        if self.fingerprint.is_empty() {
            self.fingerprint =
                finding_fingerprint(&self.domain, &self.threat_type, &self.matched_rule);
        }
    }

    pub fn is_actionable(&self) -> bool {
        !matches!(
            self.status,
            FindingStatus::FalsePositive | FindingStatus::Suppressed
        )
    }

    /// True when any occurrence was extracted as non-visible (SEO hide / script / style context).
    pub fn has_hidden_occurrence(&self) -> bool {
        self.occurrences.iter().any(|occ| !occ.visible)
    }

    /// True when any occurrence came from injection/obfuscation-oriented extractors.
    pub fn has_injection_occurrence(&self) -> bool {
        self.occurrences
            .iter()
            .any(|occ| is_injection_source_tag(&occ.source_tag))
    }

    /// True when any occurrence source_tag contains the needle (case-insensitive).
    pub fn has_source_tag_containing(&self, needle: &str) -> bool {
        let q = needle.trim().to_ascii_lowercase();
        if q.is_empty() {
            return true;
        }
        self.occurrences
            .iter()
            .any(|occ| occ.source_tag.to_ascii_lowercase().contains(&q))
    }

    /// Aggregate occurrence provenance for analyst evidence panels.
    pub fn evidence_density(&self) -> EvidenceDensity {
        use std::collections::{BTreeMap, BTreeSet};
        let mut tag_map: BTreeMap<String, usize> = BTreeMap::new();
        let mut pages = BTreeSet::new();
        let mut files = BTreeSet::new();
        let mut hidden = 0usize;
        let mut injection = 0usize;
        for occ in &self.occurrences {
            *tag_map.entry(occ.source_tag.clone()).or_default() += 1;
            if !occ.page_url.is_empty() {
                pages.insert(occ.page_url.clone());
            }
            if !occ.source_file.is_empty() {
                files.insert(occ.source_file.clone());
            }
            if !occ.visible {
                hidden += 1;
            }
            if is_injection_source_tag(&occ.source_tag) {
                injection += 1;
            }
        }
        let mut tag_counts: Vec<(String, usize)> = tag_map.into_iter().collect();
        tag_counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let primary_tags: Vec<String> = tag_counts.iter().take(4).map(|(t, _)| t.clone()).collect();
        EvidenceDensity {
            total_occurrences: self.occurrences.len(),
            hidden_count: hidden,
            injection_count: injection,
            unique_pages: pages.len(),
            unique_source_files: files.len(),
            tag_counts,
            primary_tags,
        }
    }

    /// Occurrences ordered for analyst review: injection → hidden → tag → page.
    pub fn occurrences_for_review(&self) -> Vec<&Occurrence> {
        let mut items: Vec<&Occurrence> = self.occurrences.iter().collect();
        items.sort_by(|a, b| {
            let ai = is_injection_source_tag(&a.source_tag) as u8;
            let bi = is_injection_source_tag(&b.source_tag) as u8;
            bi.cmp(&ai)
                .then_with(|| {
                    let ah = (!a.visible) as u8;
                    let bh = (!b.visible) as u8;
                    bh.cmp(&ah)
                })
                .then_with(|| a.source_tag.cmp(&b.source_tag))
                .then_with(|| a.page_url.cmp(&b.page_url))
                .then_with(|| a.link_url.cmp(&b.link_url))
        });
        items
    }

    /// Compact chip string: `sw-worker×2 · server-injection×1` (machine tags).
    pub fn evidence_tag_chip_line(&self) -> String {
        self.evidence_tag_chip_line_localized(false)
    }

    /// Compact chip string with optional localized source-tag display names (CLI/GUI parity).
    pub fn evidence_tag_chip_line_localized(&self, zh: bool) -> String {
        let dens = self.evidence_density();
        if dens.tag_counts.is_empty() {
            return String::new();
        }
        dens.tag_counts
            .iter()
            .take(5)
            .map(|(tag, n)| {
                let label = crate::labels::source_tag_name(tag, zh);
                if *n > 1 {
                    format!("{label}×{n}")
                } else {
                    label
                }
            })
            .collect::<Vec<_>>()
            .join(" · ")
    }

    /// Review-ordered evidence timeline for analyst IR workflows (CLI/GUI/report parity).
    pub fn evidence_timeline(&self) -> Vec<EvidenceTimelineStep> {
        self.occurrences_for_review()
            .into_iter()
            .enumerate()
            .map(|(i, occ)| EvidenceTimelineStep {
                step: i + 1,
                source_tag: occ.source_tag.clone(),
                visible: occ.visible,
                is_injection: is_injection_source_tag(&occ.source_tag),
                page_url: occ.page_url.clone(),
                link_url: occ.link_url.clone(),
                source_file: occ.source_file.clone(),
                line_hint: occ.line_hint,
                snippet: occ.snippet.clone(),
            })
            .collect()
    }

    /// Format timeline lines; `max_steps=None` prints all.
    pub fn format_evidence_timeline_text(&self, zh: bool, max_steps: Option<usize>) -> Vec<String> {
        let steps = self.evidence_timeline();
        let take_n = max_steps.unwrap_or(steps.len());
        steps
            .into_iter()
            .take(take_n)
            .map(|s| s.format_line(zh))
            .collect()
    }

    /// Compact preview lines using [`DEFAULT_EVIDENCE_TIMELINE_PREVIEW_STEPS`].
    pub fn format_evidence_timeline_preview(&self, zh: bool) -> Vec<String> {
        self.format_evidence_timeline_text(zh, Some(DEFAULT_EVIDENCE_TIMELINE_PREVIEW_STEPS))
    }
}

/// Central list of extractor tags treated as injection/obfuscation for triage filters.
/// Keep in sync with GUI "Injection only" and CLI `--injection-only`.
pub fn is_injection_source_tag(source_tag: &str) -> bool {
    matches!(
        source_tag,
        "comment-injection"
            | "server-injection"
            | "js-obfuscated"
            | "js-rendered"
            | "js-chunk"
            | "comment-page"
            | "json-embedded"
            | "srcdoc"
            | "percent-encoded"
            | "data-html"
            | "noscript"
            | "svg-xlink"
            | "cms-injection"
            | "base-hijack"
            | "spa-router"
            | "robots-meta"
            | "pack-rule"
            | "sw-worker"
            | "css-import"
            | "html-template"
            | "template-injection"
            | "importmap"
            | "modulepreload"
    )
}

/// Compatibility alias: findings are the v2 name for detection results.
pub type Finding = DetectionResult;

/// Deduplicated IOC export payload (domains, link URLs, finding fingerprints).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FilteredIocs {
    pub domains: Vec<String>,
    pub urls: Vec<String>,
    pub fingerprints: Vec<String>,
}

impl FilteredIocs {
    pub fn is_empty(&self) -> bool {
        self.domains.is_empty() && self.urls.is_empty()
    }

    /// Plain text: domains then URLs (analyst paste into blocklists / tickets).
    pub fn to_text(&self) -> String {
        let mut lines = Vec::new();
        if !self.domains.is_empty() {
            lines.push("# domains".to_string());
            lines.extend(self.domains.iter().cloned());
        }
        if !self.urls.is_empty() {
            if !lines.is_empty() {
                lines.push(String::new());
            }
            lines.push("# urls".to_string());
            lines.extend(self.urls.iter().cloned());
        }
        lines.join("\n")
    }

    /// CSV with type,value columns.
    pub fn to_csv(&self) -> String {
        let mut out = String::from("type,value\n");
        for d in &self.domains {
            out.push_str("domain,");
            out.push_str(&csv_escape(d));
            out.push('\n');
        }
        for u in &self.urls {
            out.push_str("url,");
            out.push_str(&csv_escape(u));
            out.push('\n');
        }
        out
    }

    /// Domains only, one per line.
    pub fn domains_text(&self) -> String {
        self.domains.join("\n")
    }

    /// URLs only, one per line.
    pub fn urls_text(&self) -> String {
        self.urls.join("\n")
    }
}

fn csv_escape(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

/// Collect unique IOC domains/URLs from an arbitrary findings slice (order: sorted).
pub fn collect_iocs_from_findings<'a, I>(findings: I) -> FilteredIocs
where
    I: IntoIterator<Item = &'a DetectionResult>,
{
    let mut domains = BTreeSet::new();
    let mut urls = BTreeSet::new();
    let mut fingerprints = BTreeSet::new();
    for f in findings {
        if !f.domain.is_empty() {
            domains.insert(f.domain.to_ascii_lowercase());
        }
        let fp = if f.fingerprint.is_empty() {
            f.domain.clone()
        } else {
            f.fingerprint.clone()
        };
        if !fp.is_empty() {
            fingerprints.insert(fp);
        }
        for occ in &f.occurrences {
            if !occ.link_url.is_empty() {
                urls.insert(occ.link_url.clone());
            }
        }
    }
    FilteredIocs {
        domains: domains.into_iter().collect(),
        urls: urls.into_iter().collect(),
        fingerprints: fingerprints.into_iter().collect(),
    }
}

/// Crawl discovery quality metrics (robots/sitemap seeding + optional headless render).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DiscoveryStats {
    /// Whether robots.txt was fetched successfully.
    #[serde(default)]
    pub robots_fetched: bool,
    /// Allow rules loaded from the matching robots group.
    #[serde(default)]
    pub robots_allow_rules: usize,
    /// Disallow rules loaded from the matching robots group.
    #[serde(default)]
    pub robots_disallow_rules: usize,
    /// Sitemap documents fetched (including nested indexes).
    #[serde(default)]
    pub sitemaps_fetched: usize,
    /// `<loc>` entries observed across fetched sitemaps (page + nested index candidates).
    #[serde(default)]
    pub sitemap_locs_seen: usize,
    /// Unique page URLs enqueued from sitemaps/robots.
    #[serde(default)]
    pub sitemap_urls_enqueued: usize,
    /// Sitemap page URLs skipped because robots.txt disallowed them.
    #[serde(default)]
    pub sitemap_urls_blocked_robots: usize,
    /// Sitemap page URLs skipped as off-site / non-associated host.
    #[serde(default)]
    pub sitemap_urls_offsite: usize,
    /// Sitemap page URLs skipped as non-crawlable (static asset, invalid, etc.).
    #[serde(default)]
    pub sitemap_urls_skipped: usize,
    /// Sitemap candidates discovered from robots.txt Sitemap: lines.
    #[serde(default)]
    pub robots_sitemap_refs: usize,
    /// Pages where headless DOM render was attempted (browser present + render-js).
    #[serde(default)]
    pub pages_render_attempted: usize,
    /// Pages where headless dump-dom returned HTML successfully.
    #[serde(default)]
    pub pages_render_succeeded: usize,
}

impl DiscoveryStats {
    /// 0–100 analyst-facing seed quality score (not a security grade).
    /// Higher means robots/sitemap seeding produced more usable same-site page seeds.
    pub fn seed_quality_score(&self) -> u8 {
        let mut score: i32 = 0;
        if self.robots_fetched {
            score += 18;
        }
        if self.robots_sitemap_refs > 0 {
            score += 12;
        }
        if self.robots_disallow_rules > 0 || self.robots_allow_rules > 0 {
            score += 8;
        }
        score += (self.sitemaps_fetched.min(6) as i32) * 5; // up to +30
        score += self.sitemap_urls_enqueued.min(40) as i32; // up to +40
                                                            // Penalize heavy robots blocking relative to observed locs.
        let pageish = self
            .sitemap_urls_enqueued
            .saturating_add(self.sitemap_urls_blocked_robots)
            .saturating_add(self.sitemap_urls_offsite)
            .saturating_add(self.sitemap_urls_skipped);
        if pageish > 0 {
            let blocked_ratio = (self.sitemap_urls_blocked_robots as f32) / (pageish as f32);
            if blocked_ratio > 0.5 {
                score -= 15;
            } else if blocked_ratio > 0.25 {
                score -= 8;
            }
        }
        if self.robots_fetched && self.sitemaps_fetched == 0 && self.sitemap_urls_enqueued == 0 {
            score -= 10;
        }
        if self.pages_render_attempted > 0 {
            let ok = self.pages_render_succeeded.min(self.pages_render_attempted);
            score += ((ok * 8) / self.pages_render_attempted.max(1)) as i32;
        }
        score.clamp(0, 100) as u8
    }

    /// Compact one-line summary for terminal/GUI strips.
    pub fn summary_line(&self) -> String {
        format!(
            "score={} robots={} rules=A{}/D{} sitemaps={} locs={} seeded={} blocked={} offsite={} render={}/{}",
            self.seed_quality_score(),
            if self.robots_fetched { "yes" } else { "no" },
            self.robots_allow_rules,
            self.robots_disallow_rules,
            self.sitemaps_fetched,
            self.sitemap_locs_seen,
            self.sitemap_urls_enqueued,
            self.sitemap_urls_blocked_robots,
            self.sitemap_urls_offsite,
            self.pages_render_succeeded,
            self.pages_render_attempted
        )
    }
}


// Report/policy/inventory types + ScanReport impls (#2144 file-size SRP).
include!("model_report.inc.rs");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineDiff {
    pub baseline_path: String,
    pub baseline_generated_at: DateTime<Utc>,
    pub new_external_links: Vec<String>,
    pub removed_external_links: Vec<String>,
    pub new_suspicious_domains: Vec<String>,
    pub removed_suspicious_domains: Vec<String>,
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "model_reclaim_tests.rs"]
mod reclaim_tests;
