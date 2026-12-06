//! Scan results surface: live/post-scan summary, preview, error recovery.
use eframe::egui;

use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::{App, WorkspacePage};

impl App {
    pub(in super::super) fn show_scan_page(&mut self, ui: &mut egui::Ui) {
        // v3 #541: pipeline only while scanning in full mode (simple uses live card).
        // Idle full Scan no longer shows finished stage strip wall.
        if !self.ui_simple && self.scanning {
            self.show_pipeline(ui);
            ui.separator();
        }
        // v3 #177: guided recovery when start validation or scan worker fails.
        if self.ui_simple && !self.scanning {
            if let Some(err) = self.last_scan_error.clone() {
                self.show_scan_error_recovery(ui, &err);
                ui.add_space(6.0);
            }
        }
        if let Some(report) = self.report.clone() {
            let simple_nudge =
                self.ui_simple && self.post_scan_nudge && !self.scanning;
            if self.scanning {
                if self.ui_simple {
                    // v3 #175: calm live progress card (no peel noise).
                    self.show_scan_live_progress_simple(ui);
                    ui.add_space(6.0);
                } else {
                    ui.horizontal(|ui| {
                        ui.heading(self.t("扫描状态标题", "Live Scan Status Heading"));
                        ui.spinner();
                    });
                }
            } else if !simple_nudge {
                // Nudge card already titles ① Done · next ②/③ — skip duplicate heading.
                // v3 #553: full result heading path language (parity simple).
                ui.heading(self.t("① 完成状态", "① Done Status"));
            }
            if !simple_nudge {
                ui.separator();
            }
            if self.post_scan_nudge && !self.scanning {
                self.show_post_scan_nudge(ui, &report);
            }
            // Simple + active nudge: one CTA surface only (nudge). Case strip returns after dismiss.
            if !(self.ui_simple && self.post_scan_nudge && !self.scanning) {
                self.show_active_case_context_bar(ui, super::case_context::CaseContextSurface::Scan);
            }
            if self.ui_simple && !self.scanning {
                // When nudge owns the page, hide summary chrome that repeats counts/CTAs (#156).
                if !self.post_scan_nudge {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "{} · {:.1}s · {} {} / {} · {}",
                                widgets::truncate_middle(&report.target, 42),
                                report.duration_secs,
                                report.open_finding_count(),
                                self.t("待处置", "Open Items Count"),
                                report.suspicious_domains.len(),
                                self.severity_display_name(&report.overall_severity),
                            ))
                            .small()
                            .color(colors::TEXT_MUTED),
                        );
                    });
                    // v3 #225: summary details via ··· (one-line strip stays primary chrome).
                    ui.horizontal(|ui| {
                        ui.menu_button("···", |ui| {
                            egui::Grid::new("summary_grid_v2_simple")
                                .num_columns(2)
                                .spacing([16.0, 6.0])
                                .show(ui, |ui| {
                                    ui.label(self.t("目标 URL", "Scan Session Target URL Label"));
                                    ui.label(&report.target);
                                    ui.end_row();
                                    ui.label(self.t("扫描耗时", "Scan Session Duration Label"));
                                    ui.label(format!("{:.1}s", report.duration_secs));
                                    ui.end_row();
                                    ui.label(self.t("发现数", "Scan Findings Count"));
                                    ui.label(format!(
                                        "{} {} · {} {}",
                                        report.open_finding_count(),
                                        self.t("待处置", "Open Items Count"),
                                        report.suspicious_domains.len(),
                                        self.t("总数", "Total Scan Findings Count"),
                                    ));
                                    ui.end_row();
                                    // v3 #580: Max severity label readable (not Max: cipher).
                                    ui.label(self.t("最高严重度状态", "Max Scan Session Finding Severity Status"));
                                    ui.colored_label(
                                        widgets::severity_color(&report.overall_severity),
                                        self.severity_display_name(&report.overall_severity),
                                    );
                                    ui.end_row();
                                });
                        })
                        .response
                                                // v3 #568: content-specific ··· hover.
                        .on_hover_text(self.t("摘要详情", "Scan Session Summary Details Panel"));
                    });
                }
            } else if self.summary_expanded {
                egui::Grid::new("summary_grid_v2")
                                .num_columns(2)
                                .spacing([16.0, 6.0])
                                .show(ui, |ui| {
                                    ui.label(self.t("目标 URL", "Scan Session Target URL Label"));
                                    ui.label(&report.target);
                                    ui.end_row();
                                    ui.label(self.t("扫描耗时", "Scan Session Duration Label"));
                                    ui.label(format!("{:.1}s", report.duration_secs));
                                    ui.end_row();
                                    ui.label(self.t("发现数", "Scan Findings Count"));
                                    // v3 #577: full+simple findings counts readable (not total(o) cipher).
                                    ui.label(format!(
                                        "{} {} · {} {}",
                                        report.open_finding_count(),
                                        self.t("待处置", "Open Items Count"),
                                        report.suspicious_domains.len(),
                                        self.t("总数", "Total Scan Findings Count"),
                                    ));
                                    ui.end_row();
                                    ui.label(self.t("最高严重度状态", "Max Scan Session Finding Severity Status"));
                                    ui.colored_label(
                                        widgets::severity_color(&report.overall_severity),
                                        self.severity_display_name(&report.overall_severity),
                                    );
                                    ui.end_row();
                                    if !self.ui_simple {
                                        if let Some(audit) = &report.policy_audit {
                                            // v3 #577: Policy metrics readable (not p/d/w cipher).
                                            ui.label(self.t("策略摘要", "Scan Session Policy Summary Panel"));
                                            // v3 #591: Policy yes/no daily language (not bare EN yes/no).
                                            // v3 #592: missing profile daily language (not bare custom).
                                            let profile_s = audit
                                                .profile
                                                .as_deref()
                                                .unwrap_or_else(|| self.t("自定义配置", "Custom Scan Profile Option"));
                                            // v3 #593: DNS label i18n (not bare DNS cipher in ZH/EN mix).
                                            ui.label(format!(
                                                "{} {} · {} {} · {} {} · {} {} · {} {} · {} {}",
                                                self.t("扫描配置", "Active Scan Profile Settings Panel"),
                                                profile_s,
                                                self.t("扫描深度", "Scan Session Depth Setting Label"),
                                                audit.max_depth,
                                                self.t("并发线程", "Scan Session Worker Threads Label"),
                                                audit.concurrency,
                                                self.t("DNS 解析状态", "DNS Resolve Enabled Status"),
                                                if audit.enable_dns_resolution {
                                                    self.t("是", "Yes Status")
                                                } else {
                                                    self.t("否", "No Status")
                                                },
                                                self.t("跳转核验状态", "Redirect Verify Enabled Status"),
                                                if audit.verify_external_redirects {
                                                    self.t("是", "Yes Status")
                                                } else {
                                                    self.t("否", "No Status")
                                                },
                                                // v3 #600: Policy Auth label readable (parity #598 Authorization).
                                                self.t("扫描授权状态", "Scan Session Authorization Status"),
                                                if audit.authorization_acknowledged {
                                                    self.t("是", "Yes Status")
                                                } else {
                                                    self.t("否", "No Status")
                                                },
                                            ));
                                            ui.end_row();
                                            // v3 #577: Audit pack metrics readable (not e/h/s/i cipher).
                                            ui.label(self.t("策略审计", "Scan Session Policy Audit Panel"));
                                            let extract_s = super::pack_catalog::pack_paths_summary(
                                                &audit.extract_packs,
                                                2,
                                            );
                                            let heur_s = super::pack_catalog::pack_paths_summary(
                                                &audit.heuristic_packs,
                                                2,
                                            );
                                            // v3 #592: missing integrity daily language (not bare -).
                                            let integ = audit
                                                .heuristic_pack_integrity
                                                .as_deref()
                                                .unwrap_or_else(|| self.t("无", "N/A Status"));
                                            // v3 #591: Audit Signature yes/no readable (not Sig + bool cipher).
                                            ui.label(format!(
                                                "{} {} · {} {} · {} {} · {} {}",
                                                self.t("提取规则包状态", "Extract Detection Packs Status"),
                                                extract_s,
                                                self.t("启发包状态", "Heuristic Pack Status"),
                                                heur_s,
                                                self.t("要求签名", "Require Detection Pack Signature Option"),
                                                if audit.heuristic_pack_require_signature {
                                                    self.t("是", "Yes Status")
                                                } else {
                                                    self.t("否", "No Status")
                                                },
                                                self.t("包完整性状态", "Detection Pack Integrity Status"),
                                                integ
                                            ));
                                            ui.end_row();
                                        }
                                        if let Some(disc) = &report.discovery {
                                            // v3 #577/#590: Discovery metrics fully readable (not sm/loc/seed cipher).
                                            ui.label(self.t("发现指标", "Scan Discovery Metrics Summary Panel"));
                                            // v3 #593: Discovery metric words fully readable (not locs/seeded/offsite/render).
                                            ui.label(format!(
                                                "{} {} · {} {} · {} {}/{} · {} {} · {} {} · {} {} · {} {} · {} {} · {} {}/{}",
                                                self.t("发现质量", "Scan Discovery Quality Score Value Label"),
                                                disc.seed_quality_score(),
                                                self.t("robots 抓取状态", "Robots Rules Fetched Status"),
                                                if disc.robots_fetched { self.t("是", "Yes Status") } else { self.t("否", "No Status") },
                                                self.t("允许/禁止状态", "Robots Allow/Deny Rules Status"),
                                                disc.robots_allow_rules,
                                                disc.robots_disallow_rules,
                                                self.t("站点地图", "Sitemaps Fetched Count"),
                                                disc.sitemaps_fetched,
                                                self.t("地图位置", "Sitemap Locations Seen Count"),
                                                disc.sitemap_locs_seen,
                                                self.t("已入队", "Sitemap URLs Enqueued Count"),
                                                disc.sitemap_urls_enqueued,
                                                self.t("robots 拦截", "Robots Blocked URLs Count"),
                                                disc.sitemap_urls_blocked_robots,
                                                self.t("站外 URL", "Off-Site Sitemap URLs Count"),
                                                disc.sitemap_urls_offsite,
                                                self.t("渲染成功", "Pages Render Succeeded Count"),
                                                disc.pages_render_succeeded,
                                                disc.pages_render_attempted
                                            ));
                                            ui.end_row();
                                        }
                                    }
                                });
            }
            ui.add_space(4.0);
            // Compact list preview (full triage on Findings; simple nudge owns primary CTAs).
            if !(self.ui_simple && self.post_scan_nudge && !self.scanning) {
                ui.separator();
            }
            if report.suspicious_domains.is_empty() {
                // Simple nudge already says clean — avoid a second green banner.
                if !(self.ui_simple && self.post_scan_nudge) {
                    // v3 #280: quiet success chrome (nudge/Home own the next CTA).
                    // v3 #578: empty findings EN readable (not bare 0).
                    ui.label(
                        egui::RichText::new(self.t(
                            "无可疑域名状态",
                            "No Suspicious Domains Yet Status",
                        ))
                        .small()
                        .color(colors::SUCCESS),
                    );
                }
            } else if self.ui_simple {
                // Preview is optional under active nudge (primary path is ② Open Findings).
                let open_n = report.open_finding_count();
                let preview_title = if self.post_scan_nudge {
                    self.t("发现预览", "Scan Findings Preview Panel")
                } else {
                    self.t(
                        "发现预览 · ②",
                            "Findings Preview · ② Findings",
                    )
                };
                egui::CollapsingHeader::new(preview_title)
                .default_open(!self.post_scan_nudge && open_n > 0 && open_n <= 5)
                .show(ui, |ui| {
                    let preview_limit = 5usize;
                    for (idx, result) in report
                        .suspicious_domains
                        .iter()
                        .enumerate()
                        .take(preview_limit)
                    {
                        let selected = self.selected_result == Some(idx);
                        let row = format!(
                            "[{}] {} · {}",
                            self.status_display_name(&result.status),
                            result.domain,
                            self.severity_display_name(&result.severity),
                        );
                        if ui.selectable_label(selected, row).clicked() {
                            self.selected_result = Some(idx);
                            self.page = WorkspacePage::Findings;
                        }
                    }
                    if report.suspicious_domains.len() > preview_limit {
                        ui.label(
                            egui::RichText::new(self.t(
                                "… · ②",
                                "… · ② Findings",
                            ))
                            .small()
                            .color(colors::TEXT_MUTED),
                        );
                    }
                });
            } else {
                // v3 #231: full preview is optional capped list (not unbounded SOC wall).
                let open_n = report.open_finding_count();
                let preview_title = self.t(
                    "预览 · ②",
                    "Preview · ② Findings",
                );
                egui::CollapsingHeader::new(preview_title)
                    .default_open(open_n > 0 && open_n <= 8)
                    .show(ui, |ui| {
                        let preview_limit = 8usize;
                        for (idx, result) in report
                            .suspicious_domains
                            .iter()
                            .enumerate()
                            .take(preview_limit)
                        {
                            let selected = self.selected_result == Some(idx);
                            let row = format!(
                                "[{}] {} | {} | {}",
                                self.status_display_name(&result.status),
                                result.domain,
                                self.severity_display_name(&result.severity),
                                self.threat_type_display_name(&result.threat_type)
                            );
                            if ui.selectable_label(selected, row).clicked() {
                                self.selected_result = Some(idx);
                                self.page = WorkspacePage::Findings;
                            }
                        }
                        if report.suspicious_domains.len() > preview_limit {
                            ui.label(
                                egui::RichText::new(self.t(
                                    "… · ②",
                                    "… · ② Findings",
                                ))
                                .small()
                                .color(colors::TEXT_MUTED),
                            );
                        }
                        ui.horizontal(|ui| {
                            if ui
                                .button(
                                    egui::RichText::new(
                                        self.t("② 发现", "② Findings"),
                                    )
                                    .strong(),
                                )
                                .clicked()
                            {
                                self.page = WorkspacePage::Findings;
                            }
                        });
                    });
            }
        } else if self.scanning {
            if self.ui_simple {
                self.show_scan_live_progress_simple(ui);
            } else {
                ui.horizontal(|ui| {
                    ui.label(self.t("准备扫描运行时状态…", "Preparing Scan Session Runtime Status…"));
                    ui.spinner();
                });
            }
        } else {
            ui.add_space(24.0);
            if self.ui_simple {
                // v3 #280/#374/#401: empty Scan shows full ① path recipe.
                widgets::empty_state(
                    ui,
                    self.t("先 ①", "Start ①"),
                    &[
                        self.t(
                            "① 授权 → URL → 扫描",
                            "① authorize → URL → Scan",
                        ),
                    ],
                    None,
                );
            } else {
                // v3 #530: full empty Ready points to ① path (not ② triage).
                // Primary CTA is decorative path reinforcement; Scan controls above own action.
                widgets::empty_state(
                    ui,
                    self.t("先 ①", "Start ①"),
                    &[
                        self.t(
                            "① 授权 → URL → 扫描",
                            "① authorize → URL → Scan",
                        ),
                    ],
                    None,
                );
                // v3 #530: recovery under ··· (Findings/monitor not competing with ①).
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.menu_button("···", |ui| {
                        if ui.button(self.t("② 发现", "② Findings")).clicked() {
                            self.page = WorkspacePage::Findings;
                            ui.close_menu();
                        }
                        if ui
                            .button(
                                self.t(
                                    "监控设置",
                            "Monitor Job Settings Panel",
                                ),
                            )
                            .on_hover_text(self.t(
                                "授权 · 监控",
                            "Authorize · Monitor",
                            ))
                            .clicked()
                        {
                            self.page = WorkspacePage::Settings;
                            ui.close_menu();
                        }
                        if ui.button(self.t("历史", "History Cases")).clicked() {
                            self.refresh_case_summaries();
                            self.page = WorkspacePage::History;
                            ui.close_menu();
                        }
                    })
                    .response
                                        // v3 #568: content-specific ··· hover.
                    .on_hover_text(self.t("历史", "History Cases Path"));
                });
            }
        }
    }

    /// v3 #177: calm recovery card after validation / worker failure (guided simple).
    pub(in super::super) fn show_scan_error_recovery(&mut self, ui: &mut egui::Ui, err: &str) {
        let short = if err.chars().count() > 160 {
            format!("{}…", err.chars().take(160).collect::<String>())
        } else {
            err.to_string()
        };
        // v3 #239: failure recovery stays default-open; foldable after reading the error.
        egui::CollapsingHeader::new(self.t(
            "① 扫描失败",
            "① Scan Failed Status",
        ))
        .default_open(true)
        .show(ui, |ui| {
                // v3 #204/#213/#272: only Retry is primary first; error detail muted after.
                // v3 #538: Retry primary; hover restates authorize recipe path.
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(
                            egui::RichText::new(self.t("重试扫描", "Retry Failed Scan Session Action"))
                                .strong()
                                .size(15.0),
                        )
                        .on_hover_text(self.t(
                            "① 授权 → URL → 扫描 · 重试",
                            "① authorize → URL → Scan · Retry",
                        ))
                        .clicked()
                    {
                        self.last_scan_error = None;
                        if !self.authorization_acknowledged {
                            self.scan_focus_auth = true;
                        } else if self.url.trim().is_empty() {
                            self.scan_focus_url = true;
                        } else {
                            self.start_scan();
                        }
                    }
                });
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(short)
                        .small()
                        .color(colors::ERROR),
                );
                // v3 #538: edit auth/URL/dismiss via ··· (no nested help fold).
                ui.horizontal(|ui| {
                    ui.menu_button("···", |ui| {
                        if ui
                            .button(self.t("改授权", "Edit Scan Session Authorization Action"))
                            .on_hover_text(self.t(
                                "我已获得授权扫描",
                                "I am authorized to scan",
                            ))
                            .clicked()
                        {
                            self.last_scan_error = None;
                            self.authorization_acknowledged = false;
                            self.scan_focus_auth = true;
                            ui.close_menu();
                        }
                        if ui.button(self.t("改 URL", "Edit Scan Session Target URL Action")).clicked() {
                            self.last_scan_error = None;
                            self.scan_focus_url = true;
                            ui.close_menu();
                        }
                        if ui.button(self.t("关闭提示", "Dismiss Scan Session Error Action")).clicked() {
                            self.last_scan_error = None;
                            ui.close_menu();
                        }
                    })
                    .response
                                        // v3 #568: content-specific ··· hover.
                    .on_hover_text(self.t("改授权 · URL · 关闭", "Edit Auth · URL · Dismiss Error Action"));
                });
        });
    }
}
