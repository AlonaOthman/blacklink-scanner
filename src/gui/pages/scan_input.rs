//! Scan input panel: guided simple cold path + full-console profile tools.
use eframe::egui;
use std::sync::atomic::Ordering;

use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::{App, Language};
use crate::profile::ProfileKind;

impl App {
    pub(in super::super) fn show_scan_input_panel(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("input_panel").show(ctx, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            if !self.ui_simple {
            widgets::fixed_toolbar_row(ui, |ui| {
                ui.label(self.t("扫描配置", "Active Scan Profile Settings Panel"));
                for profile in ProfileKind::all() {
                    let profile = *profile;
                    if matches!(profile, ProfileKind::Custom) {
                        continue;
                    }
                    let label = if matches!(self.language, Language::Zh) {
                        profile.label_zh()
                    } else {
                        profile.label_en()
                    };
                    if ui.selectable_label(self.profile == profile, label).clicked() {
                        self.profile = profile;
                        let cfg = profile.build_config();
                        self.depth = cfg.crawler.max_depth;
                        self.max_pages = cfg.crawler.max_pages;
                        self.concurrency = cfg.crawler.concurrency;
                        self.timeout = cfg.crawler.timeout;
                        self.render_js = cfg.crawler.render_js;
                        self.enable_dns_resolution = cfg.detect.enable_dns_resolution;
                        self.verify_external_redirects = cfg.detect.verify_external_redirects;
                        self.block_private_redirects = cfg.detect.block_private_redirects;
                        self.enable_heuristic = cfg.detect.enable_heuristic;
                        let eff = cfg.detect.heuristic_modules_effective();
                        self.heuristic_modules = if eff.enabled.is_empty() {
                            String::new()
                        } else {
                            eff.enabled.join(",")
                        };
                        self.disable_heuristic_modules = if eff.disabled.is_empty() {
                            String::new()
                        } else {
                            eff.disabled.join(",")
                        };
                    }
                }
            });
            }
            if !self.ui_simple {
                self.show_pipeline(ui);
            }

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                widgets::page_header(
                    ui,
                    self.t("新扫描", "Start New Scan Session Action"),
                    Some(if self.ui_simple {
                        // v3 #533: header matches cold status/chrome short next-action language.
                        self.t(
                            "先 ①",
                            "Start ①",
                        )
                    } else if self.scanning {
                        // v3 #550: full phase-short subtitle (recipe on F1 / auth hover).
                        self.t(
                            "① 扫描会话状态中…",
                            "① Scanning Session Status…",
                        )
                    } else if self.report.is_none() {
                        self.t(
                            "先 ①",
                            "Start ①",
                        )
                    } else if self
                        .report
                        .as_ref()
                        .map(|r| r.open_finding_count() > 0)
                        .unwrap_or(false)
                    {
                        self.t(
                            "可回 ②",
                            "Back to ② Findings",
                        )
                    } else {
                        self.t(
                            "可回 ③",
                            "Back to ③",
                        )
                    }),
                );
                if !self.ui_simple {
                    // v3 #549: Rule tools fold (not bare More); Update strong; packs under ···.
                    egui::CollapsingHeader::new(self.t("规则工具", "Detection Rule Tools Menu"))
                        .default_open(false)
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                let update_label = if self.updating_rules {
                                    self.t("规则更新状态中…", "Updating Detection Rule Pack Status…")
                                } else {
                                    self.t("更新规则", "Update Detection Rules Action")
                                };
                                if ui
                                    .add_enabled(
                                        !self.updating_rules,
                                        egui::Button::new(
                                            egui::RichText::new(update_label).strong(),
                                        ),
                                    )
                                    .clicked()
                                {
                                    self.start_rule_update();
                                }
                                ui.menu_button("···", |ui| {
                                    if ui
                                        .button(self.t("规则包", "Detection Rule Packs List Menu"))
                                        .clicked()
                                    {
                                        self.package_window_open = true;
                                        self.package_message.clear();
                                        ui.close_menu();
                                    }
                                    if ui.button(self.t("自定义规则", "Custom Detection Rules Panel")).clicked() {
                                        self.custom_rules_open = true;
                                        self.custom_message.clear();
                                        ui.close_menu();
                                    }
                                    if ui.button(self.t("打开白名单", "Open Host Allowlist Panel")).clicked() {
                                        self.allowlist_window_open = true;
                                        self.allowlist_message.clear();
                                        ui.close_menu();
                                    }
                                    if ui.button(self.t("English", "中文")).clicked() {
                                        self.language = match self.language {
                                            Language::Zh => Language::En,
                                            Language::En => Language::Zh,
                                        };
                                        ui.close_menu();
                                    }
                                })
                                .response
                                .on_hover_text(self.t("规则 · 语言", "Detection Rules · Language Menu"));
                            });
                        });
                }
            });

            // Authorization -> target -> start (primary scan path; tab order top-down).
            // v3 #173: visual 1→2→3 step rail for guided simple cold start.
            // v3 #182: cold-start single-step focus — only the active step is prominent.
            // v3 #192: pure cold first-open has no More chrome (auth → URL → Scan only).
            let cold_simple = self.ui_simple
                && !self.scanning
                && self.report.is_none()
                && !self.post_scan_nudge
                && self.last_scan_error.is_none();
            let simple_step = if !self.authorization_acknowledged {
                1u8
            } else if self.url.trim().is_empty() {
                2
            } else {
                3
            };
            // v3 #503: cold first-open skips the 1→2→3 rail — section title is the step.
            // After first work (not cold_simple), keep a compact rail for re-entry orientation.
            if self.ui_simple && !self.scanning && !cold_simple {
                let step = simple_step;
                let muted = colors::TEXT_MUTED;
                let active = colors::ACCENT;
                let done = colors::SUCCESS;
                ui.horizontal_wrapped(|ui| {
                    // v3 #599: cold step strip readable (Authorize / Target / Scan).
                    for (n, label_zh, label_en) in [
                        (1u8, "1 授权", "1 Authorize"),
                        (2, "2 目标", "2 Target"),
                        (3, "3 扫描", "3 Scan"),
                    ] {
                        let color = if n < step {
                            done
                        } else if n == step {
                            active
                        } else {
                            muted
                        };
                        let label = self.t(label_zh, label_en);
                        // v3 #212: only the current step is strong.
                        let rt = if n == step {
                            egui::RichText::new(label).small().strong().color(color)
                        } else {
                            egui::RichText::new(label).small().color(color)
                        };
                        ui.label(rt);
                        if n < 3 {
                            ui.label(egui::RichText::new("→").small().color(muted));
                        }
                    }
                });
                ui.add_space(4.0);
            }
            // v3 #598: step/section titles daily language (not bare Auth cipher).
            let section_title = if cold_simple {
                match simple_step {
                    1 => self.t("1 · 授权", "1 · Authorize Scan Path"),
                    2 => self.t("2 · 目标", "2 · Target URL Path"),
                    _ => self.t("3 · 扫描", "3 · Scan Path"),
                }
            } else if self.ui_simple {
                self.t("① 扫描", "① Scan")
            } else {
                self.t("扫描授权状态", "Scan Session Authorization Status")
            };
            widgets::section_card(ui, section_title, |ui| {
                // v3 #269: primary auth/URL/Scan controls first; education notes after.

                // --- Step 1: authorization ---
                let show_auth_full = !cold_simple || simple_step == 1;
                if show_auth_full {
                    // v3 #534: simple shows full legal phrase (not past-tense "Authorized").
                    let auth_label = if self.ui_simple {
                        self.t(
                            "1 · 我已获得授权扫描",
                            "1 · I am authorized to scan",
                        )
                    } else {
                        self.t(
                            "我已获得授权扫描",
                            "I am authorized to scan",
                        )
                    };
                    let need_auth_focus = self.ui_simple
                        && self.scan_focus_auth
                        && !self.authorization_acknowledged
                        && !self.scanning;
                    let was_auth = self.authorization_acknowledged;
                    let auth_resp = ui.checkbox(&mut self.authorization_acknowledged, auth_label);
                    if self.ui_simple && !was_auth && self.authorization_acknowledged {
                        // v3 #173: after auth, move keyboard focus to URL paste.
                        self.scan_focus_url = true;
                    }
                    if need_auth_focus {
                        auth_resp.request_focus();
                        // Pulse once; clear so we don't steal focus every frame.
                        self.scan_focus_auth = false;
                    }
                    if self.ui_simple && !self.authorization_acknowledged && !self.scanning {
                        // Soft highlight so first-time users see where to click.
                        let rect = auth_resp.rect.expand(3.0);
                        ui.painter().rect_stroke(
                            rect,
                            egui::Rounding::same(4.0),
                            egui::Stroke::new(1.5_f32, colors::ACCENT),
                        );
                    }
                    if !self.authorization_acknowledged {
                        auth_resp.on_hover_text(self.t(
                            "先勾选：我已获得授权扫描",
                            "First: I am authorized to scan",
                        ));
                    }
                } else if self.authorization_acknowledged {
                    // Compact done row; click to reopen full checkbox if needed.
                    // v3 #215: authorized state is quiet; Change under More.
                    ui.horizontal_wrapped(|ui| {
                        // v3 #598: authorized chip readable (not bare Auth).
                        ui.label(
                            egui::RichText::new(self.t("✓ 已授权", "✓ Scan Session Authorized Status"))
                                .small()
                                .color(colors::SUCCESS),
                        );
                        if self.ui_simple {
                            // v3 #215/#222: Change auth via ··· (quiet ✓ authorized row).
                            ui.menu_button("···", |ui| {
                                if ui
                                    .button(self.t("更改授权", "Change Scan Session Authorization Action"))
                                    .on_hover_text(self.t(
                                        "重新确认授权",
                                        "Reconfirm Scan Authorization Action",
                                    ))
                                    .clicked()
                                {
                                    self.authorization_acknowledged = false;
                                    self.scan_focus_auth = true;
                                    ui.close_menu();
                                }
                            })
                            .response
                            .on_hover_text(self.t("扫描授权状态", "Scan Session Authorization Status"));
                        } else if ui
                            .small_button(self.t("更改授权", "Change Scan Session Authorization Action"))
                            .on_hover_text(self.t(
                                "重新确认授权",
                                "Reconfirm Scan Authorization Action",
                            ))
                            .clicked()
                        {
                            self.authorization_acknowledged = false;
                            self.scan_focus_auth = true;
                        }
                    });
                }
                ui.add_space(4.0);

                // --- Steps 2–3: URL + Scan (hidden on cold step 1) ---
                let show_url_scan = !cold_simple || simple_step >= 2;
                if show_url_scan {
                    ui.horizontal(|ui| {
                        ui.label(if self.ui_simple {
                            self.t("2 · 目标 URL:", "2 · Target URL Path:")
                        } else {
                            self.t("URL", "Target URL Label")
                        });
                        let url_hint = self.t(
                            "https://example.com",
                            "https://example.com",
                        );
                        let url_h = if cold_simple && simple_step == 2 {
                            72.0
                        } else {
                            60.0
                        };
                        let url_resp = ui.add_sized(
                            [ui.available_width() - 110.0, url_h],
                            egui::TextEdit::multiline(&mut self.url).hint_text(url_hint),
                        );
                        if self.ui_simple
                            && self.scan_focus_url
                            && self.authorization_acknowledged
                            && !self.scanning
                        {
                            url_resp.request_focus();
                            self.scan_focus_url = false;
                        }
                        if self.ui_simple
                            && self.authorization_acknowledged
                            && self.url.trim().is_empty()
                            && !self.scanning
                        {
                            let rect = url_resp.rect.expand(3.0);
                            ui.painter().rect_stroke(
                                rect,
                                egui::Rounding::same(4.0),
                                egui::Stroke::new(1.5_f32, colors::ACCENT),
                            );
                        }

                        let label = if self.scanning {
                            self.t("停止扫描", "Stop Active Scan Session Action")
                        } else if self.ui_simple {
                            self.t("3 · 扫描", "3 · Scan Path")
                        } else {
                            self.t("开始扫描", "Start Scan Session Action")
                        };
                        let can_start = self.scanning || self.authorization_acknowledged;
                        let scan_btn = ui.add_enabled(
                            can_start,
                            if self.ui_simple && !self.scanning {
                                egui::Button::new(
                                    egui::RichText::new(label).strong().size(15.0),
                                )
                            } else {
                                egui::Button::new(label)
                            },
                        );
                        if scan_btn.clicked() {
                            if self.scanning {
                                if let Some(flag) = &self.scan_cancel_flag {
                                    flag.store(true, Ordering::Relaxed);
                                }
                                self.scan_stop_requested = true;
                                self.status_message =
                                    self.live_scan_status_message(self.live_elapsed_secs());
                                self.add_log(
                                    self.t(
                                        "已请求停止；等待运行时状态…",
                                        "Stopping Scan Session Runtime Status…",
                                    )
                                    .to_string(),
                                );
                            } else {
                                self.start_scan();
                            }
                        }
                        if !self.authorization_acknowledged && !self.scanning {
                            // v3 #534: disabled Scan hover restates legal phrase tip.
                            scan_btn.on_hover_text(self.t(
                                "先勾选：我已获得授权扫描",
                                "First: I am authorized to scan",
                            ));
                        } else if cold_simple
                            && simple_step == 2
                            && self.url.trim().is_empty()
                            && !self.scanning
                        {
                            scan_btn.on_hover_text(self.t(
                                "先粘贴 URL 提示",
                                "Paste URL First Hint",
                            ));
                        }
                    });
                } else {
                    // v3 #534: cold step 1 is auth-only (no muted "paste URL" wall).
                }
                // v3 #529/#534: Scan section + hover own Auth·URL·Scan map (no Tips fold wall).
            });



            // v3 #182/#192: pure cold first-open never shows More — step 3 is Scan only.
            // After first scan/error/nudge (cold_simple=false), optional depth/packs return under fold.
            let show_more_simple = self.ui_simple && !cold_simple;
            if show_more_simple {
                ui.add_space(4.0);
                // v3 #308: quieter more-options chrome after first scan.
                egui::CollapsingHeader::new(self.t(
                    "更多选项",
                    "More Options Panel",
                ))
                .default_open(false)
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(self.t(
                            "扫描配置",
                            "Scan Profile Heading",
                        ))
                        .small()
                        .color(colors::TEXT_MUTED),
                    );
                    ui.add_space(4.0);
                    // v3 #216: current profile only; switcher under fold (less SOC wall).
                    let cur = if matches!(self.language, Language::Zh) {
                        format!("{} · {}", self.t("扫描配置", "Active Scan Profile Settings Panel"), self.profile.label_zh())
                    } else {
                        format!("{} · {}", self.t("扫描配置", "Active Scan Profile Settings Panel"), self.profile.label_en())
                    };
                    ui.label(
                        egui::RichText::new(cur)
                            .small()
                            .color(colors::TEXT),
                    );
                    // v3 #216/#224: profile switcher via Change… menu (current label stays inline).
                    let mut pick: Option<ProfileKind> = None;
                    ui.menu_button(self.t("切换配置…", "Change Scan Profile Menu…"), |ui| {
                        for profile in ProfileKind::all() {
                            let profile = *profile;
                            if matches!(profile, ProfileKind::Custom) {
                                continue;
                            }
                            let label = if matches!(self.language, Language::Zh) {
                                profile.label_zh()
                            } else {
                                profile.label_en()
                            };
                            if ui.selectable_label(self.profile == profile, label).clicked() {
                                pick = Some(profile);
                                ui.close_menu();
                            }
                        }
                    })
                    .response
                    .on_hover_text(self.t("扫描配置", "Active Scan Profile Settings Panel"));
                    if let Some(profile) = pick {
                        self.profile = profile;
                        let cfg = profile.build_config();
                        self.depth = cfg.crawler.max_depth;
                        self.max_pages = cfg.crawler.max_pages;
                        self.concurrency = cfg.crawler.concurrency;
                        self.timeout = cfg.crawler.timeout;
                        self.render_js = cfg.crawler.render_js;
                        self.enable_dns_resolution = cfg.detect.enable_dns_resolution;
                        self.verify_external_redirects = cfg.detect.verify_external_redirects;
                        self.block_private_redirects = cfg.detect.block_private_redirects;
                        self.enable_heuristic = cfg.detect.enable_heuristic;
                        let eff = cfg.detect.heuristic_modules_effective();
                        self.heuristic_modules = if eff.enabled.is_empty() {
                            String::new()
                        } else {
                            eff.enabled.join(",")
                        };
                        self.disable_heuristic_modules = if eff.disabled.is_empty() {
                            String::new()
                        } else {
                            eff.disabled.join(",")
                        };
                    }
                    ui.add_space(4.0);
                    self.show_scan_secondary_controls_simple(ui);
                });
            } else if !self.ui_simple {
                self.show_scan_secondary_controls(ui);
            }

            ui.add_space(8.0);
        });
    }
}
