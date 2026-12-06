//! Settings advanced cards under More (Safety / Profile / API / Monitor).
//! Split from settings.rs for file-size hygiene (WARN gate).
use eframe::egui;

use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::{App, Language, WorkspacePage};
use crate::profile::ProfileKind;

impl App {
    pub(in super::super) fn show_settings_safety_card(&mut self, ui: &mut egui::Ui) {
        // v3 #245: Safety nested under More starts collapsed (expand when needed).
        // v3 #406: Safety card title readable under More.
        egui::CollapsingHeader::new(self.t("跳转安全", "Redirect Safety Settings Panel"))
            .default_open(false)
            .show(ui, |ui| {
                let private_label = self.t(
                    "阻止私网跳转",
                    "Block Private Redirects Option",
                );
                ui.checkbox(&mut self.block_private_redirects, private_label)
                    // v3 #528: safety tip on checkbox hover (no Tips fold wall).
                    .on_hover_text(if self.ui_simple {
                        self.t(
                            "默认阻止私网跳转",
                            "Block Private Redirects Option",
                        )
                    } else {
                        self.t(
                            "阻止跟随私网/内网提示",
                            "Skip Private Targets Hint",
                        )
                    });
                // v3 #528: checkbox hover owns safety education (no Tips fold).
            });
    }

    pub(in super::super) fn show_settings_profile_card(&mut self, ui: &mut egui::Ui) {
        // v3 #262: current profile + Change… lead; notes nested optional (parity Safety #261).
        // v3 #406: Profile card title readable under More.
        egui::CollapsingHeader::new(self.t("扫描配置", "Scan Profile Settings Panel"))
            .default_open(false)
            .show(ui, |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                // v3 #213: simple shows current profile + fold chooser (less SOC wall).
                if self.ui_simple {
                    let cur = if matches!(self.language, Language::Zh) {
                        format!(
                            "{} · {}",
                            self.t("当前配置", "Active Scan Profile Settings Panel"),
                            self.profile.label_zh()
                        )
                    } else {
                        format!(
                            "{} · {}",
                            self.t("当前配置", "Active Scan Profile Settings Panel"),
                            self.profile.label_en()
                        )
                    };
                    ui.label(
                        egui::RichText::new(cur)
                            .strong()
                            .color(colors::TEXT),
                    );
                    // v3 #213/#222: profile switcher via ··· (current label stays inline).
                    let mut pick: Option<ProfileKind> = None;
                    ui.menu_button(self.t("切换配置…", "Change Active Scan Session Profile Menu…"), |ui| {
                        for profile in ProfileKind::all() {
                            let profile = *profile;
                            if matches!(profile, ProfileKind::Custom) {
                                continue;
                            }
                            let label = if matches!(self.language, Language::Zh) {
                                format!("{} ({})", profile.label_zh(), profile.as_str())
                            } else {
                                format!("{} ({})", profile.label_en(), profile.as_str())
                            };
                            if ui
                                .selectable_label(self.profile == profile, label)
                                .on_hover_text(if matches!(self.language, Language::Zh) {
                                    profile.description_zh()
                                } else {
                                    profile.description_en()
                                })
                                .clicked()
                            {
                                pick = Some(profile);
                                ui.close_menu();
                            }
                        }
                    })
                    .response
                    .on_hover_text(self.t("切换配置", "Change Active Scan Session Profile Menu"));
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
                    }
                } else {
                    // v3 #230: full console current profile + Change… (parity simple #222).
                    let cur = if matches!(self.language, Language::Zh) {
                        format!(
                            "{} · {}",
                            self.t("当前配置", "Active Scan Profile Settings Panel"),
                            self.profile.label_zh()
                        )
                    } else {
                        format!(
                            "{} · {}",
                            self.t("当前配置", "Active Scan Profile Settings Panel"),
                            self.profile.label_en()
                        )
                    };
                    ui.label(
                        egui::RichText::new(cur)
                            .strong()
                            .color(colors::TEXT),
                    );
                    let mut pick: Option<ProfileKind> = None;
                    ui.menu_button(self.t("切换配置…", "Change Active Scan Session Profile Menu…"), |ui| {
                        for profile in ProfileKind::all() {
                            let profile = *profile;
                            if matches!(profile, ProfileKind::Custom) {
                                continue;
                            }
                            let label = if matches!(self.language, Language::Zh) {
                                format!("{} ({})", profile.label_zh(), profile.as_str())
                            } else {
                                format!("{} ({})", profile.label_en(), profile.as_str())
                            };
                            if ui
                                .selectable_label(self.profile == profile, label)
                                .on_hover_text(if matches!(self.language, Language::Zh) {
                                    profile.description_zh()
                                } else {
                                    profile.description_en()
                                })
                                .clicked()
                            {
                                pick = Some(profile);
                                ui.close_menu();
                            }
                        }
                    })
                    .response
                    // v3 #528: profile tip on Change hover (no Tips fold wall).
                    .on_hover_text(self.t(
                        "配置档=深度/页数 · 快速即可提示",
                        "Profile = Depth/Pages · Quick OK Hint",
                    ));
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
                    }
                }
                // v3 #528: Change hover owns profile education (no Tips fold).
                // v3 #561: full profile CLI under ··· (not labeled CLI peer).
                if !self.ui_simple {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.menu_button("···", |ui| {
                            ui.label(
                                egui::RichText::new(self.t("命令行示例", "CLI Operator Path Examples Panel"))
                                    .small()
                                    .color(colors::TEXT_MUTED),
                            );
                            ui.monospace(
                                "blacklink-scanner scan https://example.com --profile incident",
                            );
                            ui.monospace("blacklink-scanner profile list");
                            ui.monospace("batch targets.txt --profile quick");
                            ui.monospace("data verify --require-signature");
                            ui.monospace(
                                "scan URL --allow-private-redirects  # lab",
                            );
                        })
                        .response
                        .on_hover_text(self.t("命令行示例 · 可选", "CLI Operator Examples · Optional Panel"));
                    });
                }
            },
        );
    }

    pub(in super::super) fn show_settings_local_api_card(&mut self, ui: &mut egui::Ui) {
        // v3 #262: bind/token/Start lead; education nested optional (parity Safety #261).
        egui::CollapsingHeader::new(self.t("本机 API", "Local API Server Panel"))
            .default_open(false)
            .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(self.t("API 地址", "Local API Server Address Label"));
                ui.add_sized(
                    [220.0, 22.0],
                    egui::TextEdit::singleline(&mut self.api_bind).hint_text("127.0.0.1:8787"),
                );
            });
            ui.horizontal(|ui| {
                ui.label(self.t("API 令牌", "Local API Server Token Label"));
                ui.add_sized(
                    [280.0, 22.0],
                    egui::TextEdit::singleline(&mut self.api_token)
                        .password(true)
                        .hint_text("API_TOKEN"),
                );
            });
            ui.horizontal(|ui| {
                let start_label = if self.api_server_running {
                    self.t("API 运行中状态…", "Local API Server Running Status…")
                } else {
                    self.t("启动 API", "Start Local API Server Action")
                };
                // v3 #212/#231: Start is sole strong (simple+full); probe/help under ···.
                if ui
                    .add_enabled(
                        !self.api_server_running,
                        egui::Button::new(
                            egui::RichText::new(start_label).strong().size(15.0),
                        ),
                    )
                    // v3 #545: Start hover owns loopback + optional (no Tips fold; not daily ①).
                    .on_hover_text(self.t(
                        "仅 loopback · 可选 · 非日常提示",
                        "Loopback Only · Optional · Not Daily Path Hint",
                    ))
                    .clicked()
                {
                    self.start_local_api_server();
                }
            });
            // v3 #545: probe/help under ···; Start remains sole strong.
            ui.horizontal(|ui| {
                ui.menu_button("···", |ui| {
                    if ui
                        .button(self.t("API 健康", "Local API Server Health Probe Action"))
                        .on_hover_text(self.t(
                            "探测 loopback 健康",
                            "Probe Loopback Health Action",
                        ))
                        .clicked()
                    {
                        self.probe_local_api_health();
                        ui.close_menu();
                    }
                    // v3 #560: Start/API health hover own education (no peer ! under ···).
                })
                .response
                .on_hover_text(self.t(
                    "健康 · 可选 API",
                    "Health · Optional API Heading",
                ));
            });
            if !self.api_server_message.is_empty() {
                ui.label(
                    egui::RichText::new(&self.api_server_message).color(colors::TEXT_MUTED),
                );
            }
            // v3 #528: Start hover owns loopback education (no Tips fold).
        });
    }

    pub(in super::super) fn show_settings_monitor_card(&mut self, ui: &mut egui::Ui) {
        // v3 #262: auth pill + URL/Add lead; path notes nested optional (parity Safety #261).
        // v3 #310: quieter monitor card title under More settings.
        // v3 #406: Monitor card title readable under More.
        egui::CollapsingHeader::new(self.t("定时监控", "Scheduled Monitor Jobs Panel"))
            .default_open(false)
            .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let auth_on = self.authorization_acknowledged;
                widgets::status_pill(
                    ui,
                    if auth_on {
                        self.t("已授权状态", "Scan Session Authorized Status")
                    } else {
                        // v3 #589: unauthorized full word (parity monitor #588).
                        self.t("未授权状态", "Scan Session Not Authorized Status")
                    },
                    if auth_on {
                        colors::SUCCESS
                    } else {
                        colors::SEV_HIGH
                    },
                );
                // v3 #549: Auth CTA sole peer when needed; Scan/History under one ··· below.
                if !auth_on {
                    if ui
                        .button(
                            // v3 #598: monitor auth label readable.
                            egui::RichText::new(self.t("扫描授权状态", "Scan Session Authorization Status"))
                                .strong()
                                .size(if self.ui_simple { 15.0 } else { 14.0 }),
                        )
                        // v3 #540: Auth CTA hover owns authorize recipe path.
                        .on_hover_text(self.t(
                            "① 授权 → URL → 扫描",
                            "① authorize → URL → Scan",
                        ))
                        .clicked()
                    {
                        self.page = WorkspacePage::Scan;
                        self.scan_focus_auth = true;
                    }
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                // v3 #598: monitor target URL label readable (not bare URL as only chrome).
                ui.label(self.t("目标 URL", "Scheduled Monitor Target URL Label"));
                let mon_hint = self.t("目标 URL", "Scheduled Monitor Target URL Label");
                ui.add_sized(
                    [320.0, 22.0],
                    egui::TextEdit::singleline(&mut self.monitor_url).hint_text(mon_hint),
                );
            });
            ui.horizontal(|ui| {
                ui.label(self.t("间隔(分钟)", "Scheduled Monitor Interval (Minutes) Label"));
                ui.add(egui::DragValue::new(&mut self.monitor_interval_mins).range(1..=10080));
                // v3 #215: Add job is the monitor primary (size 15 in simple).
                let add = ui.button(
                    if self.ui_simple {
                        egui::RichText::new(self.t("添加监控", "Add Scheduled Monitor Job Action"))
                            .strong()
                            .size(15.0)
                    } else {
                        egui::RichText::new(self.t("添加监控", "Add Scheduled Monitor Job Action")).strong()
                    },
                );
                let add = if !self.authorization_acknowledged {
                    add.on_hover_text(self.t(
                        "添加监控 · 先 ①",
                        "Add Monitor · Start ① Path",
                    ))
                } else {
                    // v3 #544: authorized Add tip is job action (not Start ①).
                    add.on_hover_text(self.t(
                        "添加周期扫描任务提示",
                        "Add Recurring Scan Job Hint",
                    ))
                };
                if add.clicked() {
                    self.add_monitor_job_from_ui();
                }
            });
            // v3 #549: one ··· for History/Scan secondary + refresh/tick/CLI (Add sole strong).
            ui.horizontal(|ui| {
                ui.menu_button("···", |ui| {
                    if ui
                        .button(self.t("历史", "History Cases Path"))
                        .on_hover_text(self.t(
                            "历史交接 · ③",
                            "History Handoff · ③ Export Path",
                        ))
                        .clicked()
                    {
                        self.refresh_case_summaries();
                        self.page = WorkspacePage::History;
                        ui.close_menu();
                    }
                    if self.authorization_acknowledged
                        && ui
                            .button(self.t("① 扫描", "① Scan"))
                            .clicked()
                    {
                        self.page = WorkspacePage::Scan;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(self.t("刷新任务", "Refresh Scheduled Monitor Jobs Action")).clicked() {
                        self.refresh_monitor_jobs();
                        ui.close_menu();
                    }
                    if ui.button(self.t("立即检查", "Run Scheduled Monitor Check Action")).clicked() {
                        self.run_monitor_tick_from_ui();
                        ui.close_menu();
                    }
                    if !self.ui_simple {
                        ui.separator();
                        // v3 #584: monitor CLI map readable (not bare EN wire).
                        ui.label(
                            egui::RichText::new(self.t(
                                "监控 添加 · 检查 · 案件导出",
                                "Monitor Add · Tick · Case Export Path",
                            ))
                                .small()
                                .color(colors::TEXT_MUTED),
                        );
                    }
                })
                .response
                .on_hover_text(self.t(
                    "交接 · 刷新提示",
                    "Handoff · Refresh Hint",
                ));
            });
            if !self.monitor_status_text.is_empty() {
                ui.separator();
                for line in self.monitor_status_text.lines() {
                    ui.label(egui::RichText::new(line).small().color(colors::TEXT_MUTED));
                }
            }
        });
    }
}
