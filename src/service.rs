//! Shared scan orchestration (v2 Core/Shell boundary).
//!
//! CLI and GUI should call into `ScanService` instead of constructing
//! `Spider`/`Detector` ad hoc. This keeps behavior, policy audit, and events
//! consistent across shells.
//!
//! Resource bounds live in `crate::resource` (sanitize at entry, recycle caches,
//! mid-scan recycle ~16 pages, progress findings every ~8 pages). Operator
//! discoverability (GUI F1 / CLI help): ~4FPS scan · ~500ms active · ~3s idle ·
//! log Simple120/Full400 · free evidence memory · compact layout lowers draw load.

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use anyhow::Result;
use tokio::sync::{mpsc, Mutex};

use crate::baseline;
use crate::case_store;
use crate::config::Config;
use crate::crawler::Spider;
use crate::detector::blacklist::BlacklistStore;
use crate::detector::Detector;
use crate::model::*;
use crate::profile::ProfileKind;

/// Streaming events emitted during a scan job.
#[derive(Debug, Clone)]
pub enum ScanEvent {
    Log(String),
    Stage(ScanStage),
    Progress(CrawlProgress),
    Finished(Box<ScanReport>),
    Error(String),
}

/// Request for one scan job (single or multi-target).
#[derive(Debug, Clone)]
pub struct ScanRequest {
    pub targets: Vec<String>,
    pub config: Config,
    pub profile: Option<ProfileKind>,
    pub baseline_compare: Option<String>,
    pub baseline_save: Option<String>,
    pub cancel_flag: Option<Arc<AtomicBool>>,
    /// Operator asserted authorized use for this scan job.
    pub authorization_acknowledged: bool,
}

impl ScanRequest {
    pub fn single_target(url: impl Into<String>, config: Config) -> Self {
        Self {
            targets: vec![url.into()],
            config,
            profile: None,
            baseline_compare: None,
            baseline_save: None,
            cancel_flag: None,
            authorization_acknowledged: false,
        }
    }
}

pub struct ScanService;

impl ScanService {
    /// Run a scan and return the final report. Optional `events` receive live updates.
    pub async fn run(
        mut request: ScanRequest,
        events: Option<mpsc::UnboundedSender<ScanEvent>>,
    ) -> Result<ScanReport> {
        let emit = |event: ScanEvent| {
            if let Some(tx) = &events {
                let _ = tx.send(event);
            }
        };

        if request.targets.is_empty() {
            anyhow::bail!("No scan targets provided");
        }
        for target in &request.targets {
            if let Err(e) = url::Url::parse(target) {
                anyhow::bail!("Invalid target URL/IP `{}`: {}", target, e);
            }
        }

        // Enterprise footprint: clamp runaway knobs before detector/spider allocate (CLI/GUI/API).
        crate::resource::sanitize_config_resource_bounds(&mut request.config);

        if !request.authorization_acknowledged {
            emit(ScanEvent::Log(
                "WARNING: authorization not acknowledged for this scan (policy_audit.authorization_acknowledged=false)".into(),
            ));
        }
        emit(ScanEvent::Stage(ScanStage::Queued));
        emit(ScanEvent::Log(format!(
            "Starting scan for {} target(s)",
            request.targets.len()
        )));

        let mut policy_audit = build_policy_audit(&request);

        crate::resource::reset_peel_budget_session();
        emit(ScanEvent::Stage(ScanStage::Discover));
        let detector = Arc::new(Mutex::new(Detector::new(&request.config.detect).await?));
        {
            let det = detector.lock().await;
            policy_audit.heuristic_pack_integrity = Some(det.heuristic_pack_integrity_summary());
        }

        let target_desc = if request.targets.len() == 1 {
            request.targets[0].clone()
        } else {
            format!("{} targets", request.targets.len())
        };

        let mut merged = ScanReport {
            schema_version: "blacklink.report.v2".to_string(),
            target: target_desc,
            start_time: chrono::Utc::now(),
            end_time: chrono::Utc::now(),
            duration_secs: 0.0,
            total_pages: 0,
            total_links: 0,
            internal_links: 0,
            external_links: 0,
            observed_external_links: Vec::new(),
            observed_package_urls: Vec::new(),
            suspicious_domains: Vec::new(),
            overall_severity: Severity::Low,
            incident_response: IncidentResponse::from_findings(&[], &[]),
            errors: Vec::new(),
            baseline_diff: None,
            policy_audit: Some(policy_audit),
            last_stage: Some(ScanStage::Discover),
            discovery: None,
        };

        let cancel_flag = request
            .cancel_flag
            .clone()
            .unwrap_or_else(|| Arc::new(AtomicBool::new(false)));

        for (idx, target_url) in request.targets.iter().enumerate() {
            if cancel_flag.load(Ordering::Relaxed) {
                emit(ScanEvent::Log("Scan cancelled.".to_string()));
                emit(ScanEvent::Stage(ScanStage::Cancelled));
                merged.errors.push("Scan cancelled by user.".to_string());
                merged.last_stage = Some(ScanStage::Cancelled);
                // Recycle immediately so long multi-target cancel does not retain caches.
                {
                    let mut det = detector.lock().await;
                    det.recycle_runtime_caches();
                }
                break;
            }

            emit(ScanEvent::Log(format!(
                "[{}/{}] Crawling {}",
                idx + 1,
                request.targets.len(),
                target_url
            )));
            emit(ScanEvent::Stage(ScanStage::Crawl));
            merged.last_stage = Some(ScanStage::Crawl);

            let events_for_progress = events.clone();
            let progress_callback = Arc::new(move |progress: CrawlProgress| {
                if let Some(tx) = &events_for_progress {
                    // Approximate pipeline stage from progress content.
                    let stage = if progress.pages_scanned == 0 {
                        ScanStage::Discover
                    } else if progress.suspicious_domains.is_empty() {
                        ScanStage::Crawl
                    } else {
                        ScanStage::Match
                    };
                    let _ = tx.send(ScanEvent::Stage(stage));
                    let _ = tx.send(ScanEvent::Progress(progress));
                }
            });

            let mut spider = Spider::with_cancel_and_progress(
                &request.config.crawler,
                detector.clone(),
                Some(cancel_flag.clone()),
                Some(progress_callback),
            );

            match spider.crawl(target_url).await {
                Ok(mut report) => {
                    // Drop per-target lookup caches ASAP (findings already in report).
                    {
                        let mut det = detector.lock().await;
                        det.recycle_runtime_caches();
                    }
                    emit(ScanEvent::Stage(ScanStage::Verify));
                    merged.total_pages += report.total_pages;
                    merged.total_links += report.total_links;
                    merged.internal_links += report.internal_links;
                    merged.external_links += report.external_links;
                    merged.duration_secs += report.duration_secs;
                    merged
                        .observed_external_links
                        .append(&mut report.observed_external_links);
                    merged
                        .observed_package_urls
                        .append(&mut report.observed_package_urls);
                    merged
                        .suspicious_domains
                        .append(&mut report.suspicious_domains);
                    if let Some(d) = report.discovery.take() {
                        match &mut merged.discovery {
                            Some(acc) => {
                                acc.robots_fetched = acc.robots_fetched || d.robots_fetched;
                                acc.robots_allow_rules =
                                    acc.robots_allow_rules.max(d.robots_allow_rules);
                                acc.robots_disallow_rules =
                                    acc.robots_disallow_rules.max(d.robots_disallow_rules);
                                acc.sitemaps_fetched += d.sitemaps_fetched;
                                acc.sitemap_locs_seen += d.sitemap_locs_seen;
                                acc.sitemap_urls_enqueued += d.sitemap_urls_enqueued;
                                acc.sitemap_urls_blocked_robots += d.sitemap_urls_blocked_robots;
                                acc.sitemap_urls_offsite += d.sitemap_urls_offsite;
                                acc.sitemap_urls_skipped += d.sitemap_urls_skipped;
                                acc.robots_sitemap_refs += d.robots_sitemap_refs;
                                acc.pages_render_attempted += d.pages_render_attempted;
                                acc.pages_render_succeeded += d.pages_render_succeeded;
                            }
                            None => merged.discovery = Some(d),
                        }
                    }
                    if report.overall_severity > merged.overall_severity {
                        merged.overall_severity = report.overall_severity;
                    }
                    merged.errors.append(&mut report.errors);
                    merged.last_stage = Some(ScanStage::Verify);
                }
                Err(e) => {
                    {
                        let mut det = detector.lock().await;
                        det.recycle_runtime_caches();
                    }
                    let err = format!("{} scan failed: {}", target_url, e);
                    merged.errors.push(err.clone());
                    emit(ScanEvent::Log(err));
                }
            }
        }

        emit(ScanEvent::Stage(ScanStage::Report));
        merged.last_stage = Some(ScanStage::Report);
        merged.end_time = chrono::Utc::now();
        merged.observed_external_links.sort();
        merged.observed_external_links.dedup();
        merged.observed_package_urls.sort();
        merged.observed_package_urls.dedup();
        merged.ensure_finding_fingerprints();

        // Merge findings with same fingerprint across multi-target scans.
        merge_findings_by_fingerprint(&mut merged.suspicious_domains);
        merged.suspicious_domains.shrink_to_fit();
        merged.observed_external_links.shrink_to_fit();
        merged.observed_package_urls.shrink_to_fit();
        merged.errors.shrink_to_fit();

        if let Some(path) = &request.baseline_compare {
            match baseline::compare_report(&merged, path) {
                Ok(diff) => {
                    emit(ScanEvent::Log(format!("Baseline compared: {}", path)));
                    merged.baseline_diff = Some(diff);
                }
                Err(e) => {
                    emit(ScanEvent::Log(format!(
                        "Baseline comparison failed: {} ({})",
                        path, e
                    )));
                }
            }
        }

        merged.rebuild_incident_response();

        if let Some(path) = &request.baseline_save {
            match baseline::save_report(&merged, path) {
                Ok(()) => emit(ScanEvent::Log(format!("Scan baseline saved: {}", path))),
                Err(e) => emit(ScanEvent::Log(format!(
                    "Baseline save failed: {} ({})",
                    path, e
                ))),
            }
        }

        if cancel_flag.load(Ordering::Relaxed) {
            merged.last_stage = Some(ScanStage::Cancelled);
            emit(ScanEvent::Stage(ScanStage::Cancelled));
        } else {
            merged.last_stage = Some(ScanStage::Finished);
            emit(ScanEvent::Stage(ScanStage::Finished));
        }

        // Persist case history for CLI/GUI parity (best-effort).
        if let Some(summary) = case_store::autosave_report(&merged) {
            emit(ScanEvent::Log(format!(
                "Case saved: {} (open findings: {})",
                summary.id, summary.open_findings
            )));
        }

        // Full recycle: free intel-match working set before returning report.
        {
            let mut det = detector.lock().await;
            det.release_after_export();
        }
        drop(detector);

        // Reclaim heavy evidence buffers before clone/emit (enterprise GUI RSS).
        merged.reclaim_heavy_buffers();
        // One clone for event subscribers; caller receives owned report (CLI/GUI parity).
        emit(ScanEvent::Finished(Box::new(merged.clone())));
        Ok(merged)
    }

    /// Blocking helper for CLI shells.
    pub fn run_blocking(request: ScanRequest) -> Result<ScanReport> {
        // Bounded runtime: avoid default multi-thread oversubscription on analyst laptops.
        let workers = crate::resource::clamp_runtime_workers(request.config.crawler.concurrency);
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(workers)
            .enable_all()
            .thread_name("bl-scan")
            .build()?;
        rt.block_on(Self::run(request, None))
    }
}

fn build_policy_audit(request: &ScanRequest) -> PolicyAudit {
    let store = BlacklistStore::load_local().unwrap_or_default();
    let status = store.status();
    PolicyAudit {
        profile: request.profile.map(|p| p.as_str().to_string()),
        max_depth: request.config.crawler.max_depth,
        concurrency: request.config.crawler.concurrency,
        respect_robots: request.config.crawler.respect_robots,
        render_js: request.config.crawler.render_js,
        extract_packs: request.config.crawler.extract_packs.clone(),
        enable_heuristic: request.config.detect.enable_heuristic,
        heuristic_modules: request
            .config
            .detect
            .heuristic_modules_effective()
            .active_module_ids(),
        heuristic_modules_summary: Some(
            request
                .config
                .detect
                .heuristic_modules_effective()
                .summary_line(),
        ),
        heuristic_packs: request.config.detect.heuristic_packs.clone(),
        heuristic_pack_require_signature: request.config.detect.heuristic_pack_require_signature,
        heuristic_pack_integrity: None,
        enable_dns_resolution: request.config.detect.enable_dns_resolution,
        verify_external_redirects: request.config.detect.verify_external_redirects,
        block_private_redirects: request.config.detect.block_private_redirects,
        ignore_static: request.config.detect.ignore_static,
        follow_redirects: request.config.advanced.follow_redirects,
        verify_ssl: request.config.advanced.verify_ssl,
        enrich_tls_certs: request.config.detect.enrich_tls_certs,
        allowlist_file: request.config.detect.allowlist_file.clone(),
        threat_package_entries: Some(status.total_entries),
        threat_package_age_hours: Some(status.age_hours.max(0) as u64),
        tool_version: env!("CARGO_PKG_VERSION").to_string(),
        authorization_acknowledged: request.authorization_acknowledged,
    }
}

fn merge_findings_by_fingerprint(findings: &mut Vec<DetectionResult>) {
    use std::collections::HashMap;
    let mut map: HashMap<String, DetectionResult> = HashMap::new();
    for mut finding in findings.drain(..) {
        finding.ensure_fingerprint();
        let key = finding.fingerprint.clone();
        map.entry(key)
            .and_modify(|existing| {
                existing.occurrences.extend(finding.occurrences.clone());
                if finding.severity > existing.severity {
                    existing.severity = finding.severity.clone();
                }
                if finding.confidence_score > existing.confidence_score {
                    existing.confidence_score = finding.confidence_score;
                }
                for exp in &finding.explanations {
                    if !existing.explanations.contains(exp) {
                        existing.explanations.push(exp.clone());
                    }
                }
                for block in &finding.recommended_blocks {
                    if !existing.recommended_blocks.contains(block) {
                        existing.recommended_blocks.push(block.clone());
                    }
                }
            })
            .or_insert(finding);
    }
    let mut merged: Vec<_> = map.into_values().collect();
    merged.sort_by(|a, b| b.severity.cmp(&a.severity));
    *findings = merged;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_audit_includes_tool_version() {
        let req = ScanRequest::single_target("https://example.com", Config::default());
        let audit = build_policy_audit(&req);
        assert_eq!(audit.tool_version, env!("CARGO_PKG_VERSION"));
        assert!(audit.threat_package_entries.is_some());
    }
}
