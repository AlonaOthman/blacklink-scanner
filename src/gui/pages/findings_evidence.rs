//! Findings evidence pane: triage sticky bar + summary primary;
//! density/timeline start collapsed for residual calm (v3 #238).
use eframe::egui;

use super::super::super::theme::colors;
use super::super::super::widgets;
use super::super::{App, Language};
use crate::model::FindingStatus;

impl App {
    pub(in super::super) fn show_findings_evidence_pane(
        &mut self,
        ui: &mut egui::Ui,
        report: &crate::model::ScanReport,
        indices: &[usize],
    ) {
                    let Some(idx) = self.selected_result else {
                        if self.ui_simple {
                            widgets::section_card(
                                ui,
                                self.t("选中一条", "Select a Finding Item First Action"),
                                |ui| {
                                    // v3 #256/#508: Select is sole strong; tip on hover (no tips fold).
                                    if !indices.is_empty()
                                        && ui
                                            .button(
                                                egui::RichText::new(self.t(
                                                    "选中第一条",
                                                    "Select First Finding Action",
                                                ))
                                                .strong(),
                                            )
                                            .on_hover_text(self.t(
                                                "请先选中发现提示",
                                                "Select a Finding First Hint",
                                            ))
                                            .clicked()
                                    {
                                        self.ensure_findings_selection();
                                    }
                                },
                            );
                        } else {
                            ui.add_space(12.0);
                            // v3 #256/#247: Select first primary; education under optional fold.
                            if !indices.is_empty()
                                && ui
                                    .button(
                                        egui::RichText::new(self.t(
                                            "选中第一条",
                                            "Select First Finding Action",
                                        ))
                                        .strong(),
                                    )
                                    // v3 #526: select tip on hover (no Tips fold wall).
                                    .on_hover_text(self.t(
                                        "请先选中发现提示",
                                        "Select a Finding First Hint",
                                    ))
                                    .clicked()
                            {
                                self.ensure_findings_selection();
                            }
                            // v3 #526: Select hover owns education (no Tips fold).
                        }
                        return;
                    };
                    let Some(result) = report.suspicious_domains.get(idx) else {
                        return;
                    };
                    // Sticky triage bar (keyboard F/B/S/O still works globally).
                    egui::Frame::group(ui.style())
                        .fill(colors::BG_ELEVATED)
                        .stroke(egui::Stroke::new(1.0_f32, colors::BORDER_STRONG))
                        .rounding(egui::Rounding::same(6.0_f32))
                        .inner_margin(egui::Margin::symmetric(8.0_f32, 6.0_f32))
                        .show(ui, |ui| {
                            if self.ui_simple {
                                // Daily path: three primary decisions only.
                                // v3 #536: F/B/S labels clean; keys on hover only.
                                // v3 #507: no ② Triage label (page header owns it); short open count.
                                ui.horizontal_wrapped(|ui| {
                                    // v3 #174: remaining open beside F/B/S.
                                    let open_left = report.open_finding_count();
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} {}",
                                            open_left,
                                            self.t("待处置", "Open Items Count"),
                                        ))
                                        .small()
                                        .color(if open_left > 0 {
                                            colors::SEV_HIGH
                                        } else {
                                            colors::SUCCESS
                                        }),
                                    );
                                    if ui
                                        .button(
                                            egui::RichText::new(self.t("确认发现", "Confirm Finding Action"))
                                                .strong().size(15.0),
                                        )
                                        .on_hover_text(self.t(
                                            "确认 · F",
                                            "Confirm Finding Action · F",
                                        ))
                                        .clicked()
                                    {
                                        self.apply_triage(FindingStatus::Confirmed);
                                    }
                                    if ui
                                        // v3 #602: False positive daily language (parity #582; not bare FP).
                                        .button(
                                            egui::RichText::new(self.t("误报", "False Positive Action")).strong().size(15.0),
                                        )
                                        .on_hover_text(self.t(
                                            "误报 · B",
                                            "False Positive Action · B",
                                        ))
                                        .clicked()
                                    {
                                        self.apply_triage(FindingStatus::FalsePositive);
                                    }
                                    if ui
                                        .button(
                                            egui::RichText::new(self.t("抑制发现", "Suppress Finding Action"))
                                                .strong().size(15.0),
                                        )
                                        .on_hover_text(self.t(
                                            "抑制 · S",
                                            "Suppress Finding Action · S",
                                        ))
                                        .clicked()
                                    {
                                        self.apply_triage(FindingStatus::Suppressed);
                                    }
                                });
                                // v3 #202/#223: reopen/copy recovery via ··· (F/B/S stay sole strong).
                                ui.horizontal(|ui| {
                                    ui.menu_button("···", |ui| {
                                        if ui
                                            .button(self.t("重开发现状态 (O)", "Reopen Finding Status (O)"))
                                            // v3 #604: reopen shortcut hover readable.
                                            .on_hover_text(self.t("快捷键 O 状态", "Shortcut O · Reopen Action"))
                                            .clicked()
                                        {
                                            self.apply_triage(FindingStatus::Open);
                                            ui.close_menu();
                                        }
                                        if ui
                                            .button(self.t("复制域名", "Copy Finding Domain Now Action"))
                                            .on_hover_text(self.t("快捷键 D · 复制域名", "Shortcut D · Copy Finding Domain Action"))
                                            .clicked()
                                        {
                                            self.copy_selected_domain();
                                            ui.close_menu();
                                        }
                                        if ui
                                            .button(self.t("复制 URL", "Copy Finding URL Now Action"))
                                            .on_hover_text(self.t("快捷键 U · 复制 URL", "Shortcut U · Copy Finding URL Action"))
                                            .clicked()
                                        {
                                            self.copy_selected_url();
                                            ui.close_menu();
                                        }
                                    })
                                    .response
                                    .on_hover_text(self.t("重开发现状态", "Reopen Finding Status"));
                                });
                                // v3 #507: simple F/B/S bar has no Evidence tips fold (F1 owns map).
                            } else {
                                // v3 #230: full console F/B/S sole strong; Reopen/copy under ··· (parity simple).
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        // v3 #409: full-console triage header readable.
                                        egui::RichText::new(self.t("② 分诊", "② Finding Triage Path"))
                                            .small()
                                            .strong()
                                            .color(colors::TEXT_MUTED),
                                    );
                                    if ui
                                        .button(
                                            egui::RichText::new(self.t("确认发现", "Confirm Finding Action"))
                                                .strong()
                                                .size(15.0),
                                        )
                                        .on_hover_text(self.t(
                                            "确认 · F",
                                            "Confirm Finding Action · F",
                                        ))
                                        .clicked()
                                    {
                                        self.apply_triage(FindingStatus::Confirmed);
                                    }
                                    if ui
                                        .button(
                                            egui::RichText::new(self.t("误报", "False Positive Action"))
                                                .strong()
                                                .size(15.0),
                                        )
                                        .on_hover_text(self.t(
                                            "误报 · B",
                                            "False Positive Action · B",
                                        ))
                                        .clicked()
                                    {
                                        self.apply_triage(FindingStatus::FalsePositive);
                                    }
                                    if ui
                                        .button(
                                            egui::RichText::new(self.t("抑制发现", "Suppress Finding Action"))
                                                .strong()
                                                .size(15.0),
                                        )
                                        .on_hover_text(self.t(
                                            "抑制 · S",
                                            "Suppress Finding Action · S",
                                        ))
                                        .clicked()
                                    {
                                        self.apply_triage(FindingStatus::Suppressed);
                                    }
                                });
                                ui.horizontal(|ui| {
                                    ui.menu_button("···", |ui| {
                                        if ui
                                            .button(self.t("重开发现状态 (O)", "Reopen Finding Status (O)"))
                                            .on_hover_text(self.t(
                                                "快捷键 O 状态",
                                                "Shortcut O · Reopen Finding Status",
                                            ))
                                            .clicked()
                                        {
                                            self.apply_triage(FindingStatus::Open);
                                            ui.close_menu();
                                        }
                                        if ui
                                            .button(self.t("复制域名", "Copy Finding Domain Now Action"))
                                            .on_hover_text(self.t("快捷键 D · 复制域名", "Shortcut D · Copy Finding Domain Action"))
                                            .clicked()
                                        {
                                            self.copy_selected_domain();
                                            ui.close_menu();
                                        }
                                        if ui
                                            .button(self.t("复制 URL", "Copy Finding URL Now Action"))
                                            .on_hover_text(self.t("快捷键 U · 复制 URL", "Shortcut U · Copy Finding URL Action"))
                                            .clicked()
                                        {
                                            self.copy_selected_url();
                                            ui.close_menu();
                                        }
                                    })
                                    .response
                                    .on_hover_text(self.t("重开发现状态", "Reopen Finding Status"));
                                });
                                // v3 #526: F/B/S key tips already on CTA hover (no Tips fold).
                            }
                        });
                    ui.add_space(6.0);
                    // --- Evidence summary card ---
                    // v3 #238: summary stays primary (default open).
                    egui::CollapsingHeader::new(self.t("证据摘要", "Finding Evidence Summary Panel"))
                        .default_open(true)
                        .show(ui, |ui| {
                            ui.heading(&result.domain);
                            ui.horizontal(|ui| {
                                widgets::status_pill(
                                    ui,
                                    self.severity_display_name(&result.severity),
                                    widgets::severity_color(&result.severity),
                                );
                                widgets::status_pill(
                                    ui,
                                    self.status_display_name(&result.status),
                                    match result.status {
                                        FindingStatus::Open => colors::SEV_HIGH,
                                        FindingStatus::Confirmed => colors::SEV_CRITICAL,
                                        FindingStatus::FalsePositive => colors::SUCCESS,
                                        FindingStatus::Suppressed => colors::TEXT_MUTED,
                                    },
                                );
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{}%",
                                        result.confidence_score
                                    ))
                                    .color(colors::TEXT_MUTED),
                                );
                                if result.has_hidden_occurrence() {
                                    widgets::status_pill(
                                        ui,
                                        self.t("隐蔽命中", "Hidden Evidence Hits Count"),
                                        colors::WARNING,
                                    );
                                }
                                if result.has_injection_occurrence() {
                                    widgets::status_pill(
                                        ui,
                                        self.t("注入证据", "Injection Evidence Hits Count"),
                                        colors::BUSY,
                                    );
                                }
                                if !self.ui_simple
                                    && result.has_source_tag_containing("pack-rule")
                                {
                                    widgets::status_pill(
                                        ui,
                                        self.t("规则包", "Detection Rule Pack Label"),
                                        colors::ACCENT,
                                    );
                                }
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{}: {}",
                                        self.t("规则命中", "Detection Rule Hits Count"),
                                        result.occurrences.len()
                                    ))
                                    .small()
                                    .color(colors::TEXT_MUTED),
                                );
                            });
                            // v3 #571: full Type/Rule/Hash under Details (summary stays domain+status).
                            if !self.ui_simple {
                                egui::CollapsingHeader::new(self.t("证据详情", "Finding Evidence Details Panel"))
                                    .default_open(false)
                                    .show(ui, |ui| {
                                        ui.label(format!(
                                            "{}: {}",
                                            self.t("威胁类型", "Finding Threat Type Label"),
                                            self.threat_type_display_name(&result.threat_type)
                                        ));
                                        ui.label(format!(
                                            "{}: {}",
                                            self.t("命中规则", "Matched Detection Rule Label"),
                                            self.rule_display_text(&result.matched_rule)
                                        ));
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{}: {}",
                                                self.t("哈希指纹", "Finding Hash Fingerprint Value Label"),
                                                result.fingerprint
                                            ))
                                            .small()
                                            .monospace()
                                            .color(colors::TEXT_MUTED),
                                        );
                                    });
                            }
                            // v3 #275/#508/#570: guidance always optional fold (F/B/S stay focus).
                            egui::CollapsingHeader::new(self.t("处置建议", "Incident Response Guidance Panel"))
                                .default_open(false)
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(
                                            self.recommendation_display_text(
                                                &result.recommendation,
                                            ),
                                        )
                                        .small()
                                        .color(colors::TEXT_MUTED),
                                    );
                                });
                            if !result.explanations.is_empty() {
                                ui.collapsing(
                                    self.t("判定说明", "Finding Rationale Details Panel"),
                                    |ui| {
                                        for item in &result.explanations {
                                            ui.label(format!(
                                                "• {}",
                                                self.explanation_display_text(item)
                                            ));
                                        }
                                    },
                                );
                            }
                            // v3 #529: F/B/S + ··· hover own evidence education (no Tips fold).

                        });

                    ui.add_space(6.0);

                    // --- Evidence density card (full mode; simple skips SOC density noise) ---
                    if !self.ui_simple {
                        let dens = result.evidence_density();
                        let tags: Vec<String> = {
                            let mut v: Vec<String> = result
                                .occurrences
                                .iter()
                                .map(|o| o.source_tag.clone())
                                .collect();
                            v.sort();
                            v.dedup();
                            v
                        };
                        // v3 #238: density is SOC detail — collapsed by default.
                        // v3 #410: density section title stays readable.
                        egui::CollapsingHeader::new(self.t("证据密度", "Evidence Density Summary Panel"))
                            .default_open(false)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    widgets::status_pill(
                                        ui,
                                        &format!(
                                            "{} {}",
                                            dens.total_occurrences,
                                            self.t("规则命中", "Detection Rule Hits Count")
                                        ),
                                        colors::INFO,
                                    );
                                    widgets::status_pill(
                                        ui,
                                        &format!(
                                            "{} {}",
                                            dens.hidden_count,
                                            self.t("隐蔽命中", "Hidden Evidence Hits Count")
                                        ),
                                        if dens.hidden_count > 0 {
                                            colors::WARNING
                                        } else {
                                            colors::TEXT_MUTED
                                        },
                                    );
                                    widgets::status_pill(
                                        ui,
                                        &format!(
                                            "{} {}",
                                            dens.injection_count,
                                            self.t("注入证据", "Injection Evidence Hits Count")
                                        ),
                                        if dens.injection_count > 0 {
                                            colors::BUSY
                                        } else {
                                            colors::TEXT_MUTED
                                        },
                                    );
                                    widgets::status_pill(
                                        ui,
                                        &format!(
                                            "{} {}",
                                            dens.unique_pages,
                                            self.t("关联页面", "Related Evidence Pages Count")
                                        ),
                                        colors::ACCENT,
                                    );
                                    widgets::status_pill(
                                        ui,
                                        &format!(
                                            "{} {}",
                                            dens.unique_source_files,
                                            self.t("源文件", "Evidence Source Files List Panel")
                                        ),
                                        colors::TEXT_MUTED,
                                    );
                                });
                                if !tags.is_empty() {
                                    ui.label(format!(
                                        "{}: {}",
                                        self.t("来源标签", "Evidence Source Tags List Panel"),
                                        tags.iter()
                                            .map(|tag| self.source_tag_display_name(tag))
                                            .collect::<Vec<_>>()
                                            .join(" · ")
                                    ));
                                }
                                if !dens.tag_counts.is_empty() {
                                    ui.label(format!(
                                        "{}: {}",
                                        self.t("证据来源", "Finding Evidence Sources Panel"),
                                        result.evidence_tag_chip_line_localized(matches!(
                                            self.language,
                                            Language::Zh
                                        ))
                                    ));
                                }
                                // v3 #529: density pills own signal (no Tips fold).
                            });
                    }

                    ui.add_space(6.0);

                    // --- Evidence timeline card ---
                    {
                        if self.ui_simple && !self.findings_timeline_expanded {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(self.t(
                                        "时间线已折叠状态",
                                        "Timeline Folded Status",
                                    ))
                                    .small()
                                    .color(colors::TEXT_MUTED),
                                );
                                if ui
                                    .small_button(self.t("展开证据", "Expand Evidence Details Panel"))
                                    .clicked()
                                {
                                    self.findings_timeline_expanded = true;
                                }
                            });
                        } else {
                            let timeline = result.evidence_timeline();
                            let preview_n = if self.ui_simple {
                                2usize.min(crate::model::DEFAULT_EVIDENCE_TIMELINE_PREVIEW_STEPS)
                            } else {
                                crate::model::DEFAULT_EVIDENCE_TIMELINE_PREVIEW_STEPS
                            };
                            // v3 #238: timeline starts collapsed; expand when investigating chain.
                            egui::CollapsingHeader::new(self.t(
                                "证据时间线",
                                "Evidence Timeline Panel",
                            ))
                            .default_open(false)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    // v3 #571/#572: fold title owns name; full chain legend readable.
                                    if !self.ui_simple {
                                        ui.weak(self.t(
                                            "注入 · 隐蔽 · 可见",
                                            "Injection · Hidden · Visible Evidence Label",
                                        ));
                                    }
                                    ui.label(format!(
                                        "({} {})",
                                        timeline.len(),
                                        self.t("时间线步数", "Evidence Timeline Steps Count")
                                    ));
                                    if timeline.len() > preview_n {
                                        let more = timeline.len().saturating_sub(preview_n);
                                        let expand_label = if self.findings_timeline_expanded {
                                            self.t("收起时间线", "Collapse Evidence Timeline Steps Action").to_string()
                                        } else {
                                            match self.language {
                                                Language::Zh => format!("展开发现证据时间线步骤操作 (+{more})"),
                                                Language::En => format!("Expand Finding Evidence Timeline Steps Action (+{more})"),
                                            }
                                        };
                                        if ui.button(expand_label).clicked() {
                                            self.findings_timeline_expanded =
                                                !self.findings_timeline_expanded;
                                        }
                                    }
                                });
                                if timeline.is_empty() {
                                    ui.weak(self.t("暂无时间线状态", "No Finding Evidence Timeline Yet Status"));
                                }
                                let show_n = if self.findings_timeline_expanded {
                                    timeline.len()
                                } else {
                                    preview_n.min(timeline.len())
                                };
                                for step in timeline.iter().take(show_n) {
                                    let badge_color = if step.is_injection {
                                        colors::BUSY
                                    } else if !step.visible {
                                        colors::WARNING
                                    } else {
                                        colors::SUCCESS
                                    };
                                    egui::Frame::group(ui.style())
                                        .fill(colors::BG_PANEL)
                                        .stroke(egui::Stroke::new(1.0_f32, colors::BORDER))
                                        .rounding(egui::Rounding::same(4.0_f32))
                                        .inner_margin(egui::Margin::symmetric(8.0_f32, 6.0_f32))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.colored_label(
                                                    badge_color,
                                                    format!(
                                                        "[{}] {}",
                                                        step.step,
                                                        step.priority_badge()
                                                    ),
                                                );
                                                ui.strong(self.source_tag_display_name(
                                                    &step.source_tag,
                                                ));
                                                let (vis_label, vis_color) = if step.visible {
                                                    (self.t("页面可见", "Page Visible Evidence Hits Count"), colors::SUCCESS)
                                                } else {
                                                    (self.t("隐蔽命中", "Hidden Evidence Hits Count"), colors::WARNING)
                                                };
                                                ui.colored_label(vis_color, vis_label);
                                                if step.is_injection {
                                                    ui.colored_label(
                                                        colors::BUSY,
                                                        self.t("注入证据", "Injection Evidence Hits Count"),
                                                    );
                                                }
                                            });
                                            self.copyable_url(
                                                ui,
                                                self.t("页面 URL", "Evidence Page URL Label"),
                                                &step.page_url,
                                            );
                                            self.copyable_url(
                                                ui,
                                                self.t("证据链接", "Evidence Link Label"),
                                                &step.link_url,
                                            );
                                            if let Some(snip) =
                                                step.snippet.as_ref().filter(|s| !s.is_empty())
                                            {
                                                ui.collapsing(
                                                    self.t("证据片段", "Finding Evidence Snippet Text Label"),
                                                    |ui| {
                                                        self.left_wrapped_text(ui, snip.clone());
                                                    },
                                                );
                                            }
                                            if !step.source_file.is_empty() {
                                                ui.label(format!(
                                                    "{}: {}  line={:?}",
                                                    self.t("证据来源", "Evidence Source Label"),
                                                    step.source_file,
                                                    step.line_hint
                                                ));
                                            } else if step.line_hint.is_some() {
                                                ui.label(format!(
                                                    "{}: {:?}",
                                                    self.t("源码行号", "Finding Evidence Source Line Label"),
                                                    step.line_hint
                                                ));
                                            }
                                            if let Some(occurrence) = result.occurrences.iter().find(
                                                |o| {
                                                    o.page_url == step.page_url
                                                        && o.link_url == step.link_url
                                                        && o.source_tag == step.source_tag
                                                },
                                            ) {
                                                if let Some(verification) = &occurrence.verification
                                                {
                                                    ui.collapsing(
                                                        self.t("核验结果状态", "Evidence Verify Result Status"),
                                                        |ui| {
                                                            self.left_wrapped_text(
                                                                ui,
                                                                self.format_verification_display(
                                                                    verification,
                                                                ),
                                                            );
                                                        },
                                                    );
                                                }
                                            }
                                        });
                                    ui.add_space(3.0);
                                }
                                // v3 #529: timeline steps own preview education (no Tips fold).
                            });
                            if self.ui_simple {
                                ui.horizontal(|ui| {
                                    if ui
                                        .small_button(self.t("收起证据", "Collapse Evidence Details Panel"))
                                        .clicked()
                                    {
                                        self.findings_timeline_expanded = false;
                                    }
                                });
                            }
                        }
                    }
    }
}
