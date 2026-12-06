//! Enterprise resource footprint policy.
//!
//! Security tools must stay usable on analyst laptops during long IR crawls.
//! Bounds and recycle hooks live here so CLI/GUI/API share one policy and
//! modules do not invent unbounded caches.
//!
//! Secure-SDLC notes:
//! - Prefer hard caps over soft heuristics for body sizes and cache entries
//! - Always pair acquire (HTTP client, temp profile, DB) with RAII Drop
//! - Recycle after each target and fully release after export / scan end
//! - Never leave host system proxy/firewall/state mutated on process exit
//!
//! Operator discoverability (GUI F1 / CLI help / docs): ~4FPS scan (`GUI_REPAINT_SCANNING_MS`=250) ·
//! ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle every
//! `MID_SCAN_CACHE_RECYCLE_EVERY_PAGES` (~16) · progress findings every
//! `PROGRESS_FINDINGS_EVERY_PAGES` (~8) · free evidence memory · compact layout lowers draw load.

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicU32, Ordering};

/// DNS resolve cache entries retained during a job.
pub const MAX_DNS_CACHE_ENTRIES: usize = 2_048;
/// External redirect verification cache entries.
pub const MAX_REDIRECT_CACHE_ENTRIES: usize = 1_024;
/// RDAP / network-owner style cache entries.
pub const MAX_NETWORK_CACHE_ENTRIES: usize = 1_024;
/// Title probe body for redirect enrichment.
pub const MAX_TITLE_BODY_BYTES: usize = 65_536;

/// HTML page body read cap in the spider (bytes).
pub const MAX_HTML_BODY_BYTES: usize = 2_097_152; // 2 MiB
/// Sitemap document cap (bytes).
pub const MAX_SITEMAP_BYTES: usize = 512 * 1024; // 512 KiB — enterprise RSS (portals ship multi-MB sitemaps)
/// Per-page remote JS bundle downloads (enterprise RSS: same-site only, budgeted).
pub const MAX_JS_BUNDLES_PER_PAGE: usize = 4;
/// Single JS bundle body cap (bytes).
pub const MAX_JS_BUNDLE_BYTES: usize = 512 * 1024; // 512 KiB
/// Soft clip for JS expand / NET_SINK scan window (bytes).
pub const MAX_JS_SCAN_BYTES: usize = 384 * 1024;

/// GUI log ring buffer size (enterprise desktop fluidity).
pub const MAX_GUI_LOG_LINES: usize = 400;
/// Guided simple: tighter log ring so the side panel stays scannable (#181).
pub const MAX_GUI_LOG_LINES_SIMPLE: usize = 120;
/// Live scan UI repaint interval (~4 FPS) for counters without spinning the GPU.
pub const GUI_REPAINT_SCANNING_MS: u64 = 250;
/// Rules/API activity repaint interval while not scanning.
pub const GUI_REPAINT_ACTIVE_MS: u64 = 500;
/// Idle desktop repaint interval (enterprise tools should not spin when idle).
pub const GUI_REPAINT_IDLE_SECS: u64 = 3;
/// Progress events may attach findings only every N pages (clone cost).
pub const PROGRESS_FINDINGS_EVERY_PAGES: usize = 8;
/// Recycle detector DNS/redirect/network caches every N pages (enterprise RSS).
pub const MID_SCAN_CACHE_RECYCLE_EVERY_PAGES: usize = 16;
/// Cap observed external URL strings retained for the scan report (enterprise RSS).
pub const MAX_OBSERVED_EXTERNAL_LINKS: usize = 4_096;
/// Max page URLs enqueued from sitemaps per scan (scaled further by max_pages).
pub const MAX_SITEMAP_URLS_ENQUEUE: usize = 256;
/// Nested sitemap index documents to chase.
pub const MAX_SITEMAP_INDEX_DOCS: usize = 16;

/// CLI/GUI blocking runtime worker threads (clamp).
pub const RUNTIME_WORKERS_MIN: usize = 2;
pub const RUNTIME_WORKERS_MAX: usize = 8;

/// Hard upper bounds applied at job start (enterprise anti-runaway; CLI/GUI still set soft defaults).
pub const MAX_PAGES_HARD_CAP: usize = 100_000;
pub const MAX_CONCURRENCY_HARD_CAP: usize = 64;
pub const MAX_DEPTH_HARD_CAP: usize = 32;
pub const MAX_DNS_LOOKUPS_HARD_CAP: usize = 10_000;
pub const MAX_EXTERNAL_VERIFICATIONS_HARD_CAP: usize = 5_000;

/// Offline extract / parser input body cap (bytes). Aligns CLI extract with spider HTML cap.
pub const MAX_EXTRACT_INPUT_BYTES: usize = MAX_HTML_BODY_BYTES;
/// Hard cap on links retained from a single page body after extract/dedup (enterprise RSS).
pub const MAX_EXTRACTED_LINKS_PER_PAGE: usize = 8_192;
/// Budget for multipass JS/server peel expansions (bytes of decoded frontier).
pub const MAX_PEEL_EXPAND_BYTES: usize = 256 * 1024;
/// Max peel matches per specialized rebuild (chr/pack/entity/etc.).
pub const MAX_PEEL_MATCHES: usize = 24;
/// Cap raw snippet length retained per occurrence after scan (GUI RSS / export hygiene).
pub const MAX_OCCURRENCE_SNIPPET_CHARS: usize = 512;
/// Cap redirect chain steps retained per verification after scan.
pub const MAX_REDIRECT_CHAIN_STEPS: usize = 16;
/// Cap observed external URL strings kept in the in-memory GUI report after finish.
/// Full inventory remains in case DB / exports when saved during scan.
pub const MAX_GUI_OBSERVED_EXTERNAL_LINKS: usize = 2_048;
/// Cap occurrences retained per finding after scan (enterprise GUI RSS / triage density).
pub const MAX_OCCURRENCES_PER_FINDING: usize = 64;
/// Cap analyst explanation strings retained per finding after reclaim.
pub const MAX_FINDING_EXPLANATIONS: usize = 16;
/// Cap recommended block strings retained per finding after reclaim.
pub const MAX_FINDING_RECOMMENDED_BLOCKS: usize = 16;
/// Cap characters kept for recommendation / matched_rule text after reclaim.
pub const MAX_FINDING_TEXT_CHARS: usize = 2_048;
/// Cap crawl error strings retained on the in-memory report after reclaim.
pub const MAX_REPORT_ERRORS: usize = 256;

/// Max absolute-URL captures retained from the SERVER_INJECT matrix per page (enterprise RSS).
pub const MAX_SERVER_INJECT_CAPTURES_PER_PAGE: usize = 256;

/// Skip scan/batch startup auto-update when local .bltip is fresher than this (hours).
/// Enterprise: avoid re-downloading/parsing tens of thousands of indicators every run.
pub const AUTO_UPDATE_TTL_HOURS: i64 = 12;

/// Env var to force-skip startup auto-update (CLI/GUI/automation parity).
pub const ENV_NO_AUTO_UPDATE: &str = "BLACKLINK_NO_AUTO_UPDATE";

/// Insert into a bounded map with cheap eviction when full.
pub fn cache_insert_bounded<K, V>(
    map: &mut std::collections::HashMap<K, V>,
    key: K,
    value: V,
    max_entries: usize,
) where
    K: Eq + std::hash::Hash + Clone,
{
    if map.len() >= max_entries && !map.contains_key(&key) {
        // Cheap FIFO-ish eviction: drop an arbitrary entry (HashMap iter order).
        if let Some(old) = map.keys().next().cloned() {
            map.remove(&old);
        }
    }
    map.insert(key, value);
}

/// Clamp concurrency for multi-thread Tokio runtimes used by CLI shells.
pub fn clamp_runtime_workers(concurrency: usize) -> usize {
    concurrency.clamp(RUNTIME_WORKERS_MIN, RUNTIME_WORKERS_MAX)
}

/// Shrink a `Vec` capacity back toward length after large temporary growth.
pub fn shrink_vec<T>(v: &mut Vec<T>) {
    v.shrink_to_fit();
}

/// Reclaim excess `String` capacity after large temporary growth (decoded bodies, expand frontiers).
pub fn reclaim_string(s: &mut String) {
    s.shrink_to_fit();
}

thread_local! {
    /// Reused ASCII-lowercase scratch for prefilter / peel keyword gates (enterprise RSS).
    static ASCII_LOWER_BUF: RefCell<String> = RefCell::new(String::new());
    /// Last source identity that filled [`ASCII_LOWER_BUF`] (`ptr`, clipped_len).
    /// Multi-stack peels call `with_ascii_lowercase` hundreds of times per page on the
    /// same body; memoizing avoids re-folding multi-hundred-KB HTML each gate.
    static ASCII_LOWER_SRC: Cell<Option<(*const u8, usize)>> = Cell::new(None);
    /// Fold count for tests / optional telemetry (does not affect detection).
    static ASCII_LOWER_FOLDS: Cell<u64> = Cell::new(0);
}
// Cross-thread peel diagnostics (crawler workers → GUI main thread).
// Last-page snapshot for pipeline strip; session totals for scan-level budget UX.
static PEELS_RAN_LAST: AtomicU32 = AtomicU32::new(0);
static PEELS_SKIPPED_LAST: AtomicU32 = AtomicU32::new(0);
static PEELS_RAN_SESSION: AtomicU32 = AtomicU32::new(0);
static PEELS_SKIPPED_SESSION: AtomicU32 = AtomicU32::new(0);
static PAGES_WITH_PEELS_SESSION: AtomicU32 = AtomicU32::new(0);
static PAGES_BUDGET_STOP_SESSION: AtomicU32 = AtomicU32::new(0);
static PEELS_PREFILTER_SKIP_LAST: AtomicU32 = AtomicU32::new(0);
static PEELS_PREFILTER_SKIP_SESSION: AtomicU32 = AtomicU32::new(0);

/// Run `f` with an ASCII-lowercased view of `s`, reusing a thread-local buffer.
///
/// Non-ASCII characters are kept as-is; all IR carrier markers we gate on are ASCII.
/// Input is clipped to [`MAX_EXTRACT_INPUT_BYTES`] at a char boundary.
///
/// **Memoization:** if `s` is the same pointer + clipped length as the previous call
/// on this thread (typical during one page extract), the lowercased buffer is reused
/// without re-scanning. Call [`reclaim_ascii_lowercase_scratch`] after the page to
/// drop identity and reclaim capacity.
#[inline]
pub fn with_ascii_lowercase<R>(s: &str, f: impl FnOnce(&str) -> R) -> R {
    let end = {
        let mut e = s.len().min(MAX_EXTRACT_INPUT_BYTES);
        while e > 0 && !s.is_char_boundary(e) {
            e -= 1;
        }
        e
    };
    let key = (s.as_ptr(), end);
    ASCII_LOWER_BUF.with(|cell| {
        let mut buf = cell.borrow_mut();
        let hit = ASCII_LOWER_SRC.get() == Some(key) && buf.len() == end;
        if !hit {
            buf.clear();
            let slice = &s[..end];
            let need = slice.len().saturating_sub(buf.capacity());
            if need > 0 {
                buf.reserve(need);
            }
            if slice.is_ascii() {
                // Fast path: pure ASCII pages (common IR dumps / CMS HTML).
                // Fold in-place into the String buffer (one allocation, no char loop).
                // SAFETY: ASCII bytes remain valid UTF-8 after make_ascii_lowercase.
                unsafe {
                    let vec = buf.as_mut_vec();
                    vec.clear();
                    vec.extend_from_slice(slice.as_bytes());
                    vec.make_ascii_lowercase();
                }
            } else {
                for ch in slice.chars() {
                    if ch.is_ascii() {
                        buf.push(ch.to_ascii_lowercase());
                    } else {
                        buf.push(ch);
                    }
                }
            }
            ASCII_LOWER_SRC.set(Some(key));
            ASCII_LOWER_FOLDS.set(ASCII_LOWER_FOLDS.get().saturating_add(1));
        }
        f(buf.as_str())
    })
}

/// Number of times the lowercase buffer was rebuilt on this thread (tests / telemetry).
#[cfg(test)]
pub fn ascii_lowercase_fold_count() -> u64 {
    ASCII_LOWER_FOLDS.get()
}

#[cfg(test)]
pub fn reset_ascii_lowercase_fold_count() {
    ASCII_LOWER_FOLDS.set(0);
    reclaim_ascii_lowercase_scratch();
}

/// Shrink thread-local lowercase scratch if it grew huge (call after page extract).
pub fn reclaim_ascii_lowercase_scratch() {
    // Keep peel stats until next extract overwrites them;
    // only lowercase identity is page-scoped here.
    ASCII_LOWER_SRC.set(None);
    ASCII_LOWER_BUF.with(|cell| {
        let mut buf = cell.borrow_mut();
        buf.clear();
        // Keep a modest reserve for typical pages; drop multi-MiB capacity.
        if buf.capacity() > 256 * 1024 {
            *buf = String::with_capacity(64 * 1024);
        }
    })
}

/// Record how many specialized peels ran on the current page (diagnostics / GUI budget).
/// Updates last-page snapshot and accumulates session totals (cross-thread safe).
#[inline]
pub fn note_peels_ran(n: u32) {
    PEELS_RAN_LAST.store(n, Ordering::Relaxed);
    PEELS_RAN_SESSION.fetch_add(n, Ordering::Relaxed);
    if n > 0 {
        PAGES_WITH_PEELS_SESSION.fetch_add(1, Ordering::Relaxed);
    }
}

/// Record how many peels were skipped after link inventory hit the hard cap.
#[inline]
pub fn note_peel_budget_stop(skipped: u32) {
    PEELS_SKIPPED_LAST.store(skipped, Ordering::Relaxed);
    if skipped > 0 {
        PEELS_SKIPPED_SESSION.fetch_add(skipped, Ordering::Relaxed);
        PAGES_BUDGET_STOP_SESSION.fetch_add(1, Ordering::Relaxed);
    }
}

/// Record peels skipped by page-level keyword prefilter (v3 #164).
/// Does not change detection; diagnostics only.
#[inline]
pub fn note_peel_prefilter_skip(skipped: u32) {
    PEELS_PREFILTER_SKIP_LAST.store(skipped, Ordering::Relaxed);
    if skipped > 0 {
        PEELS_PREFILTER_SKIP_SESSION.fetch_add(skipped, Ordering::Relaxed);
    }
}

/// Last-page prefilter skips (keyword needles all absent).
#[inline]
pub fn peel_prefilter_stats() -> u32 {
    PEELS_PREFILTER_SKIP_LAST.load(Ordering::Relaxed)
}

/// Session total peels skipped by keyword prefilter.
#[inline]
pub fn peel_prefilter_session_stats() -> u32 {
    PEELS_PREFILTER_SKIP_SESSION.load(Ordering::Relaxed)
}

/// Last-page specialized peel diagnostics: (ran, skipped_by_budget).
#[inline]
pub fn peel_budget_stats() -> (u32, u32) {
    (
        PEELS_RAN_LAST.load(Ordering::Relaxed),
        PEELS_SKIPPED_LAST.load(Ordering::Relaxed),
    )
}

/// Scan-session peel budget totals: (ran, skipped, pages_with_peels, pages_budget_stop).
#[inline]
pub fn peel_budget_session_stats() -> (u32, u32, u32, u32) {
    (
        PEELS_RAN_SESSION.load(Ordering::Relaxed),
        PEELS_SKIPPED_SESSION.load(Ordering::Relaxed),
        PAGES_WITH_PEELS_SESSION.load(Ordering::Relaxed),
        PAGES_BUDGET_STOP_SESSION.load(Ordering::Relaxed),
    )
}

/// Reset last-page peel snapshot only (per extract). Session totals keep accumulating.
#[inline]
pub fn reset_peel_budget_stats() {
    PEELS_RAN_LAST.store(0, Ordering::Relaxed);
    PEELS_SKIPPED_LAST.store(0, Ordering::Relaxed);
    PEELS_PREFILTER_SKIP_LAST.store(0, Ordering::Relaxed);
}

/// Reset scan-session peel accumulators (call when a new scan starts).
#[inline]
pub fn reset_peel_budget_session() {
    PEELS_RAN_LAST.store(0, Ordering::Relaxed);
    PEELS_SKIPPED_LAST.store(0, Ordering::Relaxed);
    PEELS_PREFILTER_SKIP_LAST.store(0, Ordering::Relaxed);
    PEELS_RAN_SESSION.store(0, Ordering::Relaxed);
    PEELS_SKIPPED_SESSION.store(0, Ordering::Relaxed);
    PEELS_PREFILTER_SKIP_SESSION.store(0, Ordering::Relaxed);
    PAGES_WITH_PEELS_SESSION.store(0, Ordering::Relaxed);
    PAGES_BUDGET_STOP_SESSION.store(0, Ordering::Relaxed);
}


/// True when env requests no startup auto-update (`1`/`true`/`yes`/`on`).
pub fn auto_update_blocked_by_env() -> bool {
    match std::env::var(ENV_NO_AUTO_UPDATE) {
        Ok(v) => {
            let v = v.trim().to_ascii_lowercase();
            matches!(v.as_str(), "1" | "true" | "yes" | "on")
        }
        Err(_) => false,
    }
}

/// Whether local threat package is fresh enough to skip network auto-update.
pub fn threat_package_is_fresh(age_hours: i64) -> bool {
    age_hours >= 0 && age_hours < AUTO_UPDATE_TTL_HOURS
}

/// Cap retained extract links (enterprise RSS) and reclaim excess capacity.
pub fn finalize_extracted_links<T>(links: &mut Vec<T>) {
    if links.len() > MAX_EXTRACTED_LINKS_PER_PAGE {
        links.truncate(MAX_EXTRACTED_LINKS_PER_PAGE);
    }
    shrink_vec(links);
}

/// Clamp crawl/detect knobs so a malicious/mis-set config cannot unbounded-allocate.
/// Call once at ScanService job entry (CLI/GUI/API parity).
pub fn sanitize_config_resource_bounds(config: &mut crate::config::Config) {
    config.crawler.max_depth = config.crawler.max_depth.clamp(0, MAX_DEPTH_HARD_CAP);
    config.crawler.concurrency = config
        .crawler
        .concurrency
        .clamp(1, MAX_CONCURRENCY_HARD_CAP);
    config.crawler.max_pages = config.crawler.max_pages.min(MAX_PAGES_HARD_CAP).max(1);
    if config.crawler.timeout == 0 {
        config.crawler.timeout = 1;
    }
    config.crawler.timeout = config.crawler.timeout.min(300);
    config.crawler.retries = config.crawler.retries.min(10);
    config.crawler.render_timeout = config.crawler.render_timeout.clamp(1, 120);

    config.detect.max_dns_lookups = config.detect.max_dns_lookups.min(MAX_DNS_LOOKUPS_HARD_CAP);
    config.detect.max_external_verifications = config
        .detect
        .max_external_verifications
        .min(MAX_EXTERNAL_VERIFICATIONS_HARD_CAP);
    config.detect.dns_timeout = config.detect.dns_timeout.clamp(1, 60);
    config.detect.external_verify_timeout = config.detect.external_verify_timeout.clamp(1, 60);

    // Enterprise RSS / responsiveness: shallow jobs (quick / max_pages<=5) must not
    // fan out hundreds of redirect/DNS probes on portal homepages. Intel match itself
    // is O(1) via RuleSet HashMap; this caps the remaining network work.
    if config.crawler.max_pages <= 5 {
        // Shallow / quick IR: domain intel is HashMap O(1). Skip network fan-out
        // (DNS + redirect probes) that made portal homepages multi-minute hangs.
        config.detect.verify_external_redirects = false;
        config.detect.enable_dns_resolution = false;
        config.detect.max_external_verifications = 0;
        config.detect.max_dns_lookups = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn clamp_runtime_workers_bounds() {
        assert_eq!(clamp_runtime_workers(1), RUNTIME_WORKERS_MIN);
        assert_eq!(clamp_runtime_workers(20), RUNTIME_WORKERS_MAX);
        assert_eq!(clamp_runtime_workers(4), 4);
    }

    #[test]
    fn cache_insert_bounded_evicts() {
        let mut map = HashMap::new();
        for i in 0..32 {
            cache_insert_bounded(&mut map, i, i * 10, 8);
        }
        assert!(map.len() <= 8);
    }

    #[test]
    fn sanitize_config_resource_bounds_clamps() {
        let mut cfg = crate::config::Config::default();
        cfg.crawler.concurrency = 10_000;
        cfg.crawler.max_pages = 9_999_999;
        cfg.crawler.max_depth = 999;
        cfg.detect.max_dns_lookups = 9_999_999;
        sanitize_config_resource_bounds(&mut cfg);
        assert!(cfg.crawler.concurrency <= MAX_CONCURRENCY_HARD_CAP);
        assert!(cfg.crawler.max_pages <= MAX_PAGES_HARD_CAP);
        assert!(cfg.crawler.max_depth <= MAX_DEPTH_HARD_CAP);
        assert!(cfg.detect.max_dns_lookups <= MAX_DNS_LOOKUPS_HARD_CAP);
    }

    #[test]
    fn max_extract_input_aligned_with_html_body() {
        assert_eq!(MAX_EXTRACT_INPUT_BYTES, MAX_HTML_BODY_BYTES);
        assert!(MAX_EXTRACTED_LINKS_PER_PAGE >= 1024);
        assert!(MAX_PEEL_MATCHES >= 8);
        assert!(MAX_SERVER_INJECT_CAPTURES_PER_PAGE >= 64);
    }

    #[test]
    fn reclaim_string_shrinks_capacity() {
        let mut s = String::with_capacity(4096);
        s.push_str("http");
        reclaim_string(&mut s);
        assert!(s.capacity() < 4096 || s.capacity() == s.len());
    }

    #[test]
    fn shrink_vec_reduces_capacity_after_clear() {
        let mut v = Vec::with_capacity(1024);
        v.extend(0..10);
        v.clear();
        shrink_vec(&mut v);
        assert!(v.capacity() < 1024 || v.capacity() == 0);
    }

    #[test]
    fn threat_package_is_fresh_bounds() {
        assert!(threat_package_is_fresh(0));
        assert!(threat_package_is_fresh(AUTO_UPDATE_TTL_HOURS - 1));
        assert!(!threat_package_is_fresh(AUTO_UPDATE_TTL_HOURS));
        assert!(!threat_package_is_fresh(AUTO_UPDATE_TTL_HOURS + 5));
        assert!(!threat_package_is_fresh(-1));
    }

    #[test]
    fn finalize_extracted_links_truncates_and_shrinks() {
        let mut v: Vec<u32> = (0..(MAX_EXTRACTED_LINKS_PER_PAGE as u32 + 50)).collect();
        finalize_extracted_links(&mut v);
        assert_eq!(v.len(), MAX_EXTRACTED_LINKS_PER_PAGE);
        assert!(v.capacity() <= MAX_EXTRACTED_LINKS_PER_PAGE + 64);
    }

    #[test]
    fn with_ascii_lowercase_folds_ascii() {
        let hit = with_ascii_lowercase("Http::Send FOO", |low| low.contains("http::send"));
        assert!(hit);
        let hit2 = with_ascii_lowercase("Clean Marketing", |low| low.contains("http::send"));
        assert!(!hit2);
    }

    #[test]
    fn reclaim_ascii_lowercase_scratch_safe() {
        with_ascii_lowercase(&"A".repeat(10_000), |_low| ());
        reclaim_ascii_lowercase_scratch();
        // second use still works
        let ok = with_ascii_lowercase("OkHttp", |low| low.contains("okhttp"));
        assert!(ok);
    }

    #[test]
    fn with_ascii_lowercase_memoizes_same_page_body() {
        reset_ascii_lowercase_fold_count();
        let page = "Hello OkHttp RestTemplate BASE64_DECODE ".repeat(200);
        let a = with_ascii_lowercase(&page, |low| low.contains("okhttp"));
        assert!(a);
        assert_eq!(ascii_lowercase_fold_count(), 1);
        // Same pointer/len — multi-stack peels must not re-fold.
        for _ in 0..20 {
            let hit = with_ascii_lowercase(&page, |low| {
                low.contains("okhttp") && low.contains("resttemplate")
            });
            assert!(hit);
        }
        assert_eq!(
            ascii_lowercase_fold_count(),
            1,
            "memoized gates should not re-fold the same body"
        );
        let other = "Clean Marketing Copy";
        let miss = with_ascii_lowercase(other, |low| low.contains("okhttp"));
        assert!(!miss);
        assert_eq!(ascii_lowercase_fold_count(), 2);
        reclaim_ascii_lowercase_scratch();
        let again = with_ascii_lowercase(&page, |low| low.contains("okhttp"));
        assert!(again);
        assert_eq!(ascii_lowercase_fold_count(), 3);
    }

    #[test]
    fn peel_budget_stats_roundtrip() {
        reset_peel_budget_session();
        assert_eq!(peel_budget_stats(), (0, 0));
        assert_eq!(peel_budget_session_stats(), (0, 0, 0, 0));
        note_peels_ran(12);
        note_peel_budget_stop(3);
        assert_eq!(peel_budget_stats(), (12, 3));
        assert_eq!(peel_budget_session_stats(), (12, 3, 1, 1));
        // Per-extract reset clears last-page snapshot only.
        reset_peel_budget_stats();
        assert_eq!(peel_budget_stats(), (0, 0));
        assert_eq!(peel_budget_session_stats(), (12, 3, 1, 1));
        // Second page accumulates.
        note_peels_ran(4);
        assert_eq!(peel_budget_stats(), (4, 0));
        assert_eq!(peel_budget_session_stats(), (16, 3, 2, 1));
        reset_peel_budget_session();
        assert_eq!(peel_budget_session_stats(), (0, 0, 0, 0));
    }

#[test]
fn peel_prefilter_stats_roundtrip() {
    reset_peel_budget_session();
    assert_eq!(peel_prefilter_stats(), 0);
    assert_eq!(peel_prefilter_session_stats(), 0);
    note_peel_prefilter_skip(40);
    assert_eq!(peel_prefilter_stats(), 40);
    assert_eq!(peel_prefilter_session_stats(), 40);
    note_peel_prefilter_skip(5);
    assert_eq!(peel_prefilter_stats(), 5);
    assert_eq!(peel_prefilter_session_stats(), 45);
    reset_peel_budget_stats();
    assert_eq!(peel_prefilter_stats(), 0);
    assert_eq!(peel_prefilter_session_stats(), 45);
    reset_peel_budget_session();
    assert_eq!(peel_prefilter_session_stats(), 0);
}

}
