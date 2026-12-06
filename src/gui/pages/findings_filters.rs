//! Findings queue filters, IOC export, and bulk triage toolbar.
//! Progressive disclosure: full-console filter topics start collapsed
//! (status / severity / source / export / bulk); simple keeps thin Open/All strip.
use eframe::egui;

use super::super::super::widgets;
use super::super::App;
use crate::model::*;

impl App {
    /// Status / source-tag / severity filters + bulk triage + IOC actions.
    pub(in super::super) fn show_findings_filters(&mut self, ui: &mut egui::Ui, report: &ScanReport) {
        if self.ui_simple {
            // Thin daily strip: Open/All only. Search + SOC filters stay under More.
            ui.horizontal_wrapped(|ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                // v3 #409/#504/#507: page header owns ②; strip is Open/All + count only.
                // v3 #541: Open/All hover owns first-touch triage map.
                if ui
                    .selectable_label(
                        self.finding_status_filter.as_ref() == Some(&FindingStatus::Open),
                        // v3 #579: Open path language (not lowercase open).
                        self.t("待处置", "Open"),
                    )
                    .on_hover_text(self.t(
                        "待处置 · F/B/S 发现分诊",
                        "Open Items · F/B/S Finding Triage Path",
                    ))
                    .clicked()
                {
                    self.finding_status_filter = Some(FindingStatus::Open);
                }
                if ui
                    .selectable_label(
                        self.finding_status_filter.is_none(),
                        self.t("全部", "All"),
                    )
                    .on_hover_text(self.t(
                        "全部状态",
                        "All Statuses Filter Option",
                    ))
                    .clicked()
                {
                    self.finding_status_filter = None;
                }
                ui.separator();
                ui.label(
                    egui::RichText::new(format!(
                        "{} {}",
                        report.open_finding_count(),
                        self.t("待处置", "Open Items Count"),
                    ))
                    .small()
                    .color(super::super::super::theme::colors::TEXT_MUTED),
                );
                if !self.finding_search.trim().is_empty() {
                    ui.separator();
                    ui.label(
                        egui::RichText::new(self.t("已筛选发现", "Filtered Findings Items Count"))
                            .small()
                            .color(super::super::super::theme::colors::ACCENT),
                    );
                }
            });
            ui.add_space(2.0);
            // v3 #409/#507: quieter filters fold title (search/status under fold).
            egui::CollapsingHeader::new(self.t(
                "筛选条件",
                "Finding Filters Panel",
            ))
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(self.t("搜索发现", "Search Findings List Query"));
                    // v3 #908: search placeholder residual parity (ZH/EN).
                    let search_hint = self.t("域名 / URL", "domain / url");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.finding_search)
                            .desired_width(220.0)
                            .hint_text(search_hint),
                    );
                    // v3 #215: Clear only when search is active.
                    if !self.finding_search.trim().is_empty()
                        && ui.small_button(self.t("清除搜索", "Clear Findings Search Query Action")).clicked()
                    {
                        self.finding_search.clear();
                        self.finding_status_filter = Some(FindingStatus::Open);
                    }
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(self.t("状态筛选", "Finding Status Filter Panel"));
                    for status in [
                        FindingStatus::Confirmed,
                        FindingStatus::FalsePositive,
                        FindingStatus::Suppressed,
                    ] {
                        let selected = self.finding_status_filter.as_ref() == Some(&status);
                        if ui
                            .selectable_label(selected, self.status_display_name(&status))
                            .clicked()
                        {
                            self.finding_status_filter = Some(status);
                        }
                    }
                });
                ui.add_space(4.0);
                self.show_findings_filters_advanced(ui, report);
            });
            return;
        }

        // v3 #542: full Open/All strip first (parity simple); denser filters under one fold.
        ui.horizontal_wrapped(|ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            if ui
                .selectable_label(
                    self.finding_status_filter.as_ref() == Some(&FindingStatus::Open),
                    self.t("待处置", "Open"),
                )
                .on_hover_text(self.t(
                    "待处置 · F/B/S 发现分诊",
                    "Open Items · F/B/S Finding Triage Path",
                ))
                .clicked()
            {
                self.finding_status_filter = Some(FindingStatus::Open);
            }
            if ui
                .selectable_label(
                    self.finding_status_filter.is_none(),
                    self.t("全部", "All"),
                )
                .on_hover_text(self.t(
                    "全部状态",
                    "All Statuses Filter Option",
                ))
                .clicked()
            {
                self.finding_status_filter = None;
            }
            ui.separator();
            ui.label(
                egui::RichText::new(format!(
                    "{} {}",
                    report.open_finding_count(),
                    self.t("待处置", "Open Items Count"),
                ))
                .small()
                .color(super::super::super::theme::colors::TEXT_MUTED),
            );
        });
        ui.add_space(4.0);

        // v3 #542: one secondary fold for status/severity/tags/export/bulk (less peer walls).
        egui::CollapsingHeader::new(self.t(
            "筛选 · 导出",
            "Filters · Export Panel",
        ))
        .default_open(false)
        .show(ui, |ui| {
        // --- Status (full) ---
        egui::CollapsingHeader::new(self.t("状态筛选", "Finding Status Filter Panel"))
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    ui.label(self.t("筛选条件", "Filter Findings By Criteria Label"));
                    if ui
                        .selectable_label(
                            self.finding_status_filter.is_none(),
                            self.t("全部", "All"),
                        )
                        .clicked()
                    {
                        self.finding_status_filter = None;
                    }
                    for status in [
                        FindingStatus::Open,
                        FindingStatus::Confirmed,
                        FindingStatus::FalsePositive,
                        FindingStatus::Suppressed,
                    ] {
                        let selected = self.finding_status_filter.as_ref() == Some(&status);
                        if ui
                            .selectable_label(selected, self.status_display_name(&status))
                            .clicked()
                        {
                            self.finding_status_filter = Some(status);
                        }
                    }
                    ui.separator();
                    let hidden_only_label = self.t("仅隐蔽", "Hidden Evidence Only Filter Option").to_string();
                    let injection_only_label = self
                        .t("仅注入", "Injection Evidence Only Filter Option")
                        .to_string();
                    ui.checkbox(&mut self.finding_hidden_only, hidden_only_label);
                    ui.checkbox(&mut self.finding_injection_only, injection_only_label);
                });
                // v3 #527: Hidden/Inject checkboxes own the filter map (no Tips fold wall).
            });

        ui.add_space(6.0);

        // v3 #409: severity fold title readable.
        egui::CollapsingHeader::new(self.t("严重度筛选", "Finding Severity Filter Panel"))
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    // v3 #604: severity min label readable.
                    ui.label(self.t("最低严重度", "Minimum Finding Severity Filter Label"));
                    if ui
                        .selectable_label(
                            self.finding_min_severity.is_none(),
                            self.t("全部", "All"),
                        )
                        .clicked()
                    {
                        self.finding_min_severity = None;
                    }
                    for sev in [
                        Severity::Low,
                        Severity::Medium,
                        Severity::High,
                        Severity::Critical,
                    ] {
                        let selected = self.finding_min_severity.as_ref() == Some(&sev);
                        if ui
                            .selectable_label(selected, self.severity_display_name(&sev))
                            .clicked()
                        {
                            self.finding_min_severity = Some(sev);
                        }
                    }
                    ui.separator();
                    ui.label(self.t("搜索发现", "Search Findings List Query"));
                    ui.text_edit_singleline(&mut self.finding_search);
                });
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "{}: {} | {}: {}",
                        self.t("发现总数", "Total Findings Count"),
                        report.suspicious_domains.len(),
                        self.t("待处置", "Open Items Count"),
                        report.open_finding_count(),
                    ));
                    ui.separator();
                    ui.label(format!(
                        "{}: {}",
                        self.t("严重度筛选", "Finding Severity Filter Panel"),
                        self.severity_display_name(&report.overall_severity)
                    ));
                    if let Some(disc) = &report.discovery {
                        ui.separator();
                        ui.label(format!(
                            "{}:sc{} seed{} blk{}",
                            self.t("证据质量", "Evidence Quality Filter Panel"),
                            disc.seed_quality_score(),
                            disc.sitemap_urls_enqueued,
                            disc.sitemap_urls_blocked_robots
                        ));
                    }
                });
            });

        ui.add_space(6.0);
        // v3 #542: tags/export/bulk stay inside Filters · export outer fold.
        self.show_findings_filters_advanced(ui, report);
        }); // end Filters · export outer fold
    }

    /// Source tags / export / bulk triage (collapsed under simple mode).
    fn show_findings_filters_advanced(&mut self, ui: &mut egui::Ui, _report: &ScanReport) {
        // --- Source tags ---
        // v3 #409: source fold title readable.
        egui::CollapsingHeader::new(self.t("来源标签", "Evidence Source Tags Filter Panel"))
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    ui.label(self.t("来源标签", "Evidence Source Tag Filter Label"));
                    // v3 #909: source-tag placeholder sample residual (not field-label echo).
                    let source_tag_hint = self.t("示例 js-chunk", "e.g. js-chunk");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.finding_source_tag)
                            .desired_width(110.0)
                            .hint_text(source_tag_hint),
                    );
                    for (label_zh, label_en, tag) in [
                        ("块/chunk", "chunk", "js-chunk"),
                        ("SPA路由", "spa", "spa-router"),
                        ("Robots", "robots", "robots-meta"),
                        ("规则包", "pack", "pack"),
                        ("SW/Worker", "sw", "sw-worker"),
                        ("服务端", "server", "server-injection"),
                        ("Base劫持", "base", "base-hijack"),
                    ] {
                        let selected = self.finding_source_tag.trim().eq_ignore_ascii_case(tag);
                        if ui
                            .selectable_label(selected, self.t(label_zh, label_en))
                            .clicked()
                        {
                            if selected {
                                self.finding_source_tag.clear();
                            } else {
                                self.finding_source_tag = tag.to_string();
                            }
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    for (label_zh, label_en, tag) in [
                        ("注释注入", "comment", "comment-injection"),
                        ("CMS", "cms", "cms-injection"),
                        ("混淆JS", "js-obf", "js-obfuscated"),
                        ("模板绑定", "tpl", "template-injection"),
                        ("HTML模板", "tmpl", "html-template"),
                        ("importmap", "importmap", "importmap"),
                        ("modulepreload", "modpreload", "modulepreload"),
                    ] {
                        let selected = self.finding_source_tag.trim().eq_ignore_ascii_case(tag);
                        if ui
                            .selectable_label(selected, self.t(label_zh, label_en))
                            .clicked()
                        {
                            if selected {
                                self.finding_source_tag.clear();
                            } else {
                                self.finding_source_tag = tag.to_string();
                            }
                        }
                    }
                    if !self.finding_source_tag.trim().is_empty()
                        && ui
                            .small_button(self.t("清除标签", "Clear Evidence Source Tag Action")).clicked()
                    {
                        self.finding_source_tag.clear();
                    }
                });
                // v3 #529: tag chips own source map (no Tips fold).
            });

        ui.add_space(6.0);

        // --- Export & IOC ---
        // v3 #409: export fold title readable.
        // v3 #565: one ··· for formats + IOC + maintain (no triple peer ··· wall).
        egui::CollapsingHeader::new(self.t("导出报告", "Export Finding Reports Menu"))
            .default_open(false)
            .show(ui, |ui| {
                // v3 #226/#565: SARIF sole strong; all secondary under one ···.
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(
                            egui::RichText::new(self.t("导出 SARIF", "Export SARIF Findings Report Action")).strong(),
                        )
                        .on_hover_text(self.t(
                            "③ 默认 SARIF；其他 ···",
                            "③ SARIF Default; More ···",
                        ))
                        .clicked()
                    {
                        self.export_sarif();
                    }
                    ui.menu_button("···", |ui| {
                        ui.label(
                            egui::RichText::new(self.t("导出格式", "Export Report Formats Menu"))
                                .small()
                                .color(super::super::super::theme::colors::TEXT_MUTED),
                        );
                        if ui.button(self.t("导出 HTML", "Export HTML Findings Report Action")).clicked() {
                            self.export_html();
                            ui.close_menu();
                        }
                        if ui.button(self.t("导出 JSON", "Export JSON Findings Report Action")).clicked() {
                            self.export_json();
                            ui.close_menu();
                        }
                        if ui.button(self.t("事件备注报告", "Incident Notes Report Export Action")).clicked() {
                            self.export_incident_markdown();
                            ui.close_menu();
                        }
                        ui.separator();
                        ui.label(
                            egui::RichText::new(self.t("IOC · 复制", "IOC · Copy Actions Menu"))
                                .small()
                                .color(super::super::super::theme::colors::TEXT_MUTED),
                        );
                        if ui
                            .button(self.t("复制 IOC", "Copy IOC Indicators Now Action"))
                            .on_hover_text(self.t(
                                "复制筛选 IOC",
                                "Copy Filtered IOCs Action",
                            ))
                            .clicked()
                        {
                            self.copy_filtered_iocs(false);
                            ui.close_menu();
                        }
                        if ui
                            .button(self.t("复制选中", "Copy Selected Findings Items Action"))
                            .on_hover_text(self.t(
                                "仅复制勾选项 IOC",
                                "Copy Selected IOC Indicators Only Action",
                            ))
                            .clicked()
                        {
                            self.copy_filtered_iocs(true);
                            ui.close_menu();
                        }
                        if ui
                            .button(self.t("复制域名", "Copy Finding Domain Action"))
                            .on_hover_text(self.t(
                                "复制域名 (D)",
                                "Copy Domain (D) Action",
                            ))
                            .clicked()
                        {
                            self.copy_selected_domain();
                            ui.close_menu();
                        }
                        if ui
                            .button(self.t("复制 URL", "Copy Finding URLs Now Action"))
                            .on_hover_text(self.t(
                                "复制 URL",
                                "Copy URL Action",
                            ))
                            .clicked()
                        {
                            self.copy_selected_url();
                            ui.close_menu();
                        }
                        if ui
                            .button(self.t("导出 IOC", "Export IOC Indicators Action"))
                            .clicked()
                        {
                            self.export_filtered_iocs(false);
                            ui.close_menu();
                        }
                        if ui
                            .button(self.t("导出选中 IOC", "Export Selected IOC Action"))
                            .clicked()
                        {
                            self.export_filtered_iocs(true);
                            ui.close_menu();
                        }
                        ui.separator();
                        ui.label(
                            egui::RichText::new(self.t("内存维护", "Findings Evidence Memory Maintenance Panel"))
                                .small()
                                .color(super::super::super::theme::colors::TEXT_MUTED),
                        )
                        .on_hover_text(self.t(
                            "扫后可回收证据缓冲 · 可释放证据 · 降低 RSS · 亦可手动释放 · 日志上限 简约120/完整400 · 扫描中缓存回收（约 16 页） · 外链上限约 2K · 片段上限约 512 字符 · 命中上限约 64 · 发现文本上限约 2K · 说明上限约 16 · 建议上限约 16 · 约每 8 页进度 · 扫描约 4FPS · 活动约 500ms · 空闲约 3s · 紧凑布局降低绘制负荷",
                            "Post-Scan Reclaim Evidence Buffers · Free Evidence · Lower RSS · Manual Free Available · Log Cap Simple120/Full400 · Mid-Scan Cache Recycle (~16 Pages) · External Links Cap ~2K · Snippet Cap ~512 Chars · Occurrences Cap ~64 · Finding Text Cap ~2K · Explanations Cap ~16 · Recommended Cap ~16 · Progress Every ~8 Pages · ~4FPS Scan · ~500ms Active · ~3s Idle · Compact Layout Lowers Draw Load",
                        ));
                        if ui
                            .button(self.t("释放证据内存", "Free Evidence Memory Now (Manual Action)"))
                            .on_hover_text(self.t(
                                "裁剪证据缓冲 · 可释放证据 · 降低内存 · 扫后亦自动回收 · 日志上限 简约120/完整400 · 扫描中缓存回收（约 16 页） · 外链上限约 2K · 片段上限约 512 字符 · 命中上限约 64 · 发现文本上限约 2K · 说明上限约 16 · 建议上限约 16 · 约每 8 页进度 · 扫描约 4FPS · 活动约 500ms · 空闲约 3s · 紧凑布局降低绘制负荷",
                                "Trim Evidence Buffers · Free Evidence · Lower Memory · Also Auto After Scan · Log Cap Simple120/Full400 · Mid-Scan Cache Recycle (~16 Pages) · External Links Cap ~2K · Snippet Cap ~512 Chars · Occurrences Cap ~64 · Finding Text Cap ~2K · Explanations Cap ~16 · Recommended Cap ~16 · Progress Every ~8 Pages · ~4FPS Scan · ~500ms Active · ~3s Idle · Compact Layout Lowers Draw Load",
                            ))
                            .clicked()
                        {
                            if let Some(report) = self.report.as_mut() {
                                let before = report.retained_evidence_weight();
                                report.reclaim_heavy_buffers();
                                let after = report.retained_evidence_weight();
                                self.add_log(format!(
                                    "{} · Occurrences {}→{} · External Links {}→{} · Snippet Chars {}→{}",
                                    self.t("已释放证据内存状态", "Evidence Memory Freed · Manual Now · Caps Applied Status"),
                                    before.occurrences,
                                    after.occurrences,
                                    before.observed_external_links,
                                    after.observed_external_links,
                                    before.snippet_chars,
                                    after.snippet_chars
                                ));
                            }
                            ui.close_menu();
                        }
                        ui.label(
                            egui::RichText::new(self.t("命令行示例", "CLI IOC Export Example Panel"))
                                .small()
                                .color(super::super::super::theme::colors::TEXT_MUTED),
                        );
                        ui.monospace(
                            "case iocs <ID> --hidden-only --format csv",
                        );
                    })
                    .response
                    .on_hover_text(self.t(
                        "导出格式 · IOC · 内存维护",
                        "Export Report Formats · IOC · Memory Maintenance Menu",
                    ));
                });
            });

        ui.add_space(6.0);

        // --- Bulk triage ---
        egui::CollapsingHeader::new(self.t("批量分诊", "Bulk Finding Triage Actions Panel"))
            .default_open(false)
            .show(ui, |ui| {
                // v3 #227: select + Confirm stay visible; FP/Suppress/Reopen/clear under ···.
                ui.horizontal_wrapped(|ui| {
                    let checked_n = self.finding_checked.len();
                    ui.label(format!("{}: {}", self.t("已勾选发现", "Selected Findings Count"), checked_n));
                    if ui.button(self.t("全选发现", "Select All Findings Items Action")).clicked() {
                        for idx in self.filtered_finding_indices() {
                            self.finding_checked.insert(idx);
                        }
                    }
                    ui.separator();
                    ui.label(self.t("批量分诊", "Bulk Finding Triage Actions Panel"));
                    if ui
                        .add_enabled(
                            checked_n > 0,
                            egui::Button::new(
                                egui::RichText::new(self.t("确认发现", "Confirm Finding Action")).strong(),
                            ),
                        )
                        // v3 #526: bulk tip on Confirm hover (no Tips fold wall).
                        .on_hover_text(self.t(
                            "批量 · 先选后 F/B/S 发现分诊",
                            "Bulk Finding Triage · Select, Then F/B/S Path",
                        ))
                        .clicked()
                    {
                        self.apply_bulk_triage(FindingStatus::Confirmed);
                    }
                    ui.menu_button("···", |ui| {
                        if ui.button(self.t("清空勾选", "Clear Finding Selection Items Action")).clicked() {
                            self.finding_checked.clear();
                            ui.close_menu();
                        }
                        if ui
                            .add_enabled(checked_n > 0, egui::Button::new(self.t("标为误报", "Mark Finding as False Positive Action")))
                            .clicked()
                        {
                            self.apply_bulk_triage(FindingStatus::FalsePositive);
                            ui.close_menu();
                        }
                        if ui
                            .add_enabled(
                                checked_n > 0,
                                egui::Button::new(self.t("抑制选中", "Suppress Selected Findings Items Action")),
                            )
                            .clicked()
                        {
                            self.apply_bulk_triage(FindingStatus::Suppressed);
                            ui.close_menu();
                        }
                        if ui
                            .add_enabled(
                                checked_n > 0,
                                egui::Button::new(self.t("重开选中", "Reopen Selected Findings Items Action")),
                            )
                            .clicked()
                        {
                            self.apply_bulk_triage(FindingStatus::Open);
                            ui.close_menu();
                        }
                    })
                    .response
                    // v3 #568: bulk secondary triage actions.
                    .on_hover_text(self.t("误报 · 抑制 · 重开", "False Positive · Suppress · Reopen Selected Items Action"));
                });
                // v3 #526: bulk Confirm hover owns tip (no Tips fold).
            });
    }
}
