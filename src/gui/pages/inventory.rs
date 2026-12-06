//! Inventory page — external host assets (CLI case inventory parity).
use eframe::egui;

use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::{App, WorkspacePage};
use crate::allowlist::{self, Allowlist};
use crate::report;

impl App {
    pub(in super::super) fn show_inventory_page(&mut self, ui: &mut egui::Ui) {
        // v3 #186: cold Hosts empty points only to ① (History secondary after unlock work).
        let cold_empty = self.ui_simple
            && self.report.is_none()
            && self.case_summaries.is_empty()
            && self.active_case_id.is_none()
            && !self.scanning;
        widgets::page_header(
            ui,
            // v3 #407: Hosts title/subtitle readable (not bare H).
            if self.ui_simple {
                self.t("主机清单", "Host Inventory Panel")
            } else {
                self.t("主机清单", "Host Inventory Panel")
            },
            // v3 #552: Hosts subtitle phase-short (recipe on empty body / F1).
            Some(if cold_empty || (self.report.is_none() && !self.scanning) {
                self.t("先 ①", "Start ①")
            } else if self
                .report
                .as_ref()
                .map(|r| r.open_finding_count() > 0)
                .unwrap_or(false)
            {
                self.t("可回 ②", "Back to ② Finding Triage Path")
            } else {
                self.t("加白 · 可选", "Host Allowlist · Optional Action")
            }),
        );

        let Some(report) = self.report.clone() else {
            let go_scan = if self.ui_simple {
                widgets::empty_state(
                    ui,
                    if cold_empty {
                        self.t("暂无主机状态", "No Host Inventory Yet Status · Start ① Path")
                    } else {
                        self.t("尚无主机状态 · 先 ①", "No Host Inventory Yet Status · Start ① Path")
                    },
                    &[
                        if cold_empty {
                            self.t(
                                "① 授权 → URL → 扫描",
                                "① authorize → URL → Scan",
                            )
                        } else {
                            self.t(
                                "先 ①，或打开历史",
                                "Start ① Path or Open History Cases Path",
                            )
                        },
                    ],
                    Some(self.t("① 扫描", "① Scan")),
                )
            } else {
                // v3 #530: full empty shares cold path recipe language.
                widgets::empty_state(
                    ui,
                    self.t("尚无报告状态 · 先 ①", "No Host Inventory Report Yet Status · Start ① Path"),
                    &[
                        self.t(
                            "① 授权 → URL → 扫描",
                            "① authorize → URL → Scan",
                        ),
                    ],
                    Some(self.t("① 扫描", "① Scan")),
                )
            };
            if go_scan {
                self.page = WorkspacePage::Scan;
                // v3 #539: focus auth for simple + full when unauthorized.
                if !self.authorization_acknowledged {
                    self.scan_focus_auth = true;
                }
            }
            // Secondary only when history/cases exist or full console.
            // v3 #203: guided simple folds History under More (not a peer of ①).
            if !cold_empty {
                ui.add_space(8.0);
                if self.ui_simple {
                    if !self.case_summaries.is_empty() {
                        // v3 #203/#222: History via ··· (① empty CTA remains primary).
                        ui.horizontal(|ui| {
                            ui.menu_button("···", |ui| {
                                if ui.button(self.t("历史案件", "History Cases")).clicked() {
                                    self.refresh_case_summaries();
                                    self.page = WorkspacePage::History;
                                    ui.close_menu();
                                }
                            })
                            .response
                            .on_hover_text(self.t("历史案件", "History Cases Path"));
                        });
                    }
                } else {
                    // v3 #229: empty Hosts keeps ① primary; recovery under ··· (parity Findings #228).
                    ui.horizontal(|ui| {
                        ui.menu_button("···", |ui| {
                            if !self.case_summaries.is_empty()
                                && ui.button(self.t("历史案件", "History Cases")).clicked()
                            {
                                self.refresh_case_summaries();
                                self.page = WorkspacePage::History;
                                ui.close_menu();
                            }
                            if ui.button(self.t("② 发现", "② Findings")).clicked() {
                                self.page = WorkspacePage::Findings;
                                ui.close_menu();
                            }
                            if ui
                                .button(self.t("监控设置", "Monitor Job Settings Panel"))
                                .on_hover_text(self.t(
                                    "① 授权",
                                    "Start ① Path · Authorize First",
                                ))
                                .clicked()
                            {
                                self.page = WorkspacePage::Settings;
                                ui.close_menu();
                            }
                            if ui
                                .button(self.t("最近监控状态", "Latest Monitor History Case Link Status"))
                                .on_hover_text(self.t(
                                    "最近监控案件提示",
                                    "Latest Monitor History Case Link Hint",
                                ))
                                .clicked()
                            {
                                self.refresh_case_summaries();
                                if let Some(id) = self.latest_monitor_case_id() {
                                    self.open_case_by_id(&id);
                                    self.page = WorkspacePage::Inventory;
                                } else {
                                    self.add_log(
                                        self.t(
                                            "尚无监控案件状态",
                                            "No Monitor History Case Yet Status",
                                        )
                                        .to_string(),
                                    );
                                }
                                ui.close_menu();
                            }
                        })
                        .response
                                                // v3 #568: content-specific ··· hover.
                        .on_hover_text(self.t("历史 · 发现 · 监控", "History · Findings · Monitor Jobs Menu"));
                    });
                }
            }
            return;
        };

        self.show_active_case_context_bar(
            ui,
            super::case_context::CaseContextSurface::Inventory,
        );

        let inv = report.inventory();

        // v3 #236: posture KPIs collapsed when clean full-console (no open hosts).
        // v3 #311: quieter posture titles; open only when there is open work (or empty scan).
        // v3 #505: shorter posture fold title (warm simple residual).
        let posture_title = if self.ui_simple {
            self.t("主机概览", "Host Inventory Summary Panel")
        } else {
            self.t("主机概览", "Host Inventory Summary Panel")
        };
        let posture_open = inv.open_suspicious_hosts > 0 || inv.external_hosts == 0;
        egui::CollapsingHeader::new(posture_title)
            .default_open(posture_open)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if self.ui_simple {
                        if inv.external_hosts > 0 {
                            widgets::kpi_tile(
                                ui,
                                self.t("主机列表", "Host Inventory List Panel"),
                                &inv.external_hosts.to_string(),
                                colors::ACCENT,
                            );
                        }
                        // Only surface open-host risk when non-zero (calm when clean).
                        if inv.open_suspicious_hosts > 0 {
                            widgets::kpi_tile(
                                ui,
                                self.t("待处置", "Open Items Count"),
                                &inv.open_suspicious_hosts.to_string(),
                                colors::SEV_CRITICAL,
                            );
                        }
                        if inv.external_hosts == 0 && inv.open_suspicious_hosts == 0 {
                            ui.label(
                                egui::RichText::new(self.t(
                                    "尚无外链主机状态",
                                    "No External Hosts Yet Status",
                                ))
                                .small()
                                .color(colors::TEXT_MUTED),
                            );
                        }
                    } else {
                        // v3 #170: full-console calm — decision-relevant chips only.
                        if inv.external_hosts > 0 {
                            widgets::kpi_tile(
                                ui,
                                self.t("主机列表", "Host Inventory List Panel"),
                                &inv.external_hosts.to_string(),
                                colors::ACCENT,
                            );
                        }
                        if inv.open_suspicious_hosts > 0 {
                            widgets::kpi_tile(
                                ui,
                                self.t("待处置", "Open Items Count"),
                                &inv.open_suspicious_hosts.to_string(),
                                colors::SEV_CRITICAL,
                            );
                        } else if inv.suspicious_hosts > 0 {
                            widgets::kpi_tile(
                                ui,
                                self.t("主机列表", "Host Inventory List Panel"),
                                &inv.suspicious_hosts.to_string(),
                                colors::SEV_HIGH,
                            );
                        }
                        if inv.external_hosts == 0 && inv.open_suspicious_hosts == 0 {
                            ui.label(
                                egui::RichText::new(self.t(
                                    "尚无外链主机状态",
                                    "No External Hosts Yet Status",
                                ))
                                .small()
                                .color(colors::TEXT_MUTED),
                            );
                        }
                    }
                });
            });

        ui.add_space(8.0);
        // v3 #162/#170: thin search toolbar for both modes (bulk/export under More).
            ui.horizontal_wrapped(|ui| {
                ui.label(self.t("搜索主机", "Search Host Inventory Query"));
                // v3 #908: host search placeholder residual parity (ZH/EN).
                let host_hint = self.t("主机", "host");
                ui.add(
                    egui::TextEdit::singleline(&mut self.inventory_search)
                        .desired_width(160.0)
                        .hint_text(host_hint),
                );
                let only_label = self.t("仅可疑主机", "Suspicious Hosts Only Filter Action");
                ui.checkbox(&mut self.inventory_suspicious_only, only_label);
                // v3 #213: Clear only when filters are active (less chrome on clean list).
                let filters_on = !self.inventory_search.trim().is_empty()
                    || self.inventory_suspicious_only;
                if filters_on && ui.small_button(self.t("清除筛选", "Clear Host Inventory Filters Action")).clicked() {
                    self.inventory_search.clear();
                    self.inventory_suspicious_only = false;
                }
                // v3 #196/#208: full console keeps toolbar ②; simple relies on per-row ②.
                if !self.ui_simple && inv.open_suspicious_hosts > 0 {
                    ui.separator();
                    if ui
                        .button(
                            egui::RichText::new(self.t("② 发现", "② Findings")).strong(),
                        )
                        // v3 #525: open-host next step on hover.
                        .on_hover_text(self.t(
                            "有待处置主机 · ②",
                            "Hosts with Open Hits · ② Findings",
                        ))
                        .clicked()
                    {
                        self.finding_status_filter =
                            Some(crate::model::FindingStatus::Open);
                        self.page = WorkspacePage::Findings;
                    }
                }
            });

        // v3 #292: host priority tip only after host rows (avoid dual folds).
        // v3 #312: bulk ··· only after host rows exist (no empty-toolbar chrome).

        let q = self.inventory_search.trim().to_ascii_lowercase();
        let rows: Vec<_> = inv
            .hosts
            .iter()
            .filter(|h| {
                if self.inventory_suspicious_only && h.finding_count == 0 {
                    return false;
                }
                if q.is_empty() {
                    return true;
                }
                h.host.to_ascii_lowercase().contains(&q)
                    || h.sample_urls
                        .iter()
                        .any(|u| u.to_ascii_lowercase().contains(&q))
            })
            .cloned()
            .collect();

        ui.add_space(8.0);
        // v3 #236: host list remains the primary inventory surface (default open).
        // v3 #312: quieter list title; empty filter is one short helper + Clear.
        egui::CollapsingHeader::new(format!(
            "{} ({})",
            self.t("主机列表", "Host Inventory List Panel"),
            rows.len()
        ))
        .default_open(true)
        .show(ui, |ui| {
                if rows.is_empty() {
                    // v3 #529: empty-filter tip on Clear hover (simple + full).
                    if ui
                        .button(self.t("清除筛选", "Clear Host Inventory Filters Action"))
                        .on_hover_text(self.t(
                            "无匹配 · 清筛选或 ①",
                            "No Matches · Clear Filters or ① Path",
                        ))
                        .clicked()
                    {
                        self.inventory_search.clear();
                        self.inventory_suspicious_only = false;
                    }
                    return;
                }

                // v3 #170/#266: host rows first; priority tip after list when open work remains.
                let mut jump_fp: Option<String> = None;
                egui::ScrollArea::vertical()
                    .max_height(360.0)
                    .show(ui, |ui| {
                        for host in &rows {
                            let open_risk = host.open_finding_count > 0;
                            let stroke = if open_risk {
                                egui::Stroke::new(1.0_f32, colors::SEV_CRITICAL)
                            } else if host.finding_count > 0 {
                                egui::Stroke::new(1.0_f32, colors::SEV_HIGH)
                            } else {
                                egui::Stroke::new(1.0_f32, colors::BORDER)
                            };
                            egui::Frame::group(ui.style())
                                .fill(colors::BG_ELEVATED)
                                .stroke(stroke)
                                .rounding(egui::Rounding::same(4.0_f32))
                                .inner_margin(egui::Margin::symmetric(8.0_f32, 6.0_f32))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let mut checked =
                                            self.inventory_checked.contains(&host.host);
                                        if ui.checkbox(&mut checked, "").changed() {
                                            if checked {
                                                self.inventory_checked.insert(host.host.clone());
                                            } else {
                                                self.inventory_checked.remove(&host.host);
                                            }
                                        }
                                        if let Some(sev) = &host.max_severity {
                                            // v3 #579: severity pill daily language (not Debug enum).
                                            widgets::status_pill(
                                                ui,
                                                &self.severity_display_name(sev),
                                                widgets::severity_color(sev),
                                            );
                                        } else {
                                            // v3 #593: missing severity daily language (not bare -).
                                            widgets::status_pill(
                                                ui,
                                                self.t("无", "N/A Status"),
                                                colors::TEXT_FAINT,
                                            );
                                        }
                                        ui.label(
                                            egui::RichText::new(&host.host)
                                                .strong()
                                                .color(colors::TEXT),
                                        );
                                        if open_risk {
                                            widgets::status_pill(
                                                ui,
                                                self.t("风险主机", "Open Risk Host Findings Count"),
                                                colors::SEV_CRITICAL,
                                            );
                                        } else if host.finding_count > 0 {
                                            widgets::status_pill(
                                                ui,
                                                self.t("有发现状态", "Host Has Open Findings Flag Status"),
                                                colors::SEV_HIGH,
                                            );
                                        }
                                    });
                                    // v3 #219/#273/#274: host-row ② / ··· first; metrics + samples muted after.
                                    ui.horizontal(|ui| {
                                        if host.finding_count > 0 {
                                            if ui
                                                .button(
                                                    if self.ui_simple {
                                                        // v3 #219: host-row ② matches History open-with-work primary.
                                                        egui::RichText::new(self.t(
                                                            "②",
                                                            "②",
                                                        ))
                                                        .strong()
                                                        .size(15.0)
                                                    } else {
                                                        egui::RichText::new(
                                                            self.t("② 发现", "② Findings"),
                                                        )
                                                        .strong()
                                                    },
                                                )
                                                .clicked()
                                            {
                                                self.finding_search = host.host.clone();
                                                self.page = WorkspacePage::Findings;
                                                if let Some(fp) =
                                                    host.finding_fingerprints.first()
                                                {
                                                    jump_fp = Some(fp.clone());
                                                }
                                            }
                                        }
                                        if self.ui_simple {
                                            // v3 #205/#219: Allow via compact ··· menu (not full-width fold per host).
                                            ui.menu_button("···", |ui| {
                                                if ui.button(self.t("加入白名单", "Add Host to Allowlist Action")).clicked() {
                                                    self.inventory_checked.clear();
                                                    self.inventory_checked
                                                        .insert(host.host.clone());
                                                    self.bulk_allowlist_inventory_hosts();
                                                    ui.close_menu();
                                                }
                                            })
                                            .response
                                                                                        // v3 #568: content-specific ··· hover.
                                            .on_hover_text(self.t("加入白名单", "Add Host to Allowlist Action"));
                                        } else {
                                            // v3 #227: row recovery under ··· (parity with simple #219).
                                            ui.menu_button("···", |ui| {
                                                if ui.button(self.t("加入白名单", "Add Host to Allowlist Action")).clicked()
                                                {
                                                    self.inventory_checked.clear();
                                                    self.inventory_checked
                                                        .insert(host.host.clone());
                                                    self.bulk_allowlist_inventory_hosts();
                                                    ui.close_menu();
                                                }
                                                if let Some(u) = host.sample_urls.first() {
                                                    if ui
                                                        .button(
                                                            self.t("样例 URL", "Sample Host Evidence URL Label"),
                                                        )
                                                        .clicked()
                                                    {
                                                        ui.ctx().copy_text(u.clone());
                                                        self.add_log(
                                                            self.t(
                                                                "已复制样例状态",
                                                                "Copied Sample Host Evidence URL Status",
                                                            )
                                                            .to_string(),
                                                        );
                                                        ui.close_menu();
                                                    }
                                                }
                                            })
                                            .response
                                                                                        // v3 #568: content-specific ··· hover.
                                            .on_hover_text(self.t("白名单 · 样例", "Host Allowlist · Sample URLs Panel"));
                                        }
                                    });
                                    let sample_n = if self.ui_simple { 1usize } else { 3usize };
                                    for u in host.sample_urls.iter().take(sample_n) {
                                        ui.label(
                                            egui::RichText::new(widgets::truncate_middle(u, 72))
                                                .monospace()
                                                .small()
                                                .color(colors::TEXT_FAINT),
                                        );
                                    }
                                    if self.ui_simple {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{} {} · {} {} · {} {}",
                                                host.url_count,
                                                self.t("外链数", "External Host Links Count"),
                                                host.finding_count,
                                                self.t("条发现", "Host Finding Count"),
                                                host.open_finding_count,
                                                self.t("待处置", "Open Items Count"),
                                            ))
                                            .small()
                                            .color(colors::TEXT_MUTED),
                                        );
                                    } else {
                                        // v3 #564: full metrics readable (not u/f/o cipher).
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{} {} · {} {} · {} {}",
                                                host.url_count,
                                                self.t("外链数", "External Host Links Count"),
                                                host.finding_count,
                                                self.t("条发现", "Host Finding Count"),
                                                host.open_finding_count,
                                                self.t("待处置", "Open Items Count"),
                                            ))
                                            .small()
                                            .color(colors::TEXT_MUTED),
                                        );
                                    }
                                });
                            ui.add_space(4.0);
                        }
                    });

                // v3 #529: ② Findings hover owns open-host education (no Tips fold).


                if let Some(fp) = jump_fp {
                    if let Some(report) = &self.report {
                        if let Some((idx, _)) = report
                            .suspicious_domains
                            .iter()
                            .enumerate()
                            .find(|(_, f)| f.fingerprint == fp || f.domain == fp)
                        {
                            self.selected_result = Some(idx);
                        }
                    }
                }
            });

        // v3 #312/#564: bulk allow/export under one ··· after host list (flat menu body).
        if inv.external_hosts > 0 {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.menu_button("···", |ui| {
                    self.show_inventory_bulk_and_export(ui);
                })
                .response
                .on_hover_text(self.t("白名单 · 导出", "Host Allowlist · Export Menu"));
            });
        }
    }


    /// Bulk allow / copy / export actions (always rendered inside one outer ···).
    /// v3 #564: flat menu body — no nested ··· walls.
    fn show_inventory_bulk_and_export(&mut self, ui: &mut egui::Ui) {
        let n = self.inventory_checked.len();
        ui.label(format!("{}: {}", self.t("已选主机", "Selected Host Inventory Count"), n));
        if ui.button(self.t("全选主机", "Select All Host Inventory Action")).clicked() {
            self.select_visible_inventory_hosts();
        }
        if ui
            .add_enabled(
                n > 0,
                egui::Button::new(
                    egui::RichText::new(self.t("写入白名单", "Write to Host Allowlist Action")).strong(),
                ),
            )
            .on_hover_text(self.t(
                "写入白名单提示",
                "Write to Allowlist Hint",
            ))
            .clicked()
        {
            self.bulk_allowlist_inventory_hosts();
        }
        if ui.button(self.t("清空勾选", "Clear Host Inventory Selection Action")).clicked() {
            self.inventory_checked.clear();
        }
        if ui
            .add_enabled(n > 0, egui::Button::new(self.t("复制主机", "Copy Host Inventory Names Action")))
            .clicked()
        {
            let text = self
                .inventory_checked
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join("\n");
            ui.ctx().copy_text(text);
            self.add_log(self.t("主机名已复制状态", "Host Inventory Names Copied Status").to_string());
        }
        ui.separator();
        let json_label = if self.ui_simple {
            self.t("③ JSON", "③ Export JSON Path")
        } else {
            self.t("JSON", "JSON")
        };
        if ui
            .button(egui::RichText::new(json_label).strong())
            .on_hover_text(self.t(
                "③ 主机 JSON · 回 ②",
                "③ Hosts JSON · Back to ② Finding Triage Path",
            ))
            .clicked()
        {
            self.export_inventory_json();
        }
        if ui.button(self.t("导出 CSV", "Export CSV Host Inventory Report Action")).clicked() {
            self.export_inventory_csv();
        }
    }


    pub(in super::super) fn filtered_inventory_hosts(&self) -> Vec<crate::model::InventoryHost> {
        let Some(report) = &self.report else {
            return Vec::new();
        };
        let inv = report.inventory();
        let q = self.inventory_search.trim().to_ascii_lowercase();
        inv.hosts
            .into_iter()
            .filter(|h| {
                if self.inventory_suspicious_only && h.finding_count == 0 {
                    return false;
                }
                if q.is_empty() {
                    return true;
                }
                h.host.to_ascii_lowercase().contains(&q)
                    || h.sample_urls
                        .iter()
                        .any(|u| u.to_ascii_lowercase().contains(&q))
            })
            .collect()
    }

    pub(in super::super) fn select_visible_inventory_hosts(&mut self) {
        self.inventory_checked.clear();
        for h in self.filtered_inventory_hosts() {
            self.inventory_checked.insert(h.host);
        }
    }

    pub(in super::super) fn bulk_allowlist_inventory_hosts(&mut self) {
        if self.inventory_checked.is_empty() {
            return;
        }
        let path = if self.allowlist_path.trim().is_empty() {
            allowlist::default_allowlist_path()
        } else {
            self.allowlist_path.trim().to_string()
        };
        let mut list = Allowlist::load(&path).unwrap_or_else(|_| Allowlist::empty());
        // v3 #599: bulk reason readable (not bare b cipher).
        let reason = if self.allowlist_reason.trim().is_empty() {
            self.t("主机批量加白", "Bulk Host Allowlist Write Action").to_string()
        } else {
            self.allowlist_reason.trim().to_string()
        };
        let owner = self.allowlist_owner.trim().to_string();
        let mut n = 0usize;
        for host in self.inventory_checked.iter().cloned().collect::<Vec<_>>() {
            list.add_or_update_with(&host, "domain", &reason, &owner, None);
            n += 1;
        }
        match list.save(&path) {
            Ok(()) => {
                self.allowlist_path = path.clone();
                // v3 #599: allowlist bulk log readable.
                self.add_log(format!(
                    "{} {} · {}",
                    self.t("主机已写入白名单状态", "Hosts Written to Allowlist Status"),
                    n,
                    path
                ));
            }
            Err(e) => self.add_log(format!(
                "{}: {e}",
                self.t("白名单写入失败状态", "Host Allowlist Write Failed Status")
            )),
        }
    }

    pub(in super::super) fn export_inventory_csv(&mut self) {
        let Some(report) = &self.report else {
            self.note_export_warn(self.t(
                "尚无可导出主机状态",
                "No Host Inventory to Export Yet Status",
            ));
            return;
        };
        let inv = report.inventory();
        let mut csv = String::from(
            "host,url_count,finding_count,open_finding_count,max_severity,sample_url\n",
        );
        for h in &inv.hosts {
            let sev = h
                .max_severity
                .as_ref()
                .map(|s| format!("{s}"))
                .unwrap_or_default();
            let sample = h
                .sample_urls
                .first()
                .cloned()
                .unwrap_or_default()
                .replace(',', " ");
            csv.push_str(&format!(
                "{},{},{},{},{},{}\n",
                h.host, h.url_count, h.finding_count, h.open_finding_count, sev, sample
            ));
        }
        let filename = format!(
            "inventory_{}.csv",
            chrono::Local::now().format("%Y%m%d_%H%M%S")
        );
        let path = report::default_export_path(&filename);
        match std::fs::write(&path, csv) {
            Ok(()) => self.note_export_ok(
                self.t("CSV 导出已完成状态", "Host CSV Export Complete Status"),
                &path.display().to_string(),
            ),
            Err(e) => self.note_export_err(self.t("CSV 导出失败状态", "Host CSV Export Failed Status"), e),
        }
    }

    pub(in super::super) fn export_inventory_json(&mut self) {
        let Some(report) = &self.report else {
            self.note_export_warn(self.t(
                "尚无可导出主机状态",
                "No Host Inventory to Export Yet Status",
            ));
            return;
        };
        let inv = report.inventory();
        let payload = serde_json::json!({
            "schema": "blacklink.inventory.v1",
            "target": report.target,
            "generated_at": chrono::Utc::now().to_rfc3339(),
            "external_urls": inv.external_urls,
            "external_hosts": inv.external_hosts,
            "suspicious_hosts": inv.suspicious_hosts,
            "open_suspicious_hosts": inv.open_suspicious_hosts,
            "hosts": inv.hosts,
        });
        match serde_json::to_string_pretty(&payload) {
            Ok(text) => {
                let filename = format!(
                    "inventory_{}.json",
                    chrono::Local::now().format("%Y%m%d_%H%M%S")
                );
                let path = report::default_export_path(&filename);
                match std::fs::write(&path, text) {
                    Ok(()) => self.note_export_ok(
                        self.t("清单导出已完成状态", "Host Inventory Export Complete Status"),
                        &path.display().to_string(),
                    ),
                    Err(e) => self.note_export_err(self.t("清单导出失败状态", "Host Inventory Export Failed Status"), e),
                }
            }
            Err(e) => self.note_export_err(self.t("清单序列化失败状态", "Host Inventory Serialize Failed Status"), e),
        }
    }
}
