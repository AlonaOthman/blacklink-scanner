//! Intel center page (threat package + Detection-as-Data packs + custom/allow).
use eframe::egui;

use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::{App, WorkspacePage};
use crate::detector::blacklist::BlacklistStore;

impl App {
    pub(in super::super) fn show_intel_page(&mut self, ui: &mut egui::Ui) {
        // v3 #187: cold optional Intel — one skip CTA before rule-library chrome.
        let cold_optional = self.ui_simple && self.report.is_none() && !self.scanning;
        widgets::page_header(
            ui,
            if self.ui_simple {
                self.t("规则包", "Detection Rule Packs Panel")
            } else {
                self.t("情报中心", "Threat Intel Center Panel")
            },
            // v3 #407: Rules/Intel subtitle explains optional path + unlock.
            // v3 #552: Intel/Rules subtitle phase-short (not daily ①②③ wall).
            Some(if cold_optional || (self.report.is_none() && !self.scanning) {
                self.t(
                    "先 ①",
                    "Start ①",
                )
            } else {
                self.t(
                    "可选 · 可回 ① 路径",
                    "Optional · Back to ① Path",
                )
            }),
        );
        // v3 #160/#168: optional page — thin skip strip (full + simple).
        // v3 #187/#208: cold open — no strip (card owns the only strong ①).
        // v3 #504: cold optional drops the "Not daily" strip entirely (less chrome before ① card).
        if !cold_optional {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(self.t("非日常面板", "Optional Operator Tools Panel"))
                        .small()
                        .color(colors::TEXT_MUTED),
                );
                // v3 #214: one strong skip CTA; ②/Packs under More in simple mode.
                if ui
                    .button(
                        egui::RichText::new(self.t("① 扫描", "① Scan"))
                            .strong()
                            .size(if self.ui_simple { 15.0 } else { 14.0 }),
                    )
                    // v3 #539: warm Intel skip ① hover owns authorize recipe.
                    .on_hover_text(self.t(
                        "① 授权 → URL → 扫描",
                        "① authorize → URL → Scan",
                    ))
                    .clicked()
                {
                    self.page = WorkspacePage::Scan;
                    if !self.authorization_acknowledged {
                        self.scan_focus_auth = true;
                    }
                }
                // v3 #214/#232: ②/Packs via ··· for simple+full (① skip remains sole strong).
                ui.menu_button("···", |ui| {
                    if ui.button(self.t("② 发现", "② Findings")).clicked() {
                        self.page = WorkspacePage::Findings;
                        ui.close_menu();
                    }
                    if ui.button(self.t("规则包", "Detection Rule Packs Panel")).clicked() {
                        self.intel_tab = 4;
                        ui.close_menu();
                    }
                })
                .response
                                // v3 #568: content-specific ··· hover.
                .on_hover_text(self.t("规则包", "Detection Rule Packs Panel"));
            });
            ui.add_space(6.0);
        }

        if cold_optional {
            // v3 #509: pure cold optional Intel is CTA-only (no help fold / tools / KPI wall).
            widgets::section_card(
                ui,
                self.t("① 扫描", "① Scan Path"),
                |ui| {
                    // v3 #254/#271/#277/#509: ① sole strong; tip on hover.
                    if ui
                        .button(
                            egui::RichText::new(self.t("① 扫描", "① Scan"))
                                .strong()
                                .size(15.0),
                        )
                        // v3 #539: cold Intel ① CTA hover owns authorize recipe.
                        .on_hover_text(self.t(
                            "① 授权 → URL → 扫描",
                            "① authorize → URL → Scan",
                        ))
                        .clicked()
                    {
                        self.page = WorkspacePage::Scan;
                        if !self.authorization_acknowledged {
                            self.scan_focus_auth = true;
                        }
                    }
                },
            );
            return;
        }

        let store = BlacklistStore::load_local().unwrap_or_default();
        let status = store.status();
        let stale_label = if status.is_stale {
                    // v3 #379/#383/#384: quieter intel residual.
            self.t("已过期状态", "Threat Intel Out of Date Status")
        } else {
            self.t("较新状态", "Threat Intel Up to Date Status")
        };
        let stale_color = if status.is_stale {
            colors::WARNING
        } else {
            colors::SUCCESS
        };
        let age_color = if status.age_hours >= 72 {
            colors::WARNING
        } else {
            colors::SUCCESS
        };

        if self.ui_simple {
            // Compact posture: only signal chips that change decisions (skip empty cold noise).
            if !cold_optional
                || status.total_entries > 0
                || status.is_stale
                || status.age_hours >= 72
                || !store.custom_entries().is_empty()
            {
                ui.horizontal_wrapped(|ui| {
                    if status.total_entries > 0 {
                        widgets::kpi_tile(
                            ui,
                            self.t("情报条目", "Threat Intel Package Entries Count"),
                            &status.total_entries.to_string(),
                            colors::INFO,
                        );
                    }
                    if status.is_stale || status.age_hours >= 72 {
                        // v3 #509: shorter residual KPI labels (value carries meaning).
                        // v3 #580/#602: intel age KPI readable (not Age h / Stale? cipher).
                        widgets::kpi_tile(
                            ui,
                            self.t("情报包龄(h)", "Threat Intel Package Age (h) Label"),
                            &status.age_hours.to_string(),
                            age_color,
                        );
                        widgets::kpi_tile(
                            ui,
                            self.t("已过期状态", "Threat Intel Out of Date Status"),
                            stale_label,
                            stale_color,
                        );
                    }
                    let custom_n = store.custom_entries().len();
                    if custom_n > 0 {
                        widgets::kpi_tile(
                            ui,
                            self.t("自定义规则", "Custom Detection Rules Panel"),
                            &custom_n.to_string(),
                            colors::ACCENT,
                        );
                    }
                });
                if status.total_entries > 0
                    || status.is_stale
                    || !store.custom_entries().is_empty()
                {
                    ui.add_space(6.0);
                }
            }
        } else {
            // v3 #168: full-console calm — only decision-relevant posture chips.
            ui.horizontal_wrapped(|ui| {
                if status.total_entries > 0 {
                    widgets::kpi_tile(
                        ui,
                        self.t("情报条目", "Threat Intel Package Entries Count"),
                        &status.total_entries.to_string(),
                        colors::INFO,
                    );
                }
                if status.is_stale || status.age_hours >= 72 {
                    widgets::kpi_tile(
                        ui,
                        self.t("情报包龄(h)", "Threat Intel Package Age (h) Label"),
                        &status.age_hours.to_string(),
                        age_color,
                    );
                    widgets::kpi_tile(ui, self.t("已过期状态", "Threat Intel Out of Date Status"), stale_label, stale_color);
                }
                let custom_n = store.custom_entries().len();
                if custom_n > 0 {
                    widgets::kpi_tile(
                        ui,
                        self.t("自定义规则", "Custom Detection Rules Panel"),
                        &custom_n.to_string(),
                        colors::ACCENT,
                    );
                }
            });
            if status.total_entries > 0 || status.is_stale || store.custom_entries().len() > 0 {
                ui.add_space(6.0);
            }
        }

        // v3 #187/#198: guided simple never dumps the full rule console unprompted.
        // Cold: optional advanced. After unlock: still folded until operator expands.
        if self.ui_simple {
            // v3 #309/#509: quieter optional tools fold (warm simple only; cold returns above).
            let tools_label = self.t("规则工具", "Detection Rule Tools Menu");
            egui::CollapsingHeader::new(tools_label)
                .default_open(false)
                .show(ui, |ui| {
                    self.show_intel_tools_body(ui, &status);
                });
        } else {
            self.show_intel_tools_body(ui, &status);
        }
    }

    fn show_intel_tools_body(
        &mut self,
        ui: &mut egui::Ui,
        status: &crate::detector::blacklist::DataStatus,
    ) {
        let tab_overview = self.t("总览", "Dashboard");
        let tab_package = if self.ui_simple {
            self.t("情报包", "Threat Intel Package Panel")
        } else {
            self.t("情报包", "Threat Intel Package Panel")
        };
        let tab_packs = self.t("规则包", "Detection Rule Packs Panel");
        let tab_custom = if self.ui_simple {
            self.t("自定义规则", "Custom Detection Rules Panel")
        } else {
            self.t("自定义规则", "Custom Detection Rules Panel")
        };
        let tab_allow = self.t("白名单", "Host Allowlist Panel");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.intel_tab, 0, tab_overview);
            ui.selectable_value(&mut self.intel_tab, 1, tab_package);
            ui.selectable_value(&mut self.intel_tab, 4, tab_packs);
            ui.selectable_value(&mut self.intel_tab, 2, tab_custom);
            ui.selectable_value(&mut self.intel_tab, 3, tab_allow);
        });
        ui.separator();

        match self.intel_tab {
            1 => {
                // v3 #243: Update rules sole strong; Pop out under ··· in full.
                ui.horizontal(|ui| {
                    if ui
                        .button(
                            egui::RichText::new(self.t("更新规则", "Update Detection Rules Action")).strong(),
                        )
                        .clicked()
                    {
                        self.start_rule_update();
                    }
                    if !self.ui_simple {
                        ui.menu_button("···", |ui| {
                            if ui
                                .button(self.t("威胁情报包", "Threat Intel Package Panel"))
                                .clicked()
                            {
                                self.package_window_open = true;
                                ui.close_menu();
                            }
                        })
                        .response
                                                // v3 #568: content-specific ··· hover.
                        .on_hover_text(self.t("规则包", "Detection Rule Packs Panel"));
                    }
                });
                ui.add_space(4.0);
                self.show_package_panel(ui);
            }
            2 => {
                ui.horizontal(|ui| {
                    if self.ui_simple {
                        ui.label(self.t(
                            "编辑",
                            "Edit",
                        ));
                    } else {
                        ui.label(self.t(
                            "内部",
                            "Internal",
                        ));
                        if ui
                            .button(self.t("威胁情报包", "Threat Intel Package Panel"))
                            .clicked()
                        {
                            self.custom_rules_open = true;
                        }
                    }
                });
                ui.add_space(4.0);
                self.show_custom_rules_panel(ui);
            }
            3 => {
                ui.horizontal(|ui| {
                    if self.ui_simple {
                        ui.label(self.t(
                            "白名单",
                            "Host Allowlist Panel",
                        ));
                    } else {
                        ui.label(self.t(
                            "内部",
                            "Internal",
                        ));
                        if ui
                            .button(self.t("威胁情报包", "Threat Intel Package Panel"))
                            .clicked()
                        {
                            self.allowlist_window_open = true;
                        }
                    }
                });
                ui.add_space(4.0);
                self.show_allowlist_panel(ui);
            }
            4 => {
                self.show_intel_detection_packs_panel(ui);
            }
            _ => {
                self.show_intel_overview(ui, status);
            }
        }
    }

    fn show_intel_overview(
        &mut self,
        ui: &mut egui::Ui,
        status: &crate::detector::blacklist::DataStatus,
    ) {
        // v3 #237/#266: threat health primary first; overview education after threat card.
        // v3 #237: threat health stays primary (default open); packs/ops fold below.
        let threat_title = if self.ui_simple {
            self.t("威胁健康状态", "Threat Intel Health Status")
        } else {
            self.t("威胁健康状态", "Threat Intel Health Status")
        };
        // v3 #562: threat health = Items/age/Update; path/schema/hash under ··· (no dual Package).
        egui::CollapsingHeader::new(threat_title)
            .default_open(true)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "{}: {}",
                        self.t("情报条目", "Threat Intel Package Entries Count"),
                        status.total_entries
                    ));
                    ui.separator();
                    ui.label(format!(
                        "{}: {}h",
                        self.t("数据年龄(小时)", "Threat Intel Data Age (Hours) Label"),
                        status.age_hours
                    ));
                    if status.is_stale {
                        widgets::status_pill(
                            ui,
                            self.t("已过期状态", "Threat Intel Out of Date Status"),
                            colors::WARNING,
                        );
                    } else {
                        widgets::status_pill(ui, self.t("较新状态", "Threat Intel Up to Date Status"), colors::SUCCESS);
                    }
                });
                ui.add_space(4.0);
                // v3 #228/#562: Update sole strong; package/window + forensic path under ···.
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(
                            egui::RichText::new(self.t("更新规则", "Update Detection Rules Action")).strong(),
                        )
                        .on_hover_text(self.t(
                            "刷新威胁情报包",
                            "Refresh Threat Pack Action",
                        ))
                        .clicked()
                    {
                        self.start_rule_update();
                    }
                    ui.menu_button("···", |ui| {
                        if ui
                            .button(self.t("规则包标签", "Detection Packs Tab Panel"))
                            .on_hover_text(self.t(
                                "打开规则包标签",
                                "Open Packs Tab Action",
                            ))
                            .clicked()
                        {
                            self.intel_tab = 1;
                            ui.close_menu();
                        }
                        if !self.ui_simple {
                            if ui
                                .button(self.t("打开包窗口", "Open Threat Package Window Action"))
                                .on_hover_text(self.t(
                                    "验证/导入/导出包",
                                    "Verify / Import / Export Pack Action",
                                ))
                                .clicked()
                            {
                                self.package_window_open = true;
                                ui.close_menu();
                            }
                            ui.separator();
                            ui.label(
                                egui::RichText::new(self.t("路径 · 哈希", "Package Path · Payload Hash Label"))
                                    .small()
                                    .color(colors::TEXT_MUTED),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "{}: {}",
                                    self.t("规则包路径", "Detection Pack Path Label"),
                                    widgets::truncate_middle(
                                        &status.data_file.display().to_string(),
                                        48
                                    )
                                ))
                                .small()
                                .monospace()
                                .color(colors::TEXT_MUTED),
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "Schema: {}",
                                    status.package_schema
                                ))
                                .small()
                                .monospace()
                                .color(colors::TEXT_MUTED),
                            );
                            if let Some(hash) = status.payload_sha256.as_deref() {
                                let short = if hash.len() > 16 {
                                    format!("{}…", &hash[..16])
                                } else {
                                    hash.to_string()
                                };
                                ui.label(
                                    // v3 #580: hash label daily language (not payload_sha256 wire).
                                    egui::RichText::new(format!(
                                        "{}: {short}",
                                        self.t("SHA-256", "SHA-256 Label")
                                    ))
                                        .small()
                                        .monospace()
                                        .color(colors::TEXT_MUTED),
                                );
                            }
                        }
                    })
                    .response
                    .on_hover_text(self.t(
                        "规则包 · 路径",
                        "Packs · Path",
                    ));
                });
                if status.is_stale {
                    ui.colored_label(
                        colors::WARNING,
                        if self.ui_simple {
                            self.t(
                                "规则已过期状态?",
                                "Detection Rules Out of Date Status",
                            )
                        } else {
                            self.t(
                                "情报包已过期状态",
                                "Threat Intel Package Out of Date Status",
                            )
                        },
                    );
                }
                // v3 #529: Update control owns threat refresh (no useless Tips fold).
            });

        ui.add_space(8.0);
        self.show_intel_detection_packs_panel(ui);

        ui.add_space(8.0);
        // v3 #237: custom/allowlist ops secondary (collapsed by default on overview).
        let ops_title = if self.ui_simple {
            self.t("自定义规则", "Custom Detection Rules Panel")
        } else {
            self.t("规则包", "Detection Rule Packs Panel")
        };
        egui::CollapsingHeader::new(ops_title)
            .default_open(false)
            .show(ui, |ui| {
                // v3 #228: Custom rules primary; allowlist + go-scan under ···.
                ui.horizontal_wrapped(|ui| {
                    if ui.button(self.t("自定义规则", "Custom Detection Rules Panel")).clicked() {
                        self.custom_rules_open = true;
                        self.intel_tab = 2;
                    }
                    ui.menu_button("···", |ui| {
                        if ui.button(self.t("打开白名单", "Open Host Allowlist Panel")).clicked() {
                            self.allowlist_window_open = true;
                            self.intel_tab = 3;
                            ui.close_menu();
                        }
                        if !self.ui_simple {
                            if ui
                                .button(self.t("① 扫描", "① Scan"))
                                .on_hover_text(self.t(
                                    "未选时应用 IR 包",
                                    "Apply IR Pack If None Selected Action",
                                ))
                                .clicked()
                            {
                                if self.extract_pack_paths.trim().is_empty()
                                    && self.heuristic_pack_paths.trim().is_empty()
                                {
                                    self.apply_recommended_ir_packs();
                                }
                                self.advanced_settings_expanded = true;
                                self.page = WorkspacePage::Scan;
                                ui.close_menu();
                            }
                        }
                    })
                    .response
                                        // v3 #568: content-specific ··· hover.
                    .on_hover_text(self.t("打开白名单 · ① 路径", "Open Host Allowlist Panel · Start ① Path"));
                });
                // v3 #529: ops ··· / catalog own CLI parity education (no Tips fold).
            });

        // v3 #529: page header owns Intel role; daily path is ①②③ (no trailing Tips fold).



        ui.add_space(8.0);
        // v3 #168/#225: monitor handoff secondary via ··· (simple) or fold (full).
        if self.ui_simple {
            ui.horizontal(|ui| {
                ui.menu_button("···", |ui| {
                    self.show_intel_monitor_handoff(ui);
                })
                .response
                .on_hover_text(self.t("监控交接", "Monitor Job Handoff Panel"));
            });
        } else {
            // v3 #228: full console monitoring handoff under ··· (not a second fold wall).
            ui.horizontal(|ui| {
                ui.menu_button("···", |ui| {
                    self.show_intel_monitor_handoff(ui);
                })
                .response
                .on_hover_text(self.t("监控交接", "Monitor Job Handoff Panel"));
            });
        }
    }

    fn show_intel_monitor_handoff(&mut self, ui: &mut egui::Ui) {
        // v3 #280: monitor handoff stays optional (default closed); CTA first when expanded.
        // v3 #309: quieter monitor handoff title.
        egui::CollapsingHeader::new(self.t("③ 监控交接", "③ Monitor Export Handoff Panel"))
            .default_open(false)
            .show(ui, |ui| {
                // Primary recovery CTA first (simple + full).
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(
                            egui::RichText::new(
                                self.t("添加监控", "Add Monitor Job Action"),
                            )
                            .strong(),
                        )
                        // v3 #525: monitor tip on hover (simple skips Tips fold).
                        .on_hover_text(if self.ui_simple {
                            self.t(
                                "设置中添加监控提示",
                                "Add in Settings Hint",
                            )
                        } else {
                            self.t(
                                "监控需先 ① 提示",
                                "Monitor Needs ① Auth Hint",
                            )
                        })
                        .clicked()
                    {
                        self.page = WorkspacePage::Settings;
                    }
                });
                // Recovery ··· then education notes.
                ui.horizontal(|ui| {
                    ui.menu_button("···", |ui| {
                        if ui
                            .button(self.t("总览", "Dashboard"))
                            .clicked()
                        {
                            self.page = WorkspacePage::Dashboard;
                            ui.close_menu();
                        }
                        if ui.button(self.t("历史案件", "History Cases")).clicked() {
                            self.refresh_case_summaries();
                            self.page = WorkspacePage::History;
                            ui.close_menu();
                        }
                        if !self.ui_simple {
                            ui.separator();
                            ui.label(
                                egui::RichText::new(self.t("帮助说明", "Threat Intel Help Notes Panel"))
                                    .small()
                                    .color(colors::TEXT_MUTED),
                            );
                            ui.monospace("a·t·e");
                        }
                    })
                    .response
                    .on_hover_text(if self.ui_simple {
                        self.t("总览", "Dashboard Path")
                    } else {
                        self.t("总览 · 帮助", "Dashboard · Help Notes Path")
                    });
                });
                // v3 #529: Monitor hover owns tip for simple + full (no Tips fold).
            });
    }

    fn show_intel_detection_packs_panel(&mut self, ui: &mut egui::Ui) {
        // v3 #237: packs panel collapsed by default (optional on daily path).
        // v3 #309: shorter packs title (daily path stays ① Scan).
        egui::CollapsingHeader::new(self.t(
            "规则包",
            "Detection Rule Packs Panel",
        ))
        .default_open(false)
        .show(ui, |ui| {
                // v3 #263: status pills + actions lead; pack education nested optional.
                let extract_on = !self.extract_pack_paths.trim().is_empty();
                let heur_on = !self.heuristic_pack_paths.trim().is_empty();
                ui.horizontal(|ui| {
                    widgets::status_pill(
                        ui,
                        if extract_on {
                            // v3 #590: pack pills enabled/disabled (not on/off cipher).
                                // v3 #590: pack pills enabled/disabled (not on/off cipher).
                            self.t("提取包 · 开状态", "Extract Detection Pack · Enabled Status")
                        } else {
                            self.t("提取包 · 关状态", "Extract Detection Pack · Disabled Status")
                        },
                        if extract_on {
                            colors::SUCCESS
                        } else {
                            colors::TEXT_MUTED
                        },
                    );
                    widgets::status_pill(
                        ui,
                        if heur_on {
                            self.t("启发包 · 开状态", "Heuristic Detection Pack · Enabled Status")
                        } else {
                            self.t("启发包 · 关状态", "Heuristic Detection Pack · Disabled Status")
                        },
                        if heur_on {
                            colors::SUCCESS
                        } else {
                            colors::TEXT_MUTED
                        },
                    );
                    if self.heuristic_pack_require_signature {
                        widgets::status_pill(
                            ui,
                            self.t("要求签名", "Require Detection Pack Signature Option"),
                            colors::WARNING,
                        );
                    }
                });
                // v3 #529: pack_catalog owns pack education for simple + full.

                ui.add_space(6.0);
                if self.ui_simple {
                    self.show_scenario_launch_chips(ui);
                    self.show_pack_catalog_picker(ui, true, true);
                    // v3 #209: packs section — only Go to Scan strong; Findings under More options.
                    ui.horizontal(|ui| {
                        if ui
                            .button(
                                egui::RichText::new(self.t("① 扫描", "① Scan")).strong(),
                            )
                            // v3 #525: scenario/pack tip on ① hover (no Tips fold wall).
                            .on_hover_text(self.t(
                                "场景包可选 · 日常 ①",
                                "Scenarios Optional · Start ① Path",
                            ))
                            .clicked()
                        {
                            self.page = WorkspacePage::Scan;
                        }
                    });
                    // v3 #209/#225: secondary findings + pack paths via ···.
                    ui.horizontal(|ui| {
                        ui.menu_button("···", |ui| {
                            if ui.button(self.t("② 发现", "② Findings")).clicked() {
                                self.page = WorkspacePage::Findings;
                                ui.close_menu();
                            }
                            ui.separator();
                            self.show_intel_pack_path_fields(ui);
                        })
                        .response
                        .on_hover_text(self.t("规则包路径", "Detection Pack Paths List Label"));
                    });
                    // v3 #525: ① hover owns pack/scenario education (no Tips fold).
                    ui.add_space(4.0);
                } else {
                    self.show_intel_pack_path_fields(ui);
                    ui.add_space(4.0);
                    self.show_scenario_launch_chips(ui);
                    self.show_pack_catalog_picker(ui, true, true);
                    // v3 #244: pack secondary helpers under ··· (catalog remains primary surface).
                    ui.horizontal(|ui| {
                        ui.menu_button("···", |ui| {
                            if ui
                                .button(self.t("应用包路径", "Apply Detection Pack Paths Action"))
                                .on_hover_text(self.t(
                                    "跳转总览",
                                    "Jump to Overview Action",
                                ))
                                .clicked()
                            {
                                self.page = WorkspacePage::Dashboard;
                                ui.close_menu();
                            }
                            if ui
                                .button(self.t("SEO 演示", "SEO Demo Detection Scenario Option"))
                                .on_hover_text(self.t(
                                    "SEO 演示包",
                                    "SEO Demo Pack Action",
                                ))
                                .clicked()
                            {
                                self.extract_pack_paths =
                                    "examples/extract-packs/demo-seo-sinks.json".to_string();
                                self.heuristic_pack_paths =
                                    "examples/heuristic-packs/demo-seo-keywords.json".to_string();
                                ui.close_menu();
                            }
                        })
                        .response
                                                // v3 #568: content-specific ··· hover.
                        .on_hover_text(self.t("应用包路径 · 演示包", "Apply Detection Pack Paths · Demo Packs Action"));
                    });
                    // v3 #528: pack_catalog / chips own scenario education (no Tips fold wall).
                }
            });
    }

    fn show_intel_pack_path_fields(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(self.t("规则包", "Detection Rule Packs Panel"));
            ui.add_sized(
                [420.0, 22.0],
                egui::TextEdit::singleline(&mut self.extract_pack_paths).hint_text(
                    "examples/extract-packs/web-compromise-sinks.json",
                ),
            );
        });
        ui.horizontal(|ui| {
            ui.label(self.t("启发式包", "Heuristic Detection Packs Panel"));
            ui.add_sized(
                [420.0, 22.0],
                egui::TextEdit::singleline(&mut self.heuristic_pack_paths).hint_text(
                    "examples/heuristic-packs/ir-url-indicators.json",
                ),
            );
        });
        ui.horizontal(|ui| {
            ui.label(self.t("签名密钥路径", "Detection Pack Signing Key Path Label"));
            ui.add_sized(
                [280.0, 22.0],
                egui::TextEdit::singleline(&mut self.heuristic_pack_signing_key_path)
                    .password(true)
                    .hint_text("C:\\secure\\hpack.key"),
            );
            let req = self.t("要求签名", "Require Detection Pack Signature Option");
            ui.checkbox(&mut self.heuristic_pack_require_signature, req);
        });
    }
}
