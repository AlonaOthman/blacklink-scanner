//! HTTP crawl spider (queue, fetch, body caps, optional headless render).
//!
//! Page/JS/sitemap budgets and mid-scan cache recycle come from `crate::resource`
//! (`PROGRESS_FINDINGS_EVERY_PAGES` ~8, `MID_SCAN_CACHE_RECYCLE_EVERY_PAGES` ~16).

use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use std::collections::{BTreeSet, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc,
};
use std::time::Instant;
use tokio::sync::Mutex;
use tokio::task::JoinSet;
use tokio::time::sleep;
use url::Url;

use super::parser;
use crate::config::CrawlerConfig;
use crate::detector::Detector;
use crate::model::*;
use crate::scan_state::{ScanState, TaskResume};

type ProgressCallback = Arc<dyn Fn(CrawlProgress) + Send + Sync>;
const ELAPSED_PERSIST_INTERVAL_SECS: f64 = 5.0;
// Resource bounds: `crate::resource` (shared enterprise footprint policy).
use crate::resource::{
    MAX_OBSERVED_EXTERNAL_LINKS, MID_SCAN_CACHE_RECYCLE_EVERY_PAGES, PROGRESS_FINDINGS_EVERY_PAGES,
};

use super::discovery::{extract_sitemap_urls, RobotsRules, SeedClassify};
use super::page::{fetch_page_with, fetch_robots_text, fetch_sitemap_text};
use super::render::find_headless_browser;

/// Progress payload throttle: avoid cloning all findings every page.
// PROGRESS_FINDINGS_EVERY_PAGES imported from crate::resource

#[derive(Debug, Clone)]
struct QueuedUrl {
    url: String,
    key: String,
    depth: usize,
}

struct ProgressSnapshot {
    pages_scanned: usize,
    links_found: usize,
    queue_len: usize,
    current_url: String,
    current_page_url: Option<String>,
    elapsed_secs: f64,
    suspicious_domains: Vec<DetectionResult>,
}

pub struct Spider {
    client: Client,
    config: CrawlerConfig,
    detector: Arc<Mutex<Detector>>,
    render_browser: Option<PathBuf>,
    scan_state: Option<ScanState>,
    elapsed_save_bucket: AtomicU64,
    cancel_flag: Option<Arc<AtomicBool>>,
    progress_callback: Option<ProgressCallback>,
    init_errors: Vec<String>,
}

impl Spider {
    pub fn new(config: &CrawlerConfig, detector: Arc<Mutex<Detector>>) -> Self {
        Self::with_cancel_and_progress(config, detector, None, None)
    }

    pub fn with_cancel_and_progress(
        config: &CrawlerConfig,
        detector: Arc<Mutex<Detector>>,
        cancel_flag: Option<Arc<AtomicBool>>,
        progress_callback: Option<ProgressCallback>,
    ) -> Self {
        let mut init_errors = Vec::new();
        let mut builder = Client::builder()
            .user_agent(&config.user_agent)
            .timeout(std::time::Duration::from_secs(config.timeout))
            .danger_accept_invalid_certs(true)
            .redirect(reqwest::redirect::Policy::limited(5));

        if let Some(proxy) = &config.proxy {
            match reqwest::Proxy::all(proxy) {
                Ok(proxy) => {
                    builder = builder.proxy(proxy);
                }
                Err(e) => {
                    init_errors.push(format!("Invalid proxy configuration {}: {}", proxy, e));
                }
            }
        }

        let client = match builder.build() {
            Ok(client) => client,
            Err(e) => {
                init_errors.push(format!(
                    "Failed to build HTTP client, using fallback client: {}",
                    e
                ));
                Client::new()
            }
        };

        let render_browser = if config.render_js {
            find_headless_browser()
        } else {
            None
        };
        let scan_state = config
            .state_db
            .as_deref()
            .and_then(|path| ScanState::open(path).ok());

        Self {
            client,
            config: config.clone(),
            detector,
            render_browser,
            scan_state,
            elapsed_save_bucket: AtomicU64::new(0),
            cancel_flag,
            progress_callback,
            init_errors,
        }
    }

    pub async fn crawl(&mut self, start_url: &str) -> Result<ScanReport> {
        let start_time = chrono::Utc::now();
        let instant = Instant::now();

        let base_url = Url::parse(start_url)?;
        let site_domain = parser::site_scope_domain(base_url.host_str().unwrap_or_default());
        let robots_text = fetch_robots_text(&self.client, &self.config, &base_url).await;
        let robots_rules = if self.config.respect_robots {
            robots_text
                .as_deref()
                .map(|text| RobotsRules::parse(text, &self.config.user_agent))
        } else {
            None
        };

        let mut visited: HashSet<String> = HashSet::new();
        let mut queued: HashSet<String> = HashSet::new();
        let mut queue: VecDeque<QueuedUrl> = VecDeque::new();
        let mut errors: Vec<String> = Vec::new();
        let mut cancelled_by_user = false;
        let mut discovery = DiscoveryStats::default();
        errors.extend(self.init_errors.clone());
        if self.config.render_js && self.render_browser.is_none() {
            errors.push(
                "Dynamic rendering requested but no local Edge/Chrome/Chromium browser was found; falling back to static HTML crawling."
                    .to_string(),
            );
        }
        {
            let mut detector = self.detector.lock().await;
            detector.check_target_url(start_url).await;
        }

        let mut accumulated_secs = 0.0;
        let should_resume_task = if let Some(state) = &self.scan_state {
            match state
                .prepare_task(start_url, self.config.resume)
                .unwrap_or(TaskResume::Fresh)
            {
                TaskResume::Resume {
                    accumulated_secs: previous_secs,
                } => {
                    accumulated_secs = previous_secs;
                    true
                }
                TaskResume::Fresh => false,
            }
        } else {
            false
        };

        if should_resume_task {
            if let Some(state) = &self.scan_state {
                for url in state.load_visited().unwrap_or_default() {
                    let key =
                        parser::crawl_dedup_key(&url, &self.config.query_policy).unwrap_or(url);
                    visited.insert(key);
                }
                for (url, depth) in state.load_queued().unwrap_or_default() {
                    let key = parser::crawl_dedup_key(&url, &self.config.query_policy)
                        .unwrap_or_else(|| url.clone());
                    if queued.insert(key.clone()) {
                        queue.push_back(QueuedUrl { url, key, depth });
                    }
                }
            }
        }

        if queue.is_empty() {
            // Operator-provided seed is always crawled (incl. /api/* JSON update endpoints).
            // Discovered links still use is_crawlable_page_url to avoid API surface explosion.
            if let Some(entry) = self.force_enqueue_seed_url(start_url, &mut queue, &mut queued) {
                if let Some(state) = &self.scan_state {
                    let _ = state.enqueue_many(std::iter::once(entry));
                }
            }
            discovery = self
                .enqueue_discovery_urls(
                    &base_url,
                    &site_domain,
                    &mut queue,
                    &mut queued,
                    robots_text.as_deref(),
                    robots_rules.as_ref(),
                )
                .await;
        }

        let pb = ProgressBar::new_spinner();
        pb.set_style(
            ProgressStyle::default_spinner()
                .template("{spinner:.green} [{elapsed}] {msg}")
                .unwrap(),
        );
        pb.set_message("pages: 0 | queue: 1");

        let mut total_links = 0usize;
        let mut internal_links = 0usize;
        let mut external_links = 0usize;
        let mut observed_external_links = BTreeSet::new();
        let mut observed_package_urls = BTreeSet::new();
        let mut page_count = 0usize;
        let mut last_progress_findings_count = 0usize;

        self.emit_progress(ProgressSnapshot {
            pages_scanned: page_count,
            links_found: total_links,
            queue_len: queue.len(),
            current_url: start_url.to_string(),
            current_page_url: None,
            elapsed_secs: accumulated_secs,
            suspicious_domains: Vec::new(),
        });

        while !queue.is_empty() {
            if self.is_cancelled() {
                errors.push("Scan cancelled by user request.".to_string());
                cancelled_by_user = true;
                break;
            }
            if page_count >= self.config.max_pages {
                break;
            }

            let mut jobs = JoinSet::new();
            let target_batch = self
                .effective_concurrency()
                .min(self.config.max_pages.saturating_sub(page_count).max(1));

            while jobs.len() < target_batch {
                let Some(item) = queue.pop_front() else {
                    break;
                };
                if visited.contains(&item.key) || item.depth > self.config.max_depth {
                    continue;
                }

                visited.insert(item.key.clone());
                if let Some(state) = &self.scan_state {
                    let _ = state.mark_in_progress(&item.url);
                }
                if self.config.request_delay_ms > 0 && !jobs.is_empty() {
                    sleep(std::time::Duration::from_millis(
                        self.config.request_delay_ms,
                    ))
                    .await;
                }
                if self.is_cancelled() {
                    errors.push("Scan cancelled by user request.".to_string());
                    cancelled_by_user = true;
                    break;
                }

                let client = self.client.clone();
                let config = self.config.clone();
                let render_browser = self.render_browser.clone();
                jobs.spawn(async move {
                    let result = fetch_page_with(client, config, render_browser, &item.url).await;
                    (item.url, item.depth, result)
                });
            }

            if jobs.is_empty() {
                continue;
            }

            while let Some(joined) = jobs.join_next().await {
                let (url, depth, result) = match joined {
                    Ok(value) => value,
                    Err(e) => {
                        errors.push(format!("crawl worker failed: {}", e));
                        continue;
                    }
                };

                match result {
                    Ok(page) => {
                        if let Some(canonical_url) = &page.canonical_url {
                            if let Some(canonical_key) =
                                parser::crawl_dedup_key(canonical_url, &self.config.query_policy)
                            {
                                visited.insert(canonical_key);
                            }
                        }
                        let mut pending_state_enqueues = Vec::new();
                        for link in &page.links {
                            total_links += 1;
                            match link.link_type {
                                LinkType::Internal => {
                                    internal_links += 1;
                                    if let Some(resolved) = &link.resolved_url {
                                        if depth < self.config.max_depth {
                                            if let Some(entry) = self.enqueue_url(
                                                resolved,
                                                depth + 1,
                                                &site_domain,
                                                &mut queue,
                                                &mut queued,
                                                robots_rules.as_ref(),
                                            ) {
                                                pending_state_enqueues.push(entry);
                                            }
                                        }
                                    }
                                }
                                LinkType::External => {
                                    external_links += 1;
                                    if let Some(resolved) = &link.resolved_url {
                                        if observed_external_links.len()
                                            < MAX_OBSERVED_EXTERNAL_LINKS
                                        {
                                            observed_external_links.insert(resolved.clone());
                                        }
                                    }
                                }
                            }
                            if let Some(resolved) = &link.resolved_url {
                                if crate::detector::matcher::looks_like_install_package_url(
                                    resolved,
                                ) && observed_package_urls.len() < MAX_OBSERVED_EXTERNAL_LINKS
                                {
                                    observed_package_urls.insert(resolved.clone());
                                }
                            }
                        }
                        if let Some(state) = &self.scan_state {
                            if !pending_state_enqueues.is_empty() {
                                let _ = state.enqueue_many(pending_state_enqueues);
                            }
                        }

                        let (findings_count, suspicious_domains) = {
                            let mut det = self.detector.lock().await;
                            det.check_page(&page, &site_domain).await;
                            let count = det.findings_count();
                            // Clone findings when count changes, periodically, or empty.
                            // Avoid cloning the full Vec on every page (enterprise RSS).
                            let need_snapshot = count == 0
                                || count != last_progress_findings_count
                                || page_count % PROGRESS_FINDINGS_EVERY_PAGES == 0;
                            let snapshot = if need_snapshot {
                                det.get_results()
                            } else {
                                Vec::new()
                            };
                            (count, snapshot)
                        };
                        last_progress_findings_count = findings_count;

                        if let Some(state) = &self.scan_state {
                            let _ = state.mark_visited(&url);
                        }

                        if page.render_attempted {
                            discovery.pages_render_attempted += 1;
                        }
                        if page.render_succeeded {
                            discovery.pages_render_succeeded += 1;
                        }

                        page_count += 1;
                        // Enterprise RSS: drop lookup caches mid-job so long crawls do not retain MiB of DNS/RDAP.
                        if page_count % MID_SCAN_CACHE_RECYCLE_EVERY_PAGES == 0 {
                            let mut det = self.detector.lock().await;
                            det.recycle_runtime_caches();
                        }
                        self.emit_progress(ProgressSnapshot {
                            pages_scanned: page_count,
                            links_found: total_links,
                            queue_len: queue.len(),
                            current_url: url.clone(),
                            current_page_url: Some(page.url.clone()),
                            elapsed_secs: accumulated_secs + instant.elapsed().as_secs_f64(),
                            suspicious_domains,
                        });
                    }
                    Err(e) => {
                        if let Some(state) = &self.scan_state {
                            let _ = state.mark_visited(&url);
                        }
                        errors.push(format!("{}: {}", url, e));
                        self.emit_progress(ProgressSnapshot {
                            pages_scanned: page_count,
                            links_found: total_links,
                            queue_len: queue.len(),
                            current_url: url.clone(),
                            current_page_url: None,
                            elapsed_secs: accumulated_secs + instant.elapsed().as_secs_f64(),
                            suspicious_domains: Vec::new(),
                        });
                    }
                }

                pb.set_message(format!(
                    "pages: {} | queue: {} | links: {}",
                    page_count,
                    queue.len(),
                    total_links
                ));
            }
        }

        pb.finish_with_message(format!("scan complete: {} pages", page_count));

        let elapsed_secs = accumulated_secs + instant.elapsed().as_secs_f64();
        if let Some(state) = &self.scan_state {
            let _ = state.save_elapsed_secs(elapsed_secs);
            let _ = if cancelled_by_user {
                state.mark_task_cancelled()
            } else {
                state.mark_task_completed()
            };
        }

        let end_time = chrono::Utc::now();

        // take_results moves findings out and recycles caches (enterprise RSS reclaim).
        // Drop the mutex before building the report so other tasks can recycle ASAP.
        let suspicious_domains = {
            let mut detector = self.detector.lock().await;
            detector.take_results()
        };
        let overall_severity = suspicious_domains
            .iter()
            .map(|d| &d.severity)
            .max()
            .cloned()
            .unwrap_or(Severity::Low);
        let incident_response = IncidentResponse::from_findings(&suspicious_domains, &errors);

        Ok(ScanReport {
            schema_version: "blacklink.report.v2".to_string(),
            target: start_url.to_string(),
            start_time,
            end_time,
            duration_secs: elapsed_secs,
            total_pages: page_count,
            total_links,
            internal_links,
            external_links,
            observed_external_links: observed_external_links.into_iter().collect(),
            observed_package_urls: observed_package_urls.into_iter().collect(),
            suspicious_domains,
            overall_severity,
            incident_response,
            errors,
            baseline_diff: None,
            policy_audit: None,
            last_stage: Some(ScanStage::Finished),
            discovery: Some(discovery),
        })
    }

    fn is_cancelled(&self) -> bool {
        self.cancel_flag
            .as_ref()
            .map(|flag| flag.load(Ordering::Relaxed))
            .unwrap_or(false)
    }

    fn effective_concurrency(&self) -> usize {
        if self.config.render_js {
            self.config.concurrency.clamp(1, 4)
        } else {
            self.config.concurrency.max(1)
        }
    }

    fn emit_progress(&self, snapshot: ProgressSnapshot) {
        if let Some(state) = &self.scan_state {
            let bucket = (snapshot.elapsed_secs / ELAPSED_PERSIST_INTERVAL_SECS).floor() as u64;
            let previous = self.elapsed_save_bucket.load(Ordering::Relaxed);
            if bucket > previous
                && self
                    .elapsed_save_bucket
                    .compare_exchange(previous, bucket, Ordering::Relaxed, Ordering::Relaxed)
                    .is_ok()
            {
                let _ = state.save_elapsed_secs(snapshot.elapsed_secs);
            }
        }
        if let Some(callback) = &self.progress_callback {
            callback(CrawlProgress {
                pages_scanned: snapshot.pages_scanned,
                links_found: snapshot.links_found,
                queue_len: snapshot.queue_len,
                current_url: snapshot.current_url,
                current_page_url: snapshot.current_page_url,
                elapsed_secs: snapshot.elapsed_secs,
                suspicious_domains: snapshot.suspicious_domains,
            });
        }
    }

    fn classify_seed_url(
        &self,
        raw: &str,
        site_domain: &str,
        robots_rules: Option<&RobotsRules>,
    ) -> SeedClassify {
        let Some(normalized) = parser::normalize_crawl_url(raw) else {
            return SeedClassify::Skipped;
        };
        if !parser::is_crawlable_page_url(&normalized) {
            return SeedClassify::Skipped;
        }
        let Ok(url) = Url::parse(&normalized) else {
            return SeedClassify::Skipped;
        };
        let host = url.host_str().unwrap_or_default();
        if !parser::is_associated_domain(host, site_domain) {
            return SeedClassify::Offsite;
        }
        if robots_rules
            .map(|rules| !rules.is_allowed(&url))
            .unwrap_or(false)
        {
            return SeedClassify::BlockedRobots;
        }
        SeedClassify::Enqueueable
    }

    /// Always enqueue the operator-provided start URL.
    ///
    /// Enterprise IR: update APIs, JSON endpoints, and non-HTML URL-rich payloads are
    /// first-class seeds even when path matches `/api/` / `/rest/` skip heuristics used
    /// for *discovered* links. Robots is not applied to the seed — the user explicitly
    /// authorized this URL (defensive scan only).
    fn force_enqueue_seed_url(
        &self,
        raw: &str,
        queue: &mut VecDeque<QueuedUrl>,
        queued: &mut HashSet<String>,
    ) -> Option<(String, usize)> {
        let normalized = parser::normalize_crawl_url(raw)?;
        let Ok(url) = Url::parse(&normalized) else {
            return None;
        };
        if !matches!(url.scheme(), "http" | "https") {
            return None;
        }
        let _ = url; // scheme validated
        let dedup_key = parser::crawl_dedup_key(&normalized, &self.config.query_policy)
            .unwrap_or_else(|| normalized.clone());
        if queued.insert(dedup_key.clone()) {
            let state_entry = (normalized.clone(), 0usize);
            queue.push_back(QueuedUrl {
                url: normalized,
                key: dedup_key,
                depth: 0,
            });
            return Some(state_entry);
        }
        None
    }

    fn enqueue_url(
        &self,
        raw: &str,
        depth: usize,
        site_domain: &str,
        queue: &mut VecDeque<QueuedUrl>,
        queued: &mut HashSet<String>,
        robots_rules: Option<&RobotsRules>,
    ) -> Option<(String, usize)> {
        let normalized = parser::normalize_crawl_url(raw)?;
        if !parser::is_crawlable_page_url(&normalized) {
            return None;
        }

        let Ok(url) = Url::parse(&normalized) else {
            return None;
        };
        let host = url.host_str().unwrap_or_default();
        if !parser::is_associated_domain(host, site_domain) {
            return None;
        }
        if robots_rules
            .map(|rules| !rules.is_allowed(&url))
            .unwrap_or(false)
        {
            return None;
        }

        let dedup_key = parser::crawl_dedup_key(&normalized, &self.config.query_policy)
            .unwrap_or_else(|| normalized.clone());
        if queued.insert(dedup_key.clone()) {
            let state_entry = (normalized.clone(), depth);
            queue.push_back(QueuedUrl {
                url: normalized,
                key: dedup_key,
                depth,
            });
            return Some(state_entry);
        }
        None
    }

    async fn enqueue_discovery_urls(
        &self,
        base_url: &Url,
        site_domain: &str,
        queue: &mut VecDeque<QueuedUrl>,
        queued: &mut HashSet<String>,
        robots_text: Option<&str>,
        robots_rules: Option<&RobotsRules>,
    ) -> DiscoveryStats {
        let mut stats = DiscoveryStats::default();
        stats.robots_fetched = robots_text.is_some();
        // Enterprise RSS: shallow jobs do not need multi-MB portal sitemaps.
        if self.config.max_pages <= 5 {
            if let Some(rules) = robots_rules {
                stats.robots_allow_rules = rules.allow.len();
                stats.robots_disallow_rules = rules.disallow.len();
            }
            return stats;
        }
        let mut sitemap_urls = Vec::new();
        for path in [
            "/sitemap.xml",
            "/sitemap.xml.gz",
            "/sitemap_index.xml",
            "/sitemap_index.xml.gz",
            "/wp-sitemap.xml",
            "/sitemap-index.xml",
            "/sitemaps.xml",
            "/sitemap1.xml",
            "/post-sitemap.xml",
            "/page-sitemap.xml",
            "/news-sitemap.xml",
            "/media-sitemap.xml",
            "/sitemap/sitemap.xml",
            "/sitemap/index.xml",
        ] {
            if let Ok(sitemap) = base_url.join(path) {
                sitemap_urls.push(sitemap.to_string());
            }
        }

        if let Some(text) = robots_text {
            for line in text.lines() {
                let line = line.trim();
                if line.to_ascii_lowercase().starts_with("sitemap:") {
                    let raw = line
                        .split_once(':')
                        .map(|(_, rest)| rest.trim())
                        .unwrap_or_default();
                    if !raw.is_empty() {
                        stats.robots_sitemap_refs += 1;
                        sitemap_urls.push(raw.to_string());
                    }
                }
            }
        }

        if let Some(rules) = robots_rules {
            stats.robots_allow_rules = rules.allow.len();
            stats.robots_disallow_rules = rules.disallow.len();
        }

        let mut seen_sitemaps = HashSet::new();
        let mut pending_state_enqueues = Vec::new();
        // Enterprise RSS: do not explode queue from multi-MB portal sitemaps.
        let sitemap_enqueue_budget = self
            .config
            .max_pages
            .saturating_mul(4)
            .clamp(8, crate::resource::MAX_SITEMAP_URLS_ENQUEUE);
        let sitemap_index_budget = crate::resource::MAX_SITEMAP_INDEX_DOCS;
        while let Some(sitemap_url) = sitemap_urls.pop() {
            if stats.sitemap_urls_enqueued >= sitemap_enqueue_budget {
                break;
            }
            if !seen_sitemaps.insert(sitemap_url.clone()) {
                continue;
            }
            if let Ok(text) = fetch_sitemap_text(&self.client, &self.config, &sitemap_url).await {
                stats.sitemaps_fetched += 1;
                for url in extract_sitemap_urls(&text) {
                    stats.sitemap_locs_seen += 1;
                    let lower = url.to_ascii_lowercase();
                    if (lower.ends_with(".xml") || lower.ends_with(".xml.gz"))
                        && sitemap_urls.len() < sitemap_index_budget
                        && seen_sitemaps.len() < sitemap_index_budget
                    {
                        sitemap_urls.push(url);
                        continue;
                    }
                    match self.classify_seed_url(&url, site_domain, robots_rules) {
                        SeedClassify::Enqueueable => {
                            if let Some(entry) =
                                self.enqueue_url(&url, 1, site_domain, queue, queued, robots_rules)
                            {
                                stats.sitemap_urls_enqueued += 1;
                                pending_state_enqueues.push(entry);
                                if stats.sitemap_urls_enqueued >= sitemap_enqueue_budget {
                                    break;
                                }
                                if pending_state_enqueues.len() >= 64 {
                                    if let Some(state) = &self.scan_state {
                                        let _ =
                                            state.enqueue_many(pending_state_enqueues.drain(..));
                                    }
                                }
                            } else {
                                // Already queued / race with dedup.
                                stats.sitemap_urls_skipped += 1;
                            }
                        }
                        SeedClassify::BlockedRobots => {
                            stats.sitemap_urls_blocked_robots += 1;
                        }
                        SeedClassify::Offsite => {
                            stats.sitemap_urls_offsite += 1;
                        }
                        SeedClassify::Skipped => {
                            stats.sitemap_urls_skipped += 1;
                        }
                    }
                }
            }
        }
        if let Some(state) = &self.scan_state {
            if !pending_state_enqueues.is_empty() {
                let _ = state.enqueue_many(pending_state_enqueues);
            }
        }
        stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovery_seed_quality_score_uses_new_fields() {
        let mut stats = DiscoveryStats::default();
        stats.robots_fetched = true;
        stats.robots_sitemap_refs = 1;
        stats.robots_disallow_rules = 2;
        stats.sitemaps_fetched = 1;
        stats.sitemap_locs_seen = 10;
        stats.sitemap_urls_enqueued = 8;
        stats.sitemap_urls_blocked_robots = 1;
        assert!(stats.seed_quality_score() >= 40);
        assert!(stats.summary_line().contains("blocked=1"));
    }
}
