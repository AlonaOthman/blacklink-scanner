//! egui `App` state machine (workspace chrome, scan updates, keyboard map).
//!
//! Shell-only: crawl/detect via `ScanService`. Repaint/log caps from `crate::resource`
//! (F1: ~4FPS · ~500ms · ~3s · Simple120/Full400 · free evidence).

use eframe::egui;
use std::sync::{atomic::AtomicBool, mpsc, Arc};
use std::time::Instant;

use crate::case_store::CaseSummary;
use crate::model::*;
use crate::profile::ProfileKind;

#[path = "pages/mod.rs"]
mod pages;
#[path = "api_ops.rs"]
mod api_ops;
#[path = "rules_ops.rs"]
mod rules_ops;
#[path = "windows/mod.rs"]
mod windows;
#[path = "app_shell.rs"]
mod app_shell;
#[path = "app_status.rs"]
mod app_status;
#[path = "app_init.rs"]
mod app_init;
#[path = "app_update.rs"]
mod app_update;

pub fn run() -> anyhow::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([super::widgets::DESIGN_WIDTH, super::widgets::DESIGN_HEIGHT])
            // Fixed layout: window cannot shrink below the design canvas so the
            // full chrome stays visible without reflow/wrap (#169 UX).
            .with_min_inner_size([super::widgets::DESIGN_WIDTH, super::widgets::DESIGN_HEIGHT]),
        ..Default::default()
    };

    eframe::run_native(
        "BlackLink Scanner",
        options,
        Box::new(|cc| {
            super::theme::setup_custom_fonts(&cc.egui_ctx);
            super::theme::apply_security_theme(&cc.egui_ctx);
            Ok(Box::new(App::new()))
        }),
    )
    .map_err(|e| anyhow::anyhow!("G{}", e))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Language {
    Zh,
    En,
}

pub(crate) enum ScanUpdate {
    Log(String),
    Stage(ScanStage),
    Progress(CrawlProgress),
    Finished(Box<ScanReport>),
    Error(String),
    RuleUpdateFinished {
        automatic: bool,
        success: usize,
        sources_updated: Vec<String>,
        errors: Vec<String>,
    },
    RuleUpdateError {
        automatic: bool,
        error: String,
    },
    /// Local API / monitor background UI status (never block egui thread).
    ApiStatus {
        running: Option<bool>,
        message: String,
    },
    MonitorStatus(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WorkspacePage {
    Dashboard,
    Scan,
    Findings,
    Inventory,
    Intel,
    History,
    Settings,
}

pub(crate) struct App {
    language: Language,
    page: WorkspacePage,
    profile: ProfileKind,
    pipeline_stage: ScanStage,
    finding_status_filter: Option<FindingStatus>,
    finding_hidden_only: bool,
    finding_injection_only: bool,
    finding_source_tag: String,
    finding_min_severity: Option<Severity>,
    finding_search: String,
    inventory_search: String,
    inventory_suspicious_only: bool,
    inventory_checked: std::collections::BTreeSet<String>,
    intel_tab: u8,
    case_summaries: Vec<CaseSummary>,
    /// History list: show only monitor-origin cases (note=monitor:<job_id>).
    history_monitor_origin_only: bool,
    active_case_id: Option<String>,
    case_note_draft: String,
    /// Path for case pack export/import (CLI case export-pack / import-pack parity).
    case_pack_path: String,
    compare_left_id: String,
    compare_right_id: String,
    compare_result_text: String,
    url: String,
    depth: usize,
    max_pages: usize,
    concurrency: usize,
    timeout: u64,
    retries: usize,
    request_delay_ms: u64,
    resume_scan: bool,
    render_js: bool,
    render_timeout: u64,
    enable_dns_resolution: bool,
    dns_timeout: u64,
    max_dns_lookups: usize,
    verify_external_redirects: bool,
    block_private_redirects: bool,
    ui_compact: bool,
    /// Guided simple mode: progressive disclosure for first-time users (default on).
    ui_simple: bool,
    /// First-run welcome wizard (modal once until dismissed).
    welcome_open: bool,
    /// User has completed/dismissed welcome (persisted in gui-prefs.json).
    welcome_seen: bool,
    /// One-shot: focus authorization checkbox when entering Scan (guided simple).
    scan_focus_auth: bool,
    /// One-shot: focus target URL after authorization (guided simple #173).
    scan_focus_url: bool,
    /// Session: already showed "more tools unlocked" tip after first work.
    guided_unlock_tip_shown: bool,
    /// Guided simple: after scan with open items, open Findings automatically.
    post_scan_jump_findings: bool,
    /// Session: first Findings tip already shown in guided simple.
    findings_first_tip_shown: bool,
    /// Last successful export path (session; shown in simple handoff UI).
    last_export_path: Option<String>,
    /// Show post-export next CTA on Findings when simple + open=0.
    post_export_handoff: bool,
    /// Last export error (session; guided simple retry CTA on Findings).
    last_export_error: Option<String>,
    /// Last scan failure (session; guided simple recovery card on Scan).
    last_scan_error: Option<String>,
    /// Show right log side panel (analyst progressive disclosure; L toggles).
    /// Panel presence is user-controlled only — never auto-reflowed by window size.
    show_log_panel: bool,
    /// When true, enlarge UI uniformly if window > design canvas (fixed layout zoom).
    design_zoom_enabled: bool,
    /// Semantic level for status bar feedback (enterprise UX).
    status_level: super::theme::StatusLevel,
    external_verify_timeout: u64,
    max_external_verifications: usize,
    baseline_compare_path: String,
    baseline_save_path: String,
    allowlist_path: String,
    /// Declarative extract-pack JSON paths (comma or newline separated; CLI --extract-pack parity).
    extract_pack_paths: String,
    /// Master heuristic switch (CLI --no-heuristic parity).
    enable_heuristic: bool,
    /// Comma-separated heuristic module allow-list (empty = all). CLI --heuristic-modules parity.
    heuristic_modules: String,
    /// Comma-separated heuristic module deny-list. CLI --disable-heuristic-modules parity.
    disable_heuristic_modules: String,
    /// Declarative heuristic-pack paths (CLI --heuristic-pack parity).
    heuristic_pack_paths: String,
    /// HMAC key file for heuristic-packs (CLI --heuristic-pack-signing-key).
    heuristic_pack_signing_key_path: String,
    /// Require signed heuristic-packs (CLI --require-heuristic-pack-signature).
    heuristic_pack_require_signature: bool,
    /// Local API bind (CLI api --bind parity).
    api_bind: String,
    /// Local API token (CLI api --token / BLACKLINK_API_TOKEN).
    api_token: String,
    /// Background API server running flag for UI.
    api_server_running: bool,
    api_server_message: String,
    /// Status-bar API health micro-posture: None=unknown/off, Some(true)=OK, Some(false)=fail.
    api_bar_ok: Option<bool>,
    /// Short status-bar label (e.g. API:ok / API:-- / API:err).
    api_bar_label: String,
    /// Hover detail for status-bar API chip (last probe summary).
    api_bar_detail: String,
    /// Last successful schedule of a background health probe for the bar.
    api_bar_refreshed_at: Option<Instant>,
    /// True while a bar health probe thread is in flight (avoid pile-up).
    api_bar_probe_inflight: bool,
    /// Monitor job target URL draft (CLI monitor add parity).
    monitor_url: String,
    /// Monitor interval minutes draft.
    monitor_interval_mins: u64,
    /// Last monitor action message.
    monitor_status_text: String,
    /// Cached monitor job count for status bar (refreshed periodically).
    monitor_bar_total: usize,
    /// Cached active monitor jobs for status bar.
    monitor_bar_active: usize,
    /// Cached unauthorized monitor jobs for status bar.
    monitor_bar_unauth: usize,
    /// Last time monitor bar counters were refreshed from SQLite.
    monitor_bar_refreshed_at: Option<Instant>,
    query_policy: String,
    authorization_acknowledged: bool,
    scanning: bool,
    /// Show post-scan next-step banner on Scan result (simple mode).
    post_scan_nudge: bool,
    status_message: String,
    current_scan_url: String,
    current_scan_full_url: String,
    last_scan_request_url: String,
    last_scan_queue_len: usize,
    scan_elapsed_base_secs: f64,
    scan_elapsed_started_at: Option<Instant>,
    scan_stop_requested: bool,
    summary_expanded: bool,
    advanced_settings_expanded: bool,
    pages_scanned: usize,
    links_found: usize,
    suspicious_count: usize,
    report: Option<ScanReport>,
    selected_result: Option<usize>,
    /// Expand full evidence timeline in Findings detail (default preview steps).
    findings_timeline_expanded: bool,
    /// Multi-select set for bulk triage (finding indices).
    finding_checked: std::collections::BTreeSet<usize>,
    /// Pending clipboard text for filtered IOC export (flushed next frame).
    last_iocs_clipboard: Option<String>,
    logs: Vec<String>,
    tx: mpsc::Sender<ScanUpdate>,
    rx: mpsc::Receiver<ScanUpdate>,
    updating_rules: bool,
    scan_cancel_flag: Option<Arc<AtomicBool>>,

    custom_rules_open: bool,
    custom_domain: String,
    custom_threat_type: String,
    custom_severity: String,
    custom_description: String,
    custom_confidence: f32,
    custom_selected: Option<String>,
    custom_message: String,

    allowlist_window_open: bool,
    allowlist_value: String,
    allowlist_mode: String,
    allowlist_reason: String,
    allowlist_owner: String,
    allowlist_expires: String,
    allowlist_selected: Option<String>,
    allowlist_message: String,

    package_window_open: bool,
    package_import_path: String,
    package_export_path: String,
    package_signing_key_path: String,
    package_require_signature: bool,
    enterprise_source_config_path: String,
    package_message: String,

    help_window_open: bool,
    help_title: String,
    help_body: String,
    help_anchor_pos: Option<egui::Pos2>,
}

impl App {
    pub(super) fn t(&self, zh: &'static str, en: &'static str) -> &'static str {
        match self.language {
            Language::Zh => zh,
            Language::En => en,
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(text) = self.last_iocs_clipboard.take() {
            ctx.copy_text(text);
            self.add_log(
                self.t(
                    "IOC",
                    "IOC",
                )
                .to_string(),
            );
        }
        super::theme::apply_density(ctx, self.ui_compact);
        self.drain_and_apply_updates();
        self.tick_live_scan_and_schedule_repaint(ctx);
        self.show_custom_rules_window(ctx);
        self.show_allowlist_window(ctx);
        self.show_package_window(ctx);
        self.show_help_window(ctx);
        self.show_welcome_wizard(ctx);

        self.handle_global_shortcuts(ctx);
        self.draw_workspace_chrome(ctx);
    }
}
