//! Scan advanced controls (policy_audit / CLI long-flag parity).
//! Progressive disclosure: advanced topics start collapsed (Render / DNS /
//! External / Baseline / Packs / Heuristics) so full-console expand is calm.
// v3 #385/#386/#387/#388/#389/#390/#391/#392/#393/#394/#395/#396/#397/#398/#399/#400/#401: empty-state path consistency.
use eframe::egui;

use super::super::App;

impl App {
    pub(in super::super) fn show_scan_advanced_settings(&mut self, ui: &mut egui::Ui) {
        // v3 #249/#265: advanced topic controls first; map notes after primary topics.
        // v3 #559: advanced knobs own hover tips (no peer ! feature_help wall).
        // --- Render JS ---
        egui::CollapsingHeader::new(self.t("页面渲染", "Page Render Timeout Settings Panel"))
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let render_label = self.t("页面渲染", "Page Render Timeout Settings Panel");
                    ui.checkbox(&mut self.render_js, render_label)
                    .on_hover_text(self.t(
                        "可选无头 JS（较慢）",
                        "Headless JS (Slower) Option",
                    ));
                });
                ui.horizontal(|ui| {
                    ui.label(self.t("渲染超时(秒):", "Page Render Timeout Seconds Label:"))
                        .on_hover_text(self.t("等待渲染秒数", "Page Render Wait (s) Label"));
                    ui.add(egui::DragValue::new(&mut self.render_timeout).range(3..=60))
                        .on_hover_text(self.t("等待渲染秒数", "Page Render Wait (s) Label"));
                    ui.label(self.t("秒", "Timeout Seconds Unit Label"));
                });
                // v3 #559: nested CLI tip folds removed; hover owns education.
            });

        ui.add_space(8.0);

        // --- DNS ---
        egui::CollapsingHeader::new(self.t("DNS 解析", "DNS Resolve Settings Panel"))
            .default_open(false)
            .show(ui, |ui| {
            ui.horizontal(|ui| {
                let dns_label = self.t("DNS 解析", "DNS Resolve Settings Panel");
                ui.checkbox(&mut self.enable_dns_resolution, dns_label)
                    .on_hover_text(self.t(
                        "解析目标主机",
                        "Resolve Hostnames Option",
                    ));
            });
            ui.horizontal(|ui| {
                ui.label(self.t("DNS 超时(秒):", "DNS Resolve Timeout Seconds Label:"));
                ui.add(egui::DragValue::new(&mut self.dns_timeout).range(1..=30));
                ui.label(self.t("秒", "Timeout Seconds Unit Label"));
                ui.add_space(8.0);
                ui.label(self.t("DNS 次数上限:", "Max DNS Lookup Count:"));
                ui.add(egui::DragValue::new(&mut self.max_dns_lookups).range(0..=50000))
                    .on_hover_text(self.t(
                        "DNS 解析次数上限",
                        "Max DNS Resolve Count",
                    ));
            });
                // v3 #559: nested CLI tip folds removed; hover owns education.
        });

        ui.add_space(8.0);

        // --- External redirect / SSRF guard ---
        // v3 #408: redirect fold title readable.
        egui::CollapsingHeader::new(self.t("跳转探测", "Redirect Probe Settings Panel"))
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let verify_label = self.t("验证跳转", "Verify External Redirect Probe Option");
                    ui.checkbox(&mut self.verify_external_redirects, verify_label)
                    .on_hover_text(self.t(
                        "探测最终跳转",
                        "Probe Final Redirects Option",
                    ));
                });
                ui.horizontal(|ui| {
                    let private_label = self.t(
                        "阻止私网/内网",
                        "Block Private Redirect Option",
                    );
                    ui.checkbox(&mut self.block_private_redirects, private_label)
                    .on_hover_text(self.t(
                        "跳过私网/内网目标提示",
                        "Skip Private/Internal Targets Hint",
                    ));
                });
                ui.horizontal(|ui| {
                    ui.label(self.t("探测超时(秒):", "Redirect Probe Timeout Seconds Label:"));
                    ui.add(
                        egui::DragValue::new(&mut self.external_verify_timeout).range(1..=30),
                    );
                    ui.label(self.t("秒", "Timeout Seconds Unit Label"));
                    ui.add_space(8.0);
                    ui.label(self.t("外链探测上限:", "External Redirect Probe Limit Count:"));
                    ui.add(
                        egui::DragValue::new(&mut self.max_external_verifications)
                            .range(0..=10000),
                    )
                    .on_hover_text(self.t(
                        "每页探测上限",
                        "Outbound Probe Cap / Page Label",
                    ));
                });
                if self.updating_rules {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(self.t(
                            "规则更新中状态…",
                            "Updating Detection Rules Status…",
                        ));
                    });
                }
                // v3 #559: nested CLI tip folds removed; hover owns education.
            });

        ui.add_space(8.0);

        // --- Baseline & allowlist ---
        egui::CollapsingHeader::new(self.t("扫描基线", "Scan Baseline Settings Panel"))
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(self.t("对比基线路径:", "Baseline Compare File Path Label:"));
                    ui.add_sized(
                        [260.0, 22.0],
                        egui::TextEdit::singleline(&mut self.baseline_compare_path)
                            .hint_text("site-baseline.blbase"),
                    )
                    .on_hover_text(self.t(
                        "与已存基线对比提示",
                        "Diff Against Saved Baseline Hint",
                    ));
                });
                ui.horizontal(|ui| {
                    ui.label(self.t("保存基线路径:", "Scan Baseline Save File Path Label:"));
                    ui.add_sized(
                        [260.0, 22.0],
                        egui::TextEdit::singleline(&mut self.baseline_save_path)
                            .hint_text("site-baseline.blbase"),
                    )
                    .on_hover_text(self.t(
                        "写入 .blbase 基线提示",
                        "Write .blbase Scan Baseline Hint",
                    ));
                });
                ui.horizontal(|ui| {
                    ui.label(self.t("白名单路径:", "Host Allowlist File Path Label:"));
                    ui.add_sized(
                        [540.0, 22.0],
                        egui::TextEdit::singleline(&mut self.allowlist_path)
                            .hint_text("allowlist.blallow"),
                    )
                    .on_hover_text(self.t(
                        "信任主机保持静默提示",
                        "Trusted Hosts Stay Quiet Hint",
                    ));
                });
                // v3 #559: nested CLI tip folds removed; hover owns education.
            });

        ui.add_space(8.0);

        // --- Detection packs (detection-as-data) ---
        // v3 #408: detection pack fold title readable.
        egui::CollapsingHeader::new(self.t("规则包", "Detection Rule Packs List Panel"))
            .default_open(false)
            .show(ui, |ui| {
                // v3 #268: path fields + catalog first; strategy/path notes after controls.
                ui.horizontal(|ui| {
                    ui.label(self.t("提取包路径:", "Extract Detection Pack Path Label:"));
                    ui.add_sized(
                        [540.0, 22.0],
                        egui::TextEdit::singleline(&mut self.extract_pack_paths).hint_text(
                            "examples/extract-packs/multi-stack-ir-peels.json",
                        ),
                    )
                    .on_hover_text(self.t(
                        "JSON 提取规则包",
                        "JSON Extract Packs (CLI --extract-pack) Label",
                    ));
                });

                self.show_pack_catalog_picker(ui, true, false);
                // v3 #527: pack_catalog owns tip; advanced section has no peer Tips fold.

            });

        ui.add_space(8.0);

        // --- Heuristics ---
        // v3 #408: heuristics fold title readable.
        egui::CollapsingHeader::new(self.t("启发式检测", "Heuristic Detection Settings Panel"))
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let h_label = self.t("启发式检测", "Heuristic Detection Settings Panel");
                    ui.checkbox(&mut self.enable_heuristic, h_label)
                    .on_hover_text(self.t(
                        "启发式开关",
                        "Toggle Heuristics Heading",
                    ));
                });
                ui.horizontal(|ui| {
                    ui.label(self.t("启用模块", "Enabled Heuristic Modules List Label"));
                    // v3 #909: module placeholder residual parity (precompute; technical sample).
                    let enable_modules_hint = self.t("all|tld", "all|tld");
                    ui.add_sized(
                        [360.0, 22.0],
                        egui::TextEdit::singleline(&mut self.heuristic_modules)
                            .hint_text(enable_modules_hint),
                    )
                    .on_hover_text(self.t(
                        "all 或逗号分隔模块提示",
                        "All or Comma-Separated Modules Hint",
                    ));
                });
                ui.horizontal(|ui| {
                    ui.label(self.t("禁用模块", "Disabled Heuristic Modules List Label"));
                    // v3 #909: drop EN-only e.g. bleed; technical module-name sample.
                    let disable_modules_hint =
                        self.t("high_entropy,suspicious_keywords", "high_entropy,suspicious_keywords");
                    ui.add_sized(
                        [360.0, 22.0],
                        egui::TextEdit::singleline(&mut self.disable_heuristic_modules)
                            .hint_text(disable_modules_hint),
                    )
                    .on_hover_text(self.t(
                        "关闭指定模块提示",
                        "Disable Named Modules Hint",
                    ));
                });
                ui.horizontal(|ui| {
                    ui.label(self.t("启发式包路径", "Heuristic Detection Pack Paths List Label"));
                    ui.add_sized(
                        [540.0, 22.0],
                        egui::TextEdit::singleline(&mut self.heuristic_pack_paths)
                            .hint_text("examples/heuristic-packs/demo-seo-keywords.json"),
                    )
                    .on_hover_text(self.t(
                        "可选风险包",
                        "Optional Heuristic Risk Packs Heading",
                    ));
                });
                
                ui.horizontal(|ui| {
                    ui.label(self.t("签名密钥路径:", "Detection Pack Signing Key Path Label:"));
                    ui.add_sized(
                        [360.0, 22.0],
                        egui::TextEdit::singleline(&mut self.heuristic_pack_signing_key_path)
                            .password(true)
                            .hint_text("C:\\secure\\hpack.key"),
                    );
                    let req_label = self.t("要求签名", "Require Detection Pack Signature Option");
                    ui.checkbox(&mut self.heuristic_pack_require_signature, req_label)
                    .on_hover_text(self.t(
                        "HMAC 可选 · 本机密钥提示",
                        "HMAC Optional · Local Key Hint",
                    ));
                });
                // v3 #559: signature education on control hover (no peer ! wall).
            });
        // v3 #512: no footer map tip — advanced topics already optional folds.
    }
}
