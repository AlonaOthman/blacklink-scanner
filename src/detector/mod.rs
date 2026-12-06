//! Detection: threat package, heuristics, enrich, bounded caches + recycle.
//!
//! Cache eviction and result reclaim use `crate::resource` caps; service recycles per target.

pub mod blacklist;
pub mod heuristic_pack;
pub mod heuristics;
pub mod matcher;
pub mod package_sign;
pub mod rules;

mod enrich;
mod netinfo;
mod flags;
mod util;

use enrich::*;
use netinfo::*;
use flags::*;
use util::*;

use anyhow::Result;
use reqwest::{
    header::{CONTENT_TYPE, LOCATION},
    redirect::Policy,
    Client, Method, StatusCode,
};
use std::collections::HashMap;
use std::net::IpAddr;
use std::time::Duration;
use tokio::net::lookup_host;
use tokio::time::timeout;
use url::Url;

use crate::allowlist::Allowlist;
use crate::config::DetectConfig;
use crate::model::*;

// Resource bounds: single source of truth in `crate::resource` (enterprise footprint policy).
use crate::resource::{
    cache_insert_bounded, MAX_DNS_CACHE_ENTRIES, MAX_NETWORK_CACHE_ENTRIES,
    MAX_REDIRECT_CACHE_ENTRIES, MAX_TITLE_BODY_BYTES,
};

pub struct Detector {
    rules: rules::RuleSet,
    results: HashMap<String, DetectionResult>,
    config: DetectConfig,
    heuristic_packs: heuristic_pack::HeuristicPackSet,
    dns_cache: HashMap<String, Vec<IpAddr>>,
    dns_lookups: usize,
    redirect_client: Client,
    network_client: Client,
    redirect_cache: HashMap<String, Option<RedirectTrace>>,
    network_cache: HashMap<IpAddr, Option<String>>,
    external_verifications: usize,
    allowlist: Allowlist,
}

#[derive(Debug, Clone)]
pub(super) struct RedirectTrace {
    pub(super) final_url: String,
    pub(super) status: Option<u16>,
    pub(super) hops: usize,
    pub(super) chain: Vec<String>,
    pub(super) content_type: Option<String>,
    pub(super) title: Option<String>,
    pub(super) resolved_ips: Vec<IpAddr>,
    pub(super) network_owner: Option<String>,
    pub(super) cdn_provider: Option<String>,
    pub(super) tls_subject: Option<String>,
    pub(super) tls_issuer: Option<String>,
    pub(super) tls_not_before: Option<String>,
    pub(super) tls_not_after: Option<String>,
    pub(super) tls_is_expired: Option<bool>,
    pub(super) tls_is_self_signed: Option<bool>,
    pub(super) tls_san: Vec<String>,
}

pub(super) struct MatchOutcome {
    pub(super) result: DetectionResult,
    pub(super) resolved_ips: Vec<IpAddr>,
    pub(super) network_owner: Option<String>,
    pub(super) cdn_provider: Option<String>,
}

impl Detector {
    /// Compact integrity line for policy_audit (signed_ok/unsigned/...).
    pub fn heuristic_pack_integrity_summary(&self) -> String {
        self.heuristic_packs.integrity_summary()
    }

    pub async fn new(config: &DetectConfig) -> Result<Self> {
        let mut rules = rules::RuleSet::new();

        if let Err(e) = blacklist::BlacklistStore::bootstrap_from_remote_if_missing().await {
            tracing::warn!("Initial threat package bootstrap failed: {}", e);
        }

        rules.load_domains(&blacklist::load_builtin());
        if let Ok(local_store) = blacklist::BlacklistStore::load_local() {
            rules.load_domains(&local_store.to_rules_text());
        }

        let allowlist = if let Some(path) = config.allowlist_file.as_deref() {
            match Allowlist::load(path) {
                Ok(allowlist) => allowlist,
                Err(e) => {
                    tracing::warn!("Failed to load allowlist {}: {}", path, e);
                    Allowlist::empty()
                }
            }
        } else {
            Allowlist::empty()
        };

        let heuristic_packs = if config.heuristic_packs.is_empty() {
            heuristic_pack::HeuristicPackSet::empty()
        } else {
            let key = match heuristic_pack::resolve_hpack_signing_key(
                config.heuristic_pack_signing_key.as_deref(),
            ) {
                Ok(k) => k,
                Err(e) => {
                    tracing::warn!("Failed to resolve heuristic-pack signing key: {}", e);
                    None
                }
            };
            let options = heuristic_pack::HeuristicPackLoadOptions {
                signing_key: key,
                require_signature: config.heuristic_pack_require_signature,
            };
            match heuristic_pack::HeuristicPackSet::load_paths_with_options(
                &config.heuristic_packs,
                &options,
            ) {
                Ok(set) => {
                    tracing::info!(
                        "Loaded heuristic-pack(s): {} ({} rules) integrity={}",
                        set.summary_line(),
                        set.rule_count(),
                        set.integrity_summary()
                    );
                    set
                }
                Err(e) => {
                    tracing::warn!("Failed to load heuristic-packs: {}", e);
                    if config.heuristic_pack_require_signature {
                        return Err(e);
                    }
                    heuristic_pack::HeuristicPackSet::empty()
                }
            }
        };

        let redirect_client = Client::builder()
            .timeout(Duration::from_secs(config.external_verify_timeout))
            .connect_timeout(Duration::from_secs(
                config.external_verify_timeout.clamp(1, 5),
            ))
            .redirect(Policy::none())
            .user_agent("BlackLink-Scanner/1.0")
            .danger_accept_invalid_certs(true)
            .build()?;
        let network_client = Client::builder()
            .timeout(Duration::from_secs(
                config.external_verify_timeout.clamp(2, 8),
            ))
            .connect_timeout(Duration::from_secs(3))
            .redirect(Policy::limited(5))
            .user_agent("BlackLink-Scanner/1.0")
            .danger_accept_invalid_certs(true)
            .build()?;

        Ok(Self {
            rules,
            results: HashMap::new(),
            config: config.clone(),
            heuristic_packs,
            dns_cache: HashMap::new(),
            dns_lookups: 0,
            redirect_client,
            network_client,
            redirect_cache: HashMap::new(),
            network_cache: HashMap::new(),
            external_verifications: 0,
            allowlist,
        })
    }

    pub async fn check_page(&mut self, page: &CrawledPage, _base_domain: &str) {
        for link in &page.links {
            if link.link_type == LinkType::Internal {
                // Same-site redirects remain high-signal.
                // Also review same-site *package / cleartext installers* (app update JSON
                // APIs, wgt/apk sideloads) — authorized IR often starts at /api/* seeds.
                let should_check_internal = link.source_tag == "meta-refresh"
                    || link.source_tag == "js-redirect"
                    || link
                        .resolved_url
                        .as_deref()
                        .is_some_and(matcher::looks_like_install_package_url);
                if should_check_internal {
                    if let Some(ref url) = link.resolved_url {
                        self.check_url(url, &link.source_tag, &page.url, link, true)
                            .await;
                    }
                }
                continue;
            }

            if let Some(ref url) = link.resolved_url {
                self.check_url(url, &link.source_tag, &page.url, link, true)
                    .await;
            }
        }
    }

    pub async fn check_target_url(&mut self, url: &str) {
        let link = ExtractedLink {
            href: url.to_string(),
            resolved_url: Some(url.to_string()),
            link_type: LinkType::External,
            source_tag: "scan-target".to_string(),
            visible: true,
            source_file: String::new(),
            line_hint: None,
        };
        self.check_url(url, "scan-target", url, &link, false).await;
    }

    async fn check_url(
        &mut self,
        url: &str,
        source_tag: &str,
        page_url: &str,
        link: &ExtractedLink,
        allow_redirect_verify: bool,
    ) {
        let allowlist_match = self.allowlist.match_url(url).cloned();
        if allowlist_match
            .as_ref()
            .map(|entry| entry.mode.eq_ignore_ascii_case("allow"))
            .unwrap_or(false)
        {
            return;
        }

        if let Some(outcome) = self.match_url_intel(url).await {
            let verification = verification_from_outcome(url, &outcome);
            let mut result = outcome.result;
            if let Some(entry) = allowlist_match
                .as_ref()
                .filter(|entry| entry.mode == "gray")
            {
                apply_graylist_context(&mut result, entry);
            }
            self.add_result(result, url, source_tag, page_url, link, verification);
            return;
        }

        if allow_redirect_verify && self.config.verify_external_redirects {
            if let Some(trace) = self.verify_redirect_target(url).await {
                if trace.final_url != url {
                    let final_allowlist_match = self.allowlist.match_url(&trace.final_url).cloned();
                    if final_allowlist_match
                        .as_ref()
                        .map(|entry| entry.mode.eq_ignore_ascii_case("allow"))
                        .unwrap_or(false)
                    {
                        return;
                    }
                    if let Some(outcome) = self.match_url_intel(&trace.final_url).await {
                        let mut result = outcome.result;
                        if let Some(entry) = final_allowlist_match
                            .as_ref()
                            .filter(|entry| entry.mode == "gray")
                        {
                            apply_graylist_context(&mut result, entry);
                        }
                        result.matched_rule = format!(
                            "External redirect final URL match after {} hop(s): {}",
                            trace.hops, result.matched_rule
                        );
                        result.recommendation = format!(
                            "Link {} redirects to {}{} and matched threat intelligence. {}",
                            url,
                            trace.final_url,
                            trace
                                .status
                                .map(|status| format!(" (HTTP {})", status))
                                .unwrap_or_default(),
                            result.recommendation
                        );
                        let evidence = format!("{} -> {}", url, trace.final_url);
                        self.add_result(
                            result,
                            &evidence,
                            "external-redirect",
                            page_url,
                            link,
                            Some(verification_from_trace(&trace)),
                        );
                        return;
                    }
                }
            }
        }

        if self.config.heuristic_modules_effective().is_master_on()
            && !is_low_value_resource_context(source_tag)
            && !is_probable_static_asset_url(url)
        {
            let modules = self.config.heuristic_modules_effective();
            let mut pack_or_builtin = matcher::heuristic_check(url, &modules);
            if pack_or_builtin.is_none() && !self.heuristic_packs.is_empty() {
                pack_or_builtin = self.heuristic_packs.check_url(url);
            }
            if let Some(mut result) = pack_or_builtin {
                // SEO blacklink signal: hidden + external elevates confidence/severity.
                if !link.visible && link.link_type == LinkType::External {
                    if result.severity < Severity::High {
                        result.severity = Severity::High;
                    }
                    if !matches!(
                        result.threat_type,
                        ThreatType::Hidden | ThreatType::Obfuscation
                    ) {
                        result.threat_type = ThreatType::Hidden;
                    }
                    result.matched_rule = format!("Hidden external link: {}", result.matched_rule);
                    result
                        .explanations
                        .push("Link was non-visible and points externally.".to_string());
                }
                if matches!(
                    source_tag,
                    "js-obfuscated"
                        | "js-rendered"
                        | "comment-injection"
                        | "server-injection"
                        | "percent-encoded"
                        | "data-html"
                        | "cms-injection"
                        | "sw-worker"
                ) {
                    result.threat_type = ThreatType::Obfuscation;
                    if result.severity < Severity::High {
                        result.severity = Severity::High;
                    }
                    result.matched_rule = format!(
                        "Obfuscated extraction ({}): {}",
                        source_tag, result.matched_rule
                    );
                }
                if let Some(entry) = allowlist_match
                    .as_ref()
                    .filter(|entry| entry.mode == "gray")
                {
                    apply_graylist_context(&mut result, entry);
                }
                self.add_result(result, url, source_tag, page_url, link, None);
            } else if self
                .config
                .heuristic_modules_effective()
                .is_enabled("placement")
                && should_flag_hidden_external_blacklink(link, source_tag)
            {
                // No TLD/entropy heuristic hit, but classic SEO blacklink placement still matters.
                let domain = url::Url::parse(url)
                    .ok()
                    .and_then(|u| u.host_str().map(|h| h.to_string()))
                    .unwrap_or_else(|| link.href.clone());
                let mut result = DetectionResult::with_context(
                    domain,
                    ThreatType::Hidden,
                    Severity::Medium,
                    format!("heuristic:placement: Hidden external blacklink via {}", source_tag),
                    format!(
                        "External link {} was extracted from non-visible or injection context ({}). Review for SEO spam or malware injection.",
                        url, source_tag
                    ),
                );
                result.explanations.push(
                    "No threat-intel hit; finding raised from placement/context heuristics only."
                        .to_string(),
                );
                if let Some(entry) = allowlist_match
                    .as_ref()
                    .filter(|entry| entry.mode == "gray")
                {
                    apply_graylist_context(&mut result, entry);
                }
                self.add_result(result, url, source_tag, page_url, link, None);
            }
        }
    }

    async fn match_url_intel(&mut self, url: &str) -> Option<MatchOutcome> {
        if let Some(result) = self.rules.match_url(url) {
            return Some(MatchOutcome {
                result,
                resolved_ips: Vec::new(),
                network_owner: None,
                cdn_provider: cdn_provider_from_url(url),
            });
        }

        if let Some((host, maybe_ip)) = host_and_ip(url) {
            if let Some(ip) = maybe_ip {
                if let Some(result) = self.rules.match_ip(ip, &host) {
                    let resolved_ips = vec![ip];
                    let network_owner = self.network_owner_for_ips(&resolved_ips).await;
                    return Some(MatchOutcome {
                        result,
                        resolved_ips,
                        network_owner,
                        cdn_provider: cdn_provider_from_url(url),
                    });
                }
            } else if self.config.enable_dns_resolution {
                let resolved = self.resolve_host(&host).await;
                for ip in &resolved {
                    if let Some(mut result) = self.rules.match_ip(*ip, &host) {
                        result.matched_rule =
                            format!("Resolved IP {} -> {}", ip, result.matched_rule);
                        let resolved_ips = vec![*ip];
                        let network_owner = self.network_owner_for_ips(&resolved_ips).await;
                        return Some(MatchOutcome {
                            result,
                            resolved_ips,
                            network_owner,
                            cdn_provider: cdn_provider_from_url(url),
                        });
                    }
                }
                if let Some(result) = dns_anomaly_result(&host, &resolved) {
                    let network_owner = self.network_owner_for_ips(&resolved).await;
                    return Some(MatchOutcome {
                        result,
                        resolved_ips: resolved,
                        network_owner,
                        cdn_provider: cdn_provider_from_url(url),
                    });
                }
            }
        }

        None
    }

    async fn verify_redirect_target(&mut self, raw_url: &str) -> Option<RedirectTrace> {
        if let Some(cached) = self.redirect_cache.get(raw_url) {
            return cached.clone();
        }

        if self.external_verifications >= self.config.max_external_verifications {
            return None;
        }
        self.external_verifications += 1;

        let mut trace = self.fetch_redirect_trace(raw_url).await;
        if let Some(trace) = trace.as_mut() {
            if let Some((host, _)) = host_and_ip(&trace.final_url) {
                trace.resolved_ips = self.resolve_host(&host).await;
                trace.network_owner = self.network_owner_for_ips(&trace.resolved_ips).await;
                if trace.cdn_provider.is_none() {
                    trace.cdn_provider = cdn_provider_from_url(&trace.final_url);
                }
            }
            if self.config.enrich_tls_certs {
                let final_url = trace.final_url.clone();
                let timeout = self.config.external_verify_timeout.max(1);
                if final_url.starts_with("https://") {
                    let tls = tokio::task::spawn_blocking(move || {
                        fetch_tls_cert_info(&final_url, timeout)
                    })
                    .await
                    .ok()
                    .flatten();
                    if let Some(info) = tls {
                        trace.tls_subject = info.subject;
                        trace.tls_issuer = info.issuer;
                        trace.tls_not_before = info.not_before;
                        trace.tls_not_after = info.not_after;
                        trace.tls_is_expired = info.is_expired;
                        trace.tls_is_self_signed = info.is_self_signed;
                        trace.tls_san = info.san;
                    }
                }
            }
        }
        cache_insert_bounded(
            &mut self.redirect_cache,
            raw_url.to_string(),
            trace.clone(),
            MAX_REDIRECT_CACHE_ENTRIES,
        );
        trace
    }

    async fn fetch_redirect_trace(&self, raw_url: &str) -> Option<RedirectTrace> {
        let mut current = Url::parse(raw_url).ok()?;
        let mut hops = 0usize;
        let mut chain = vec![current.to_string()];

        loop {
            let response = match self
                .send_redirect_probe(Method::HEAD, current.clone())
                .await
            {
                Some(response) if response.status() != StatusCode::METHOD_NOT_ALLOWED => response,
                _ => {
                    self.send_redirect_probe(Method::GET, current.clone())
                        .await?
                }
            };

            let status = response.status();
            let status_code = Some(status.as_u16());
            let headers = response.headers().clone();
            let content_type = headers
                .get(CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .map(|value| value.to_string());
            let cdn_provider = cdn_provider_from_headers(&headers);

            if !is_redirect_status(status) {
                let title = self
                    .fetch_title_if_html(&current, content_type.as_deref())
                    .await;
                return Some(RedirectTrace {
                    final_url: current.to_string(),
                    status: status_code,
                    hops,
                    chain,
                    content_type,
                    title,
                    resolved_ips: Vec::new(),
                    network_owner: None,
                    cdn_provider,

                    tls_subject: None,
                    tls_issuer: None,
                    tls_not_before: None,
                    tls_not_after: None,
                    tls_is_expired: None,
                    tls_is_self_signed: None,
                    tls_san: Vec::new(),
                });
            }

            if hops >= 8 {
                return Some(RedirectTrace {
                    final_url: current.to_string(),
                    status: status_code,
                    hops,
                    chain,
                    content_type,
                    title: None,
                    resolved_ips: Vec::new(),
                    network_owner: None,
                    cdn_provider,

                    tls_subject: None,
                    tls_issuer: None,
                    tls_not_before: None,
                    tls_not_after: None,
                    tls_is_expired: None,
                    tls_is_self_signed: None,
                    tls_san: Vec::new(),
                });
            }

            let location = response.headers().get(LOCATION)?.to_str().ok()?;
            let next = current.join(location).ok()?;
            if next == current {
                return Some(RedirectTrace {
                    final_url: current.to_string(),
                    status: status_code,
                    hops,
                    chain,
                    content_type,
                    title: None,
                    resolved_ips: Vec::new(),
                    network_owner: None,
                    cdn_provider,

                    tls_subject: None,
                    tls_issuer: None,
                    tls_not_before: None,
                    tls_not_after: None,
                    tls_is_expired: None,
                    tls_is_self_signed: None,
                    tls_san: Vec::new(),
                });
            }

            if self.config.block_private_redirects && is_private_redirect_target(&next) {
                // Stop before probing non-public next hop (SSRF / internal surface protection).
                chain.push(next.to_string());
                return Some(RedirectTrace {
                    final_url: current.to_string(),
                    status: status_code,
                    hops,
                    chain,
                    content_type,
                    title: None,
                    resolved_ips: Vec::new(),
                    network_owner: Some("redirect-blocked-private-target".to_string()),
                    cdn_provider,

                    tls_subject: None,
                    tls_issuer: None,
                    tls_not_before: None,
                    tls_not_after: None,
                    tls_is_expired: None,
                    tls_is_self_signed: None,
                    tls_san: Vec::new(),
                });
            }

            current = next;
            chain.push(current.to_string());
            hops += 1;
        }
    }

    async fn send_redirect_probe(&self, method: Method, url: Url) -> Option<reqwest::Response> {
        let mut request = self.redirect_client.request(method, url);
        request = request.header(reqwest::header::ACCEPT, "text/html,*/*;q=0.8");
        request.send().await.ok()
    }

    async fn fetch_title_if_html(&self, url: &Url, content_type: Option<&str>) -> Option<String> {
        if content_type
            .map(|value| !value.to_ascii_lowercase().contains("html"))
            .unwrap_or(false)
        {
            return None;
        }

        let response = self.send_redirect_probe(Method::GET, url.clone()).await?;
        let bytes = response.bytes().await.ok()?;
        let slice = if bytes.len() > MAX_TITLE_BODY_BYTES {
            &bytes[..MAX_TITLE_BODY_BYTES]
        } else {
            &bytes
        };
        let text = String::from_utf8_lossy(slice);
        extract_title(&text)
    }

    async fn resolve_host(&mut self, host: &str) -> Vec<IpAddr> {
        if let Some(cached) = self.dns_cache.get(host) {
            return cached.clone();
        }

        if self.dns_lookups >= self.config.max_dns_lookups {
            return Vec::new();
        }
        self.dns_lookups += 1;

        let lookup = lookup_host((host, 80));
        let result = timeout(Duration::from_secs(self.config.dns_timeout), lookup).await;
        let mut ips = match result {
            Ok(Ok(addrs)) => addrs.map(|addr| addr.ip()).collect::<Vec<_>>(),
            Ok(Err(e)) => {
                tracing::debug!("DNS lookup failed for {}: {}", host, e);
                Vec::new()
            }
            Err(_) => {
                tracing::debug!("DNS lookup timed out for {}", host);
                Vec::new()
            }
        };

        ips.sort();
        ips.dedup();
        cache_insert_bounded(
            &mut self.dns_cache,
            host.to_string(),
            ips.clone(),
            MAX_DNS_CACHE_ENTRIES,
        );
        ips
    }

    async fn network_owner_for_ips(&mut self, ips: &[IpAddr]) -> Option<String> {
        if let Some(local_hint) = network_owner_hint(ips) {
            return Some(local_hint);
        }

        for ip in ips.iter().copied().filter(is_public_rdap_candidate).take(2) {
            if let Some(cached) = self.network_cache.get(&ip) {
                if cached.is_some() {
                    return cached.clone();
                }
                continue;
            }

            let owner = self.fetch_rdap_owner(ip).await;
            cache_insert_bounded(
                &mut self.network_cache,
                ip,
                owner.clone(),
                MAX_NETWORK_CACHE_ENTRIES,
            );
            if owner.is_some() {
                return owner;
            }
        }

        None
    }

    async fn fetch_rdap_owner(&self, ip: IpAddr) -> Option<String> {
        let url = format!("https://rdap.org/ip/{}", ip);
        let response = self.network_client.get(url).send().await.ok()?;
        if !response.status().is_success() {
            return None;
        }
        let text = response.text().await.ok()?;
        let value = serde_json::from_str::<serde_json::Value>(&text).ok()?;
        rdap_owner_from_json(&value)
    }

    fn add_result(
        &mut self,
        mut result: DetectionResult,
        url: &str,
        source_tag: &str,
        page_url: &str,
        link: &ExtractedLink,
        verification: Option<LinkVerification>,
    ) {
        enrich_detection(&mut result, url, source_tag, link);
        let domain = result.domain.clone();

        // Evidence-first: keep a short raw-href snippet for analyst triage (CLI/GUI/SARIF).
        let snippet = {
            let raw = link.href.trim();
            if raw.is_empty() {
                None
            } else {
                let mut s = raw.chars().take(180).collect::<String>();
                if raw.chars().count() > 180 {
                    s.push('…');
                }
                Some(s)
            }
        };
        result.occurrences.push(Occurrence {
            page_url: page_url.to_string(),
            link_url: url.to_string(),
            source_tag: source_tag.to_string(),
            source_file: link.source_file.clone(),
            line_hint: link.line_hint,
            snippet,
            visible: link.visible,
            verification,
        });

        self.results
            .entry(domain)
            .and_modify(|existing| {
                existing.occurrences.extend(result.occurrences.clone());
                if result.severity > existing.severity {
                    existing.severity = result.severity.clone();
                }
                if result.confidence_score > existing.confidence_score {
                    existing.confidence_score = result.confidence_score;
                }
                merge_unique(&mut existing.explanations, &result.explanations);
                merge_unique(&mut existing.recommended_blocks, &result.recommended_blocks);
            })
            .or_insert(result);
    }

    pub fn findings_count(&self) -> usize {
        self.results.len()
    }

    pub fn get_results(&self) -> Vec<DetectionResult> {
        let mut results: Vec<_> = self.results.values().cloned().collect();
        for result in &mut results {
            result.ensure_fingerprint();
        }
        results.sort_by(|a, b| b.severity.cmp(&a.severity));
        results
    }

    /// Move findings out of the detector (zero clone of the map values) and recycle caches.
    /// Prefer this at scan end when the Detector will not be queried again for this job.
    pub fn take_results(&mut self) -> Vec<DetectionResult> {
        let mut results: Vec<_> = self.results.drain().map(|(_, v)| v).collect();
        self.results.shrink_to_fit();
        for result in &mut results {
            result.ensure_fingerprint();
        }
        results.sort_by(|a, b| b.severity.cmp(&a.severity));
        self.recycle_runtime_caches();
        results
    }

    /// Drop runtime lookup caches after a job so RSS can fall back.
    /// Findings remain until `take_results` / `release_after_export` / next scan.
    pub fn recycle_runtime_caches(&mut self) {
        self.dns_cache.clear();
        self.dns_cache.shrink_to_fit();
        self.redirect_cache.clear();
        self.redirect_cache.shrink_to_fit();
        self.network_cache.clear();
        self.network_cache.shrink_to_fit();
        // external_verifications / dns_lookups counters stay for policy audit if needed
    }

    /// Full resource release after findings have been exported.
    pub fn release_after_export(&mut self) {
        self.recycle_runtime_caches();
        self.results.clear();
        self.results.shrink_to_fit();
        self.dns_lookups = 0;
        self.external_verifications = 0;
    }
}

#[cfg(test)]
include!("core_tests.rs");
