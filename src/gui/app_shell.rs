//! Welcome / help / prefs shell helpers (file-size hygiene for app.rs).
use eframe::egui;

use super::{App, Language, WorkspacePage};

impl App {
    // v3 #558–#560: peer ! feature_help_button removed; education lives on control hover + F1.

    pub(super) fn persist_gui_prefs(&self) {
        let language = match self.language {
            Language::Zh => "zh".to_string(),
            Language::En => "en".to_string(),
        };
        super::super::gui_prefs::save_prefs(&super::super::gui_prefs::GuiPrefs {
            welcome_seen: self.welcome_seen,
            ui_simple: self.ui_simple,
            show_log_panel: self.show_log_panel,
            post_scan_jump_findings: self.post_scan_jump_findings,
            language,
        });
    }

    pub(super) fn dismiss_welcome(&mut self, keep_simple: bool) {
        self.welcome_open = false;
        self.welcome_seen = true;
        self.ui_simple = keep_simple;
        self.page = WorkspacePage::Scan;
        // First guided step: put keyboard/visual focus on authorization.
        self.scan_focus_auth = keep_simple;
        // v3 #532: after welcome, status is next-action short form (recipe on ① hover / F1).
        if keep_simple && !self.guided_path_unlocked() && !self.scanning {
            self.status_message = self
                .t(
                    "先 ①",
                    "Start ①",
                )
                .to_string();
        }
        self.persist_gui_prefs();
    }

    pub(super) fn reopen_welcome_wizard(&mut self) {
        self.welcome_open = true;
        self.page = WorkspacePage::Scan;
    }

    pub(super) fn show_welcome_wizard(&mut self, ctx: &egui::Context) {
        if !self.welcome_open {
            return;
        }
        let mut dismiss_simple = false;
        let mut dismiss_full = false;
        let mut skip = false;
        let title = self.t("欢迎", "Welcome Wizard Panel");
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_min_width(360.0);
                // v3 #188/#240/#272/#275/#401: Start CTA + readable ① path on first open.
                // v3 #403: Start CTA names the first action; hover keeps full recipe.
                // v3 #540: Start CTA names Scan; hover owns authorize recipe.
                if ui
                    .button(
                        egui::RichText::new(self.t("① 开始扫描", "① Start Scan Session Action"))
                            .strong()
                            .size(16.0),
                    )
                    .on_hover_text(self.t(
                        "① 授权 → URL → 扫描",
                        "① authorize → URL → Scan",
                    ))
                    .clicked()
                {
                    dismiss_simple = true;
                }
                // v3 #544: one daily-loop line (authorize recipe stays on Start hover).
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(self.t(
                        "日常：① 扫描 · ② 发现分诊 · ③ 导出",
                        "Daily Path: ① Scan · ② Finding Triage · ③ Export Path",
                    ))
                    .small()
                    .color(super::super::theme::colors::TEXT_MUTED),
                );
                // v3 #240: language / Full / Skip under ···.
                ui.add_space(8.0);
                // v3 #214/#222/#240: one strong Start; language / Full / Skip under ···.
                ui.horizontal(|ui| {
                    ui.menu_button("···", |ui| {
                        ui.label(
                            egui::RichText::new(self.t("界面语言", "Interface Language Settings Panel"))
                                .small()
                                .color(super::super::theme::colors::TEXT_MUTED),
                        );
                        if ui
                            .selectable_label(matches!(self.language, Language::Zh), "中文")
                            .clicked()
                        {
                            self.language = Language::Zh;
                            self.persist_gui_prefs();
                            ui.close_menu();
                        }
                        if ui
                            .selectable_label(matches!(self.language, Language::En), "English")
                            .clicked()
                        {
                            self.language = Language::En;
                            self.persist_gui_prefs();
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui
                            .button(self.t("完整模式", "Full Operator Console Mode Option"))
                            .on_hover_text(self.t(
                                "完整模式 · 更多面板",
                                "Full Operator Console · More Panels Option",
                            ))
                            .clicked()
                        {
                            dismiss_full = true;
                            ui.close_menu();
                        }
                        if ui
                            .button(self.t("跳过欢迎", "Skip Welcome Wizard Panel"))
                            .on_hover_text(self.t(
                                "跳过欢迎（Esc）",
                                "Skip Welcome Wizard Panel (Esc)",
                            ))
                            .clicked()
                        {
                            skip = true;
                            ui.close_menu();
                        }
                    })
                    .response
                                        // v3 #568: content-specific ··· hover.
                    .on_hover_text(self.t("语言 · 完整 · 跳过欢迎", "Language · Full Mode · Skip Welcome Wizard Panel Menu"));
                });
            });
        if dismiss_simple {
            self.dismiss_welcome(true);
        } else if dismiss_full {
            self.dismiss_welcome(false);
        } else if skip {
            self.dismiss_welcome(self.ui_simple);
        }
    }

    pub(super) fn show_help_window(&mut self, ctx: &egui::Context) {
        if !self.help_window_open {
            return;
        }
        let title = self.help_title.clone();
        let body = self.help_body.clone();
        let mut close_clicked = false;
        let pos = self.help_popup_pos(ctx);

        let max_w = if self.ui_simple { 380.0 } else { 480.0 };
        let max_h = if self.ui_simple { 260.0 } else { 420.0 };
        egui::Area::new(egui::Id::new("feature_help_popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_max_width(max_w);
                    ui.horizontal(|ui| {
                        ui.strong(title.clone());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // v3 #907: F1 help close residual parity (no bare X EN-only chip).
                            if ui
                                .small_button(self.t("关闭", "Close"))
                                .on_hover_text(self.t(
                                    "关闭帮助面板",
                                    "Close Help Panel Action",
                                ))
                                .clicked()
                            {
                                close_clicked = true;
                            }
                        });
                    });
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .max_height(max_h)
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(body.clone()).size(14.0));
                        });
                    if self.ui_simple {
                        ui.add_space(4.0);
                        // v3 #549: secondary keys under fold; L closes log language (parity chrome).
                        egui::CollapsingHeader::new(self.t(
                            "更多快捷键",
                            "More Keyboard Shortcuts Panel",
                        ))
                        .default_open(false)
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(self.t(
                                    "1 总览 · 2 ① · 3 ② · 7 设置 · L 关闭事件日志 · Ctrl+Shift+E ③",
                                    "1 Dashboard · 2 ① · 3 ② · 7 Settings · L Closes Event Log Side Panel · Ctrl+Shift+E ③ Path",
                                ))
                                .small()
                                .color(super::super::theme::colors::TEXT_MUTED),
                            );
                        });
                    }
                });
            });
        self.help_window_open = !close_clicked;
    }

    pub(super) fn help_popup_pos(&self, ctx: &egui::Context) -> egui::Pos2 {
        let anchor = self
            .help_anchor_pos
            .unwrap_or_else(|| egui::pos2(24.0, 24.0));
        let screen = ctx.input(|i| i.screen_rect());
        let popup_size = if self.ui_simple {
            egui::vec2(400.0, 300.0)
        } else {
            egui::vec2(500.0, 460.0)
        };
        let margin = 8.0;
        let mut pos = anchor;

        if pos.x + popup_size.x > screen.right() - margin {
            pos.x = (anchor.x - popup_size.x - margin).max(screen.left() + margin);
        }
        if pos.y + popup_size.y > screen.bottom() - margin {
            pos.y = (screen.bottom() - popup_size.y - margin).max(screen.top() + margin);
        }
        if pos.y < screen.top() + margin {
            pos.y = screen.top() + margin;
        }

        pos
    }
}
