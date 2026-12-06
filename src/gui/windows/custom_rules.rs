//! Custom analyst rules panel + modal window.
use eframe::egui;

use super::super::App;
use crate::detector::blacklist::BlacklistStore;

impl App {
    pub(in super::super) fn show_custom_rules_panel(&mut self, ui: &mut egui::Ui) {
        let store = BlacklistStore::load_local().unwrap_or_default();
        let custom_entries = store.custom_entries();
        let custom_count = custom_entries.len();
        let source_count = store.entries.len().saturating_sub(custom_count);

        // v3 #282/#566: path/schema under optional fold; metrics match package #563 labels.
        egui::CollapsingHeader::new(self.t(
            "路径 · 状态",
            "Path · Status",
        ))
        .default_open(false)
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(format!(
                    "{}: {}",
                    self.t("自定义规则库", "Custom Detection Rule Library Panel"),
                    BlacklistStore::data_file().display()
                ))
                .small()
                .monospace(),
            );
            ui.horizontal_wrapped(|ui| {
                ui.label(format!(
                    "{}: {}",
                    self.t("条目总数", "Total Custom Detection Rule Entries Count"),
                    store.entries.len()
                ));
                ui.separator();
                ui.label(format!(
                    "{}: {}",
                    self.t("自定义条目", "Threat Intel Package Custom Rule Entries Count"),
                    custom_count
                ));
                ui.separator();
                ui.label(format!(
                    "{}: {}",
                    self.t("来源条目", "Threat Intel Package Source Entries Count"),
                    source_count
                ));
                ui.separator();
                // v3 #600: Schema label readable.
                ui.label(format!(
                    "{}: {}",
                    self.t("架构版本", "Threat Intel Package Schema Version Label"),
                    BlacklistStore::package_schema()
                ));
            });
        });

        if !self.custom_message.is_empty() {
            ui.label(&self.custom_message);
        }

        ui.separator();
        ui.columns(2, |columns| {
                    columns[0].heading(self.t("自定义规则列表", "Custom Detection Rule List Panel"));
                    egui::ScrollArea::vertical()
                        .max_height(360.0)
                        .show(&mut columns[0], |ui| {
                            if custom_entries.is_empty() {
                                ui.label(self.t("暂无自定义规则状态", "No Custom Detection Rules Yet Status"));
                            }

                            for entry in custom_entries {
                                let selected =
                                    self.custom_selected.as_deref() == Some(entry.domain.as_str());
                                if ui.selectable_label(selected, &entry.domain).clicked() {
                                    self.custom_selected = Some(entry.domain.clone());
                                    self.custom_domain = entry.domain.clone();
                                    self.custom_threat_type = entry.threat_type.clone();
                                    self.custom_severity = entry.severity.clone();
                                    self.custom_description = entry.description.clone();
                                    self.custom_confidence = entry.confidence;
                                    // v3 #600: edit selection daily language.
                                    self.custom_message = format!(
                                        "{} {}",
                                        self.t("正在编辑状态", "Editing Custom Detection Rule Status"),
                                        entry.domain
                                    );
                                }
                                ui.small(format!(
                                    "{} / {} / {} / {} {:.2}",
                                    entry.indicator_type,
                                    entry.threat_type,
                                    entry.severity,
                                    self.t("置信度", "Custom Detection Rule Confidence Value Label"),
                                    entry.confidence
                                ));
                                ui.add_space(4.0);
                            }
                        });

                    columns[1].heading(self.t("编辑规则", "Edit Custom Detection Rule Action"));
                    // v3 #512: readable host field residual (was bare "H").
                    columns[1].label(self.t(
                        "域名/URL/IP 标签",
                        "Host / URL / IP Field Label",
                    ));
                    // v3 #908: custom-rule domain placeholder residual parity (ZH/EN).
                    let custom_domain_hint = self.t("主机 / URL / IP/CIDR", "host / URL / IP/CIDR");
                    columns[1].add(
                        egui::TextEdit::singleline(&mut self.custom_domain)
                            .hint_text(custom_domain_hint),
                    );

                    columns[1].label(self.t("规则类型", "Custom Detection Rule Indicator Type Label"));
                    columns[1].horizontal(|ui| {
                        // v3 #233: Save sole strong; New/Delete under ···.
                        if ui
                            .button(
                                egui::RichText::new(self.t("保存规则", "Save Custom Detection Rule Action")).strong(),
                            )
                            .clicked()
                        {
                            self.save_custom_rule_from_form();
                        }
                        ui.menu_button("···", |ui| {
                            if ui.button(self.t("新建规则", "New Custom Detection Rule Action")).clicked() {
                                self.clear_custom_rule_form();
                                ui.close_menu();
                            }
                            if ui
                                .button(self.t("删除规则", "Delete Custom Detection Rule Action"))
                                .clicked()
                            {
                                self.delete_selected_custom_rule();
                                ui.close_menu();
                            }
                        })
                        .response
                        // v3 #566: specific secondary hover (not bare More actions).
                        .on_hover_text(self.t("新建 · 删除规则", "New · Delete Custom Detection Rule Actions Menu"));
                    });
                });
    }
    pub(in super::super) fn show_custom_rules_window(&mut self, ctx: &egui::Context) {
        if !self.custom_rules_open {
            return;
        }
        let mut open = self.custom_rules_open;
        egui::Window::new(self.t("自定义规则列表", "Custom Detection Rule List Panel"))
            .open(&mut open)
            .default_size([super::super::super::widgets::DIALOG_WIDTH, super::super::super::widgets::DIALOG_HEIGHT])
            .min_size([super::super::super::widgets::DIALOG_WIDTH, super::super::super::widgets::DIALOG_HEIGHT])
            .max_size([super::super::super::widgets::DIALOG_WIDTH, super::super::super::widgets::DIALOG_HEIGHT])
            .resizable(false)
            .constrain(true)
            .show(ctx, |ui| {
                self.show_custom_rules_panel(ui);
            });
        self.custom_rules_open = open;
    }
}
