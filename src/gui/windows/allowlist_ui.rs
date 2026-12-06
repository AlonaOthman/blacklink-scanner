//! Allowlist panel + modal window (CLI data allow parity).
use eframe::egui;

use super::super::App;
use crate::allowlist::Allowlist;

impl App {
    pub(in super::super) fn show_allowlist_panel(&mut self, ui: &mut egui::Ui) {
        let path = self.effective_allowlist_path();
        let allowlist = Allowlist::load(&path).unwrap_or_else(|_| Allowlist::empty());

        // v3 #281/#566: path under optional fold; one editor (no dual Path labels).
        egui::CollapsingHeader::new(self.t(
            "文件路径",
            "Host Allowlist File Path Panel",
        ))
        .default_open(false)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(self.t("白名单路径", "Host Allowlist File Path Label"));
                ui.add_sized(
                    [520.0, 22.0],
                    egui::TextEdit::singleline(&mut self.allowlist_path)
                        .hint_text("allowlist.blallow"),
                )
                .on_hover_text(format!(
                    "{}: {}",
                    self.t("生效白名单路径", "Effective Host Allowlist Path Label"),
                    path
                ));
            });
        });

        if !self.allowlist_message.is_empty() {
            ui.label(&self.allowlist_message);
        }

        ui.separator();
        ui.columns(2, |columns| {
                    columns[0].heading(self.t("主机白名单", "Host Allowlist Entry List Panel"));
                    egui::ScrollArea::vertical()
                        .max_height(310.0)
                        .show(&mut columns[0], |ui| {
                            if allowlist.entries().is_empty() {
                                ui.label(self.t("暂无白名单条目状态", "No Host Allowlist Entries Yet Status"));
                            }

                            for entry in allowlist.entries() {
                                let selected =
                                    self.allowlist_selected.as_deref() == Some(entry.value.as_str());
                                if ui.selectable_label(selected, &entry.value).clicked() {
                                    self.allowlist_selected = Some(entry.value.clone());
                                    self.allowlist_value = entry.value.clone();
                                    self.allowlist_mode = entry.mode.clone();
                                    self.allowlist_reason = entry.reason.clone();
                                    self.allowlist_owner = entry.owner.clone();
                                    self.allowlist_expires = entry
                                        .expires_at
                                        .map(|dt| dt.to_rfc3339())
                                        .unwrap_or_default();
                                    // v3 #600: allowlist edit selection daily language.
                                    self.allowlist_message = format!(
                                        "{}: {}",
                                        self.t("正在编辑白名单状态", "Editing Host Allowlist Entry Status"),
                                        entry.value
                                    );
                                }
                                ui.small(format!(
                                    "{} / {} / {}{}",
                                    entry.indicator_type,
                                    entry.mode,
                                    entry.reason,
                                    if entry.owner.is_empty() {
                                        String::new()
                                    } else {
                                        format!(" / {}", entry.owner)
                                    }
                                ));
                                ui.add_space(4.0);
                            }
                        });

                    columns[1].heading(self.t("编辑条目", "Edit Host Allowlist Entry Action"));
                    // v3 #513: readable host field residual (was bare "H").
                    columns[1].label(self.t(
                        "域名/URL/IP 标签",
                        "Host / URL / IP Field Label",
                    ));
                    // v3 #908: allowlist value placeholder residual parity (ZH/EN).
                    let allowlist_value_hint = self.t("主机 / URL / IP", "host / URL / IP");
                    columns[1].add(
                        egui::TextEdit::singleline(&mut self.allowlist_value)
                            .hint_text(allowlist_value_hint),
                    );
                    columns[1].label(self.t("匹配模式", "Host Allowlist Match Mode Option"));
                    columns[1].horizontal(|ui| {
                        // v3 #233: Save sole strong; New/Delete under ···.
                        if ui
                            .button(
                                egui::RichText::new(self.t("保存条目", "Save Host Allowlist Entry Action")).strong(),
                            )
                            .clicked()
                        {
                            self.save_allowlist_entry_from_form();
                        }
                        ui.menu_button("···", |ui| {
                            if ui.button(self.t("新建条目", "New Host Allowlist Entry Action")).clicked() {
                                self.clear_allowlist_form();
                                ui.close_menu();
                            }
                            if ui
                                .button(self.t("删除条目", "Delete Host Allowlist Entry Action"))
                                .clicked()
                            {
                                self.delete_selected_allowlist_entry();
                                ui.close_menu();
                            }
                        })
                        .response
                        // v3 #566: specific secondary hover (not bare More actions).
                        .on_hover_text(self.t("新建 · 删除条目", "New · Delete Host Allowlist Entry Actions Menu"));
                    });
                });
    }
    pub(in super::super) fn show_allowlist_window(&mut self, ctx: &egui::Context) {
        if !self.allowlist_window_open {
            return;
        }
        let mut open = self.allowlist_window_open;
        egui::Window::new(self.t("主机白名单", "Host Allowlist Entry List Panel"))
            .open(&mut open)
            .default_size([super::super::super::widgets::DIALOG_WIDTH, super::super::super::widgets::DIALOG_HEIGHT])
            .min_size([super::super::super::widgets::DIALOG_WIDTH, super::super::super::widgets::DIALOG_HEIGHT])
            .max_size([super::super::super::widgets::DIALOG_WIDTH, super::super::super::widgets::DIALOG_HEIGHT])
            .resizable(false)
            .constrain(true)
            .show(ctx, |ui| {
                self.show_allowlist_panel(ui);
            });
        self.allowlist_window_open = open;
    }
}
