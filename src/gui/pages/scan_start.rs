//! Scan service launch worker (CLI scan parity).
use std::sync::{
    atomic::AtomicBool,
    Arc,
};
use std::time::Instant;

use super::super::super::widgets;
use super::super::{App, Language, ScanUpdate, WorkspacePage};
use crate::allowlist;
use crate::model::*;
use crate::service::{ScanEvent, ScanRequest, ScanService};

impl App {
    pub(in super::super) fn start_scan(&mut self) {
        if !self.authorization_acknowledged {
            // v3 #596: auth gate readable (not bare Auth cipher).
            let msg = self
                .t(
                    "需要先完成授权",
                    "Start ① Path · Authorize First",
                )
                .to_string();
            self.last_scan_error = Some(msg.clone());
            self.set_status(super::super::super::theme::StatusLevel::Warning, msg.clone());
            self.add_log(msg);
            self.scan_focus_auth = true;
            return;
        }
        let urls: Vec<String> = self
            .url
            .split(['\n', ',', ' ', '\t'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| {
                if s.starts_with("http://") || s.starts_with("https://") {
                    s.to_string()
                } else {
                    format!("https://{}", s)
                }
            })
            .collect();

        if urls.is_empty() {
            // v3 #596: empty URL gate readable (not bare URL cipher).
            let msg = self
                .t(
                    "需要目标 URL 状态",
                    "Scan Target URL Required Status",
                )
                .to_string();
            self.last_scan_error = Some(msg.clone());
            self.set_status(super::super::super::theme::StatusLevel::Warning, msg.clone());
            self.add_log(msg);
            self.scan_focus_url = true;
            return;
        }
        if let Some((url, err)) = urls
            .iter()
            .find_map(|url| url::Url::parse(url).err().map(|err| (url, err)))
        {
            // v3 #596: invalid URL daily language (not Bad{} cipher).
            let msg = format!(
                "{} {} ({})",
                self.t("无效 URL 状态", "Invalid Scan Target URL Status"),
                url,
                err
            );
            self.last_scan_error = Some(msg.clone());
            self.set_status(super::super::super::theme::StatusLevel::Warning, msg.clone());
            self.add_log(msg);
            self.scan_focus_url = true;
            return;
        }

        crate::resource::reset_peel_budget_session();
        self.scanning = true;
        self.last_scan_error = None;
        self.post_scan_nudge = false;
        // v3 #173: secondary tools unlock as soon as a scan is running.
        self.maybe_note_guided_unlock();
        self.scan_stop_requested = false;
        self.pages_scanned = 0;
        self.links_found = 0;
        self.suspicious_count = 0;
        self.selected_result = None;
        self.findings_first_tip_shown = false;
        self.post_export_handoff = false;
        self.last_export_error = None;
        self.report = None;
        self.pipeline_stage = ScanStage::Queued;
        self.current_scan_url.clear();
        self.current_scan_full_url.clear();
        self.last_scan_request_url.clear();
        self.last_scan_queue_len = 0;
        self.scan_elapsed_base_secs = 0.0;
        self.scan_elapsed_started_at = Some(Instant::now());
        self.page = WorkspacePage::Scan;
        self.status_message = self.t("正在启动扫描状态…", "Starting Scan Session Status…").to_string();

        let cancel_flag = Arc::new(AtomicBool::new(false));
        self.scan_cancel_flag = Some(cancel_flag.clone());

        let mut config = self.profile.build_config();
        // GUI advanced controls override profile (parity with CLI flags).
        config.crawler.max_depth = self.depth;
        config.crawler.max_pages = self.max_pages;
        config.crawler.concurrency = self.concurrency;
        config.crawler.timeout = self.timeout;
        config.crawler.retries = self.retries;
        config.crawler.request_delay_ms = self.request_delay_ms;
        config.crawler.state_db = self.resume_scan.then(widgets::default_state_db_path);
        config.crawler.resume = self.resume_scan;
        if self.render_js {
            config.crawler.render_js = true;
        }
        config.crawler.render_timeout = self.render_timeout;
        config.crawler.query_policy = self.query_policy.clone();
        config.detect.enable_dns_resolution = self.enable_dns_resolution;
        config.detect.dns_timeout = self.dns_timeout;
        config.detect.max_dns_lookups = self.max_dns_lookups;
        config.detect.verify_external_redirects = self.verify_external_redirects;
        config.detect.block_private_redirects = self.block_private_redirects;
        config.detect.external_verify_timeout = self.external_verify_timeout;
        config.detect.max_external_verifications = self.max_external_verifications;
        config.detect.allowlist_file = if self.allowlist_path.trim().is_empty() {
            let path = allowlist::default_allowlist_path();
            std::path::Path::new(&path).exists().then_some(path)
        } else {
            Some(self.allowlist_path.trim().to_string())
        };
        // CLI/GUI parity: declarative extract-pack paths (comma/newline/semicolon separated).
        let packs: Vec<String> = self
            .extract_pack_paths
            .split([',', '\n', '\r', ';'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();
        if !packs.is_empty() {
            config.crawler.extract_packs = packs;
        }
        // CLI/GUI parity: heuristic master + named modules.
        config.detect.set_heuristic_master(self.enable_heuristic);
        if !self.heuristic_modules.trim().is_empty() {
            let (ok, _) = crate::detector::heuristics::HeuristicModules::parse_module_list(
                &self.heuristic_modules,
            );
            config.detect.set_heuristic_enabled_modules(ok);
        }
        if !self.disable_heuristic_modules.trim().is_empty() {
            let (ok, _) = crate::detector::heuristics::HeuristicModules::parse_module_list(
                &self.disable_heuristic_modules,
            );
            config.detect.set_heuristic_disabled_modules(ok);
        }
        let hpacks: Vec<String> = self
            .heuristic_pack_paths
            .split([',', '\n', '\r', ';'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();
        if !hpacks.is_empty() {
            config.detect.heuristic_packs = hpacks;
        }
        let hkey = self.heuristic_pack_signing_key_path.trim();
        if !hkey.is_empty() {
            config.detect.heuristic_pack_signing_key = Some(hkey.to_string());
        }
        config.detect.heuristic_pack_require_signature = self.heuristic_pack_require_signature;

        let tx = self.tx.clone();
        let language = self.language;
        let baseline_compare_path = self.baseline_compare_path.trim().to_string();
        let authorization_acknowledged = self.authorization_acknowledged;
        let baseline_save_path = self.baseline_save_path.trim().to_string();
        let profile = self.profile;

        // v3 #596: scan-start log readable (not profile·label·n cipher).
        let profile_label = match language {
            Language::Zh => profile.label_zh(),
            Language::En => profile.label_en(),
        };
        self.add_log(match language {
            Language::Zh => format!(
                "开始扫描会话 · 配置 {} · {} 个 URL",
                profile_label,
                urls.len()
            ),
            Language::En => format!(
                "Scan Session Started Status · Profile {} · {} Target URLs",
                profile_label,
                urls.len()
            ),
        });

        std::thread::spawn(move || {
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    // v3 #596: runtime failure readable (not truncated Runtime cipher).
                    let prefix = match language {
                        Language::Zh => "运行时启动未成功",
                        Language::En => "Scan Session Runtime Start Failed Status",
                    };
                    let _ = tx.send(ScanUpdate::Error(format!("{}: {}", prefix, e)));
                    return;
                }
            };

            let (event_tx, mut event_rx) = tokio::sync::mpsc::unbounded_channel::<ScanEvent>();
            let bridge_tx = tx.clone();
            std::thread::spawn(move || {
                while let Some(event) = event_rx.blocking_recv() {
                    match event {
                        ScanEvent::Log(msg) => {
                            let _ = bridge_tx.send(ScanUpdate::Log(msg));
                        }
                        ScanEvent::Stage(stage) => {
                            let _ = bridge_tx.send(ScanUpdate::Stage(stage));
                        }
                        ScanEvent::Progress(progress) => {
                            let _ = bridge_tx.send(ScanUpdate::Progress(progress));
                        }
                        ScanEvent::Finished(report) => {
                            let _ = bridge_tx.send(ScanUpdate::Finished(report));
                        }
                        ScanEvent::Error(err) => {
                            let _ = bridge_tx.send(ScanUpdate::Error(err));
                        }
                    }
                }
            });

            let request = ScanRequest {
                targets: urls,
                config,
                profile: Some(profile),
                baseline_compare: if baseline_compare_path.is_empty() {
                    None
                } else {
                    Some(baseline_compare_path)
                },
                baseline_save: if baseline_save_path.is_empty() {
                    None
                } else {
                    Some(baseline_save_path)
                },
                cancel_flag: Some(cancel_flag),
                authorization_acknowledged: authorization_acknowledged,
            };

            match rt.block_on(ScanService::run(request, Some(event_tx))) {
                Ok(_report) => {
                    // Finished event already emitted by service.
                }
                Err(e) => {
                    let prefix = match language {
                        Language::Zh => "扫描失败",
                        Language::En => "Scan Session Run Failed Status",
                    };
                    let _ = tx.send(ScanUpdate::Error(format!("{}: {}", prefix, e)));
                }
            }
        });
    }
}
