//! Threat package panel + modal window (.bltip supply chain).
use eframe::egui;

use super::super::super::widgets;
use super::super::App;
use crate::allowlist::{self, Allowlist};
use crate::detector::blacklist::{source_health_warning, BlacklistStore};
use crate::enterprise_source;

impl App {
    pub(in super::super) fn show_package_panel(&mut self, ui: &mut egui::Ui) {
        let store = BlacklistStore::load_local().unwrap_or_default();
        let status = store.status();
        let custom_count = store
            .entries
            .iter()
            .filter(|entry| entry.source == "custom")
            .count();
        let source_fed_count = store.entries.len().saturating_sub(custom_count);

        ui.heading(self.t(
            "本地威胁包",
            "Local Threat Intel Package Panel",
        ));
        ui.add_space(6.0);
        let update_label = if self.updating_rules {
            self.t("正在更新情报状态…", "Updating Threat Intel Package Status…")
        } else {
            self.t(
                "更新威胁包",
                "Update Threat Intel Package Action",
            )
        };
        // v3 #233: Update is sole strong; verify under ···.
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    !self.updating_rules,
                    egui::Button::new(egui::RichText::new(update_label).strong()),
                )
                .clicked()
            {
                self.start_rule_update();
            }
            // v3 #557: distinct verify actions; no duplicate Verify / broken path tip.
            ui.menu_button("···", |ui| {
                if ui
                    .button(self.t("校验本地包", "Verify Local Threat Intel Package Action"))
                    .on_hover_text(self.t(
                        "校验已加载威胁包",
                        "Verify Loaded Threat Intel Package Action",
                    ))
                    .clicked()
                {
                    self.verify_package_from_form(None);
                    ui.close_menu();
                }
                if ui
                    .button(self.t("校验路径包", "Verify Path Threat Intel Package Action"))
                    .on_hover_text(self.t(
                        "校验导入路径上的包",
                        "Verify Threat Intel Package at Import Path Action",
                    ))
                    .clicked()
                {
                    let path = self.package_import_path.trim().to_string();
                    if path.is_empty() {
                        self.package_message = self
                            .t("请填写导入路径", "Enter Threat Intel Package Import Path Action")
                            .to_string();
                    } else {
                        self.verify_package_from_form(Some(path));
                    }
                    ui.close_menu();
                }
            })
            .response
            .on_hover_text(self.t("校验包", "Verify Threat Intel Package Action"));
        });

        if !self.package_message.is_empty() {
            ui.add_space(6.0);
            ui.label(&self.package_message);
        }

        // v3 #279: dense package metadata under optional fold (Update stays primary).
        egui::CollapsingHeader::new(self.t(
            "包状态面板",
            "Threat Intel Package Status Panel",
        ))
        .default_open(false)
        .show(ui, |ui| {
            ui.label(format!(
                "{}: {}",
                self.t("包文件路径", "Threat Intel Package File Path Label"),
                status.data_file.display()
            ));
            ui.horizontal(|ui| {
                // v3 #594: Schema label readable (not bare Schema: cipher).
                ui.label(format!(
                    "{}: {}",
                    self.t("架构版本", "Threat Intel Package Schema Version Label"),
                    status.package_schema
                ));
                ui.separator();
                ui.label(format!(
                    "{}: {}",
                    self.t("最近更新状态", "Threat Intel Package Last Updated Status"),
                    widgets::format_local_time(status.last_updated, true)
                ));
            });
            // v3 #563: distinct status metrics (no dual Sources labels).
            ui.horizontal_wrapped(|ui| {
                ui.label(format!(
                    "{}: {}",
                    self.t("条目总数", "Total Threat Intel Package Entries Count"),
                    status.total_entries
                ));
                ui.separator();
                ui.label(format!(
                    "{}: {}",
                    self.t("来源条目", "Threat Intel Package Source Entries Count"),
                    source_fed_count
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
                    self.t("威胁源数", "Threat Intel Source Entry Count"),
                    status.sources
                ));
            });
            let type_summary = self.indicator_type_summary(&store);
            if !type_summary.is_empty() {
                ui.label(format!(
                    "{}: {}",
                    self.t("规则类型汇总", "Detection Rule Type Summary Panel"),
                    type_summary
                ));
            }
            ui.horizontal(|ui| {
                // v3 #594: missing hash daily language (not bare -); Signature present readable.
                let hash = status
                    .payload_sha256
                    .as_deref()
                    .map(|h| {
                        if h.len() > 16 {
                            format!("{}…", &h[..16])
                        } else {
                            h.to_string()
                        }
                    })
                    .unwrap_or_else(|| self.t("无", "N/A Status").to_string());
                ui.label(format!(
                    "{}: {}",
                    self.t("SHA-256", "SHA-256 Label"),
                    hash
                ));
                ui.separator();
                ui.label(format!(
                    "{}: {}",
                    self.t("包签名", "Threat Intel Package Signature Label"),
                    if status.signature_present {
                        status
                            .signature_alg
                            .as_deref()
                            .unwrap_or_else(|| self.t("有签名状态", "Threat Intel Package Signature Present Status"))
                    } else {
                        self.t("未签名状态", "Threat Intel Package Not Signed Status")
                    }
                ));
            });
        });

        ui.separator();
        // v3 #239: signing is optional recovery under a collapsed fold.
        egui::CollapsingHeader::new(self.t("包签名", "Threat Intel Package Signature Label"))
            .default_open(false)
            .show(ui, |ui| {
    ui.label(self.t(
                "HMAC",
                "HMAC",
            ));
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.package_signing_key_path)
                        .hint_text(r"C:\\secure\\tip-signing.key")
                        .desired_width(ui.available_width() - 180.0),
                );
                let require_label = self.t("包签名", "Threat Intel Package Signature Label");
                ui.checkbox(&mut self.package_require_signature, require_label);
            });
            });

        ui.separator();
        // v3 #239: import secondary to Update primary.
        egui::CollapsingHeader::new(self.t("导入威胁包", "Import Threat Intel Package Action"))
            .default_open(false)
            .show(ui, |ui| {
            // v3 #557: readable import helper (was truncated 入/I).
            ui.label(self.t(
                "导入路径",
                "Threat Intel Package Import Path Label",
            ));
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.package_import_path)
                        .hint_text("C:\\\\path\\\\blacklink-threat-intel.bltip")
                        .desired_width(ui.available_width() - 90.0),
                );
                if ui
                    .button(egui::RichText::new(self.t("导入威胁包", "Import Threat Intel Package Action")).strong())
                    .clicked()
                {
                    self.import_package_from_form();
                }
            });
            });

        ui.add_space(8.0);
        // v3 #239: export secondary to Update primary.
        egui::CollapsingHeader::new(self.t("导出威胁包", "Export Threat Intel Package Action"))
            .default_open(false)
            .show(ui, |ui| {
            // v3 #557: readable export helper (was truncated E).
            ui.label(self.t(
                "导出路径",
                "Threat Intel Package Export Path Label",
            ));
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.package_export_path)
                        .hint_text("blacklink-threat-intel.bltip")
                        .desired_width(ui.available_width() - 90.0),
                );
                if ui
                    .button(egui::RichText::new(self.t("导出威胁包", "Export Threat Intel Package Action")).strong())
                    .clicked()
                {
                    self.export_package_from_form();
                }
            });
            });

        ui.add_space(8.0);
        // v3 #239: enterprise sources optional advanced.
        egui::CollapsingHeader::new(self.t("企业源配置", "Enterprise Threat Intel Sources Panel"))
            .default_open(false)
            .show(ui, |ui| {
            // v3 #557: readable enterprise helper (was corrupted s→t).
            ui.label(self.t(
                "源配置路径",
                "Enterprise Source Config Path Label",
            ));
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.enterprise_source_config_path)
                        .hint_text("enterprise-sources.blsrc")
                        .desired_width(ui.available_width() - 120.0),
                );
                if ui
                    .button(self.t("导入企业源", "Import Enterprise Threat Intel Sources Action"))
                    .clicked()
                {
                    self.import_enterprise_sources_from_form();
                }
            });
            });

        ui.separator();
        // v3 #239: source health list starts collapsed under Update primary.
        egui::CollapsingHeader::new(self.t("威胁源健康", "Threat Intel Source Health Panel"))
            .default_open(false)
            .show(ui, |ui| {
    egui::ScrollArea::vertical()
                .max_height(190.0)
                .show(ui, |ui| {
                    if store.sources.is_empty() {
                        ui.label(self.t(
                            "无数据源状态",
                            "No Threat Intel Sources Yet Status",
                        ));
                    }

                    for source in &store.sources {
                        let source_name = self.source_display_name(&source.name);
                        let delta = source
                            .previous_entry_count
                            .map(|previous| source.entry_count as isize - previous as isize)
                            .map(|value| format!(" / delta {:+}", value))
                            .unwrap_or_default();
                        ui.horizontal(|ui| {
                            ui.label(format!("{} ({}{})", source_name, source.entry_count, delta));
                            ui.separator();
                            ui.label(widgets::format_local_time(source.updated_at, false));
                        });
                        if source.consecutive_failures > 0 {
                            ui.colored_label(
                                egui::Color32::YELLOW,
                                format!(
                                    "{}: {}",
                                    self.t("连续失败", "Threat Intel Source Consecutive Failures Count"),
                                    source.consecutive_failures
                                ),
                            );
                        }
                        if let Some(warning) = source_health_warning(source) {
                            ui.colored_label(
                                egui::Color32::YELLOW,
                                format!(
                                    "{}: {}",
                                    self.t("源健康状态", "Threat Intel Source Health Status"),
                                    warning
                                ),
                            );
                        }
                        if let Some(authority) = &source.authority {
                            // v3 #595: authority label readable (not bare A cipher).
                            ui.small(format!(
                                "{} {}",
                                self.t("权威源", "Authority Threat Intel Source Label"),
                                authority
                            ));
                        }
                        if let Some(url) = &source.url {
                            // v3 #595: URL label readable.
                            ui.small(format!(
                                "{}: {}",
                                self.t("源 URL", "Threat Intel Source URL Label"),
                                url
                            ));
                        }
                        ui.add_space(4.0);
                    }
                });
            });

    }

    pub(in super::super) fn show_package_window(&mut self, ctx: &egui::Context) {
        if !self.package_window_open {
            return;
        }
        let mut open = self.package_window_open;
        egui::Window::new(self.t("情报包", "Threat Intel Package Panel"))
            .open(&mut open)
            .default_size([super::super::super::widgets::DIALOG_WIDTH, super::super::super::widgets::DIALOG_HEIGHT])
            .min_size([super::super::super::widgets::DIALOG_WIDTH, super::super::super::widgets::DIALOG_HEIGHT])
            .max_size([super::super::super::widgets::DIALOG_WIDTH, super::super::super::widgets::DIALOG_HEIGHT])
            .resizable(false)
            .constrain(true)
            .show(ctx, |ui| {
                self.show_package_panel(ui);
            });
        self.package_window_open = open;
    }

    pub(in super::super) fn save_custom_rule_from_form(&mut self) {
        let domain = self.custom_domain.trim().to_string();
        if domain.is_empty() {
            // v3 #910: domain-empty validation residual (was truncated EN "D?").
            self.custom_message = self
                .t(
                    "域名不能为空状态",
                    "Custom Detection Rule Domain Required Status",
                )
                .to_string();
            return;
        }

        let description = if self.custom_description.trim().is_empty() {
            // v3 #910: default custom-rule description residual parity (ZH/EN).
            self.t("自定义规则", "Custom Detection Rule").to_string()
        } else {
            self.custom_description.trim().to_string()
        };

        let mut store = BlacklistStore::load_local().unwrap_or_default();
        let inserted = store.upsert_custom_entry(
            domain.clone(),
            self.custom_threat_type.clone(),
            self.custom_severity.clone(),
            description,
            self.custom_confidence,
        );

        match store.save_local() {
            Ok(_) => {
                self.custom_selected = Some(domain.clone());
                // v3 #597: rule save daily language (not Rule added cipher-only).
                let action = if inserted {
                    self.t("规则已添加状态", "Custom Detection Rule Added Status")
                } else {
                    self.t("规则已更新状态", "Custom Detection Rule Updated Status")
                };
                self.custom_message = format!("{action}: {domain}");
                self.add_log(self.custom_message.clone());
            }
            Err(e) => {
                self.custom_message = format!(
                    "{}: {e}",
                    self.t("规则保存未成功状态", "Custom Detection Rule Save Failed Status")
                );
                self.add_log(self.custom_message.clone());
            }
        }
    }

    pub(in super::super) fn delete_selected_custom_rule(&mut self) {
        let Some(domain) = self.custom_selected.clone() else {
            self.custom_message = self.t("请先选择一项。", "Select a Package Item First Action").to_string();
            return;
        };

        let mut store = BlacklistStore::load_local().unwrap_or_default();
        if store.remove_custom_entry(&domain) {
            match store.save_local() {
                Ok(_) => {
                    // v3 #597: rule delete daily language.
                    self.custom_message = format!(
                        "{}: {domain}",
                        self.t("已删除规则状态", "Deleted Custom Detection Rule Status")
                    );
                    self.add_log(self.custom_message.clone());
                    self.clear_custom_rule_form();
                }
                Err(e) => {
                    self.custom_message = format!(
                        "{}: {e}",
                        self.t("规则保存未成功状态", "Custom Detection Rule Save Failed Status")
                    );
                    self.add_log(self.custom_message.clone());
                }
            }
        } else {
            self.custom_message = format!(
                "{}: {domain}",
                self.t("未找到规则状态", "Custom Detection Rule Not Found Status")
            );
        }
    }

    pub(in super::super) fn clear_custom_rule_form(&mut self) {
        self.custom_domain.clear();
        self.custom_threat_type = "custom".to_string();
        self.custom_severity = "high".to_string();
        self.custom_description.clear();
        self.custom_confidence = 1.0;
        self.custom_selected = None;
    }

    pub(in super::super) fn effective_allowlist_path(&self) -> String {
        if self.allowlist_path.trim().is_empty() {
            allowlist::default_allowlist_path()
        } else {
            self.allowlist_path.trim().to_string()
        }
    }

    pub(in super::super) fn save_allowlist_entry_from_form(&mut self) {
        let value = self.allowlist_value.trim().to_string();
        if value.is_empty() {
            self.allowlist_message = self
                .t(
                    "白名单值不能为空状态",
                    "Host Allowlist Value Required Status",
                )
                .to_string();
            return;
        }

        let reason = if self.allowlist_reason.trim().is_empty() {
            "A+".to_string()
        } else {
            self.allowlist_reason.trim().to_string()
        };
        let expires_at = if self.allowlist_expires.trim().is_empty() {
            None
        } else {
            match chrono::DateTime::parse_from_rfc3339(self.allowlist_expires.trim()) {
                Ok(dt) => Some(dt.with_timezone(&chrono::Utc)),
                Err(e) => {
                    // v3 #597: expiration parse readable.
                    self.allowlist_message = format!(
                        "{}: {e}",
                        self.t("过期时间无效状态", "Invalid Host Allowlist Expiration Status")
                    );
                    return;
                }
            }
        };
        let path = self.effective_allowlist_path();
        let mut allowlist = Allowlist::load(&path).unwrap_or_else(|_| Allowlist::empty());
        allowlist.add_or_update_with(
            &value,
            &self.allowlist_mode,
            &reason,
            self.allowlist_owner.trim(),
            expires_at,
        );

        match allowlist.save(&path) {
            Ok(()) => {
                self.allowlist_selected = Some(value.clone());
                // v3 #597: allowlist save daily language.
                self.allowlist_message = format!(
                    "{}: {value}",
                    self.t("白名单已保存状态", "Host Allowlist Entry Saved Status")
                );
                self.add_log(self.allowlist_message.clone());
            }
            Err(e) => {
                self.allowlist_message = format!(
                    "{}: {e}",
                    self.t("白名单保存未成功状态", "Host Allowlist Entry Save Failed Status")
                );
                self.add_log(self.allowlist_message.clone());
            }
        }
    }

    pub(in super::super) fn delete_selected_allowlist_entry(&mut self) {
        let Some(value) = self.allowlist_selected.clone() else {
            self.allowlist_message = self.t("请先选择一项。", "Select a Package Item First Action").to_string();
            return;
        };

        let path = self.effective_allowlist_path();
        let mut allowlist = Allowlist::load(&path).unwrap_or_else(|_| Allowlist::empty());
        if allowlist.remove(&value) {
            match allowlist.save(&path) {
                Ok(()) => {
                    // v3 #597: allowlist delete daily language.
                    self.allowlist_message = format!(
                        "{}: {value}",
                        self.t("白名单已删除状态", "Host Allowlist Entry Deleted Status")
                    );
                    self.add_log(self.allowlist_message.clone());
                    self.clear_allowlist_form();
                }
                Err(e) => {
                    self.allowlist_message = format!(
                        "{}: {e}",
                        self.t("白名单保存未成功状态", "Host Allowlist Entry Save Failed Status")
                    );
                    self.add_log(self.allowlist_message.clone());
                }
            }
        } else {
            // v3 #595: allowlist miss readable (not bare Entry cipher).
            self.allowlist_message = format!(
                "{}: {}",
                self.t("无此白名单状态", "Host Allowlist Entry Not Found Status"),
                value
            );
        }
    }

    pub(in super::super) fn clear_allowlist_form(&mut self) {
        self.allowlist_value.clear();
        self.allowlist_mode = "allow".to_string();
        self.allowlist_reason.clear();
        self.allowlist_owner.clear();
        self.allowlist_expires.clear();
        self.allowlist_selected = None;
    }

    pub(in super::super) fn package_verify_options(
        &self,
    ) -> anyhow::Result<crate::detector::package_sign::PackageVerifyOptions> {
        use crate::detector::package_sign::{resolve_signing_key, PackageVerifyOptions};
        let key_path = self.package_signing_key_path.trim();
        let key = resolve_signing_key(if key_path.is_empty() {
            None
        } else {
            Some(key_path)
        })?;
        Ok(PackageVerifyOptions {
            signing_key: key,
            require_signature: self.package_require_signature,
        })
    }

    pub(in super::super) fn verify_package_from_form(&mut self, path: Option<String>) {
        let target =
            path.unwrap_or_else(|| BlacklistStore::data_file().to_string_lossy().to_string());
        match self
            .package_verify_options()
            .and_then(|opts| BlacklistStore::verify_package_file(&target, &opts))
        {
            Ok(report) => {
                // v3 #594: package verify daily language (not [OK]v… h… sOK cipher).
                let overall = if report.overall_ok {
                    self.t("通过状态", "Verify Pass Status")
                } else {
                    self.t("未通过状态", "Verify Fail Status")
                };
                let hash_s = if report.payload_hash_ok {
                    self.t("通过状态", "Verify Pass Status")
                } else {
                    self.t("未通过状态", "Verify Fail Status")
                };
                let sig = match report.signature_valid {
                    Some(true) => self.t("签名有效状态", "Threat Intel Package Signature Valid Status"),
                    Some(false) => self.t("签名无效状态", "Threat Intel Package Signature Invalid Status"),
                    None if report.signature_present => {
                        self.t("签名未核状态", "Threat Intel Package Signature Unchecked Status")
                    }
                    None => self.t("未签名状态", "Threat Intel Package Not Signed Status"),
                };
                self.package_message = format!(
                    "{} {} · {} {} · {} · {}",
                    self.t("校验包", "Verify Threat Intel Package Action"),
                    overall,
                    self.t("载荷哈希", "Threat Intel Package Payload Hash Label"),
                    hash_s,
                    sig,
                    target
                );
                if !report.notes.is_empty() {
                    self.package_message.push_str(" — ");
                    self.package_message.push_str(&report.notes.join("; "));
                }
                self.add_log(self.package_message.clone());
            }
            Err(e) => {
                // v3 #594: verify failure readable (not bare Verify err).
                self.package_message = format!(
                    "{}: {e}",
                    self.t("包校验未成功状态", "Threat Intel Package Verify Failed Status")
                );
                self.add_log(self.package_message.clone());
            }
        }
    }

    pub(in super::super) fn import_package_from_form(&mut self) {
        let path = self.package_import_path.trim().to_string();
        if path.is_empty() {
            self.package_message = self
                .t(
                    "选择导入包路径",
                    "Choose Threat Intel Package Import Path Action",
                )
                .to_string();
            return;
        }

        match self
            .package_verify_options()
            .and_then(|opts| BlacklistStore::import_from_file_with_options(&path, &opts))
        {
            Ok(verified) => {
                let imported_count = verified.store.entries.len();
                let mut local = BlacklistStore::load_local().unwrap_or_default();
                let before = local.entries.len();
                local.merge(verified.store);

                match local.save_local() {
                    Ok(_) => {
                        // v3 #594: import success daily language (not N · a→b · OK cipher).
                        let hash_s = if verified.report.payload_hash_ok {
                            self.t("通过状态", "Verify Pass Status")
                        } else {
                            self.t("未通过状态", "Verify Fail Status")
                        };
                        self.package_message = format!(
                            "{} {} · {} {}→{} · {} {}",
                            self.t("情报包已导入状态", "Threat Intel Package Imported Status"),
                            imported_count,
                            self.t("条目总数", "Total Threat Intel Package Entries Count"),
                            before,
                            local.entries.len(),
                            self.t("载荷哈希", "Threat Intel Package Payload Hash Label"),
                            hash_s
                        );
                        self.add_log(self.package_message.clone());
                    }
                    Err(e) => {
                        self.package_message = format!(
                            "{}: {e}",
                            self.t("情报包保存未成功状态", "Threat Intel Package Save Failed Status")
                        );
                        self.add_log(self.package_message.clone());
                    }
                }
            }
            Err(e) => {
                self.package_message = format!(
                    "{}: {e}",
                    self.t("情报包导入未成功状态", "Threat Intel Package Import Failed Status")
                );
                self.add_log(self.package_message.clone());
            }
        }
    }

    pub(in super::super) fn export_package_from_form(&mut self) {
        use crate::detector::package_sign::resolve_signing_key;

        let path = self.package_export_path.trim().to_string();
        if path.is_empty() {
            // v3 #594: empty export path readable (not bare Export).
            self.package_message = self
                .t("选择导出路径", "Choose Threat Intel Package Export Path Action")
                .to_string();
            return;
        }

        let key_path = self.package_signing_key_path.trim();
        let key_arg = if key_path.is_empty() {
            None
        } else {
            Some(key_path)
        };

        match resolve_signing_key(key_arg).and_then(|key| {
            let store = BlacklistStore::load_local()?;
            let count = store.entries.len();
            store.export_to_file_with_options(&path, key.as_deref())?;
            Ok((count, key.is_some()))
        }) {
            Ok((count, signed)) => {
                // v3 #594: export success daily language (not bare ns cipher).
                let sig_s = if signed {
                    "HMAC"
                } else {
                    self.t("未签名状态", "Threat Intel Package Not Signed Status")
                };
                self.package_message = format!(
                    "{} {} → {} · {}",
                    self.t("情报包导出已完成状态", "Threat Intel Package Export Complete Status"),
                    count,
                    path,
                    sig_s
                );
                self.add_log(self.package_message.clone());
            }
            Err(e) => {
                self.package_message = format!(
                    "{}: {e}",
                    self.t("情报包导出未成功状态", "Threat Intel Package Export Failed Status")
                );
                self.add_log(self.package_message.clone());
            }
        }
    }

    pub(in super::super) fn import_enterprise_sources_from_form(&mut self) {
        let path = self.enterprise_source_config_path.trim().to_string();
        if path.is_empty() {
            self.package_message = self.t("先填企业源路径", "Enter Enterprise Threat Source Path First Action").to_string();
            return;
        }

        let rt = match tokio::runtime::Runtime::new() {
            Ok(rt) => rt,
            Err(e) => {
                // v3 #595: runtime failure readable (not bare Runtime error).
                self.package_message = format!(
                    "{}: {e}",
                    self.t("运行时启动未成功状态", "Threat Intel Package Runtime Start Failed Status")
                );
                return;
            }
        };

        match rt.block_on(enterprise_source::fetch_enterprise_entries(&path)) {
            Ok(fetched) => {
                let mut store = BlacklistStore::load_local().unwrap_or_default();
                let mut total = 0usize;
                for (source_name, entries) in fetched {
                    total += store.replace_enterprise_source_entries(&source_name, entries);
                }

                match store.save_local() {
                    Ok(()) => {
                        // v3 #597: enterprise import daily language.
                        self.package_message = format!(
                            "{}: {total}",
                            self.t("企业源已导入状态", "Enterprise Threat Intel Sources Imported Status")
                        );
                        self.add_log(self.package_message.clone());
                    }
                    Err(e) => {
                        self.package_message = format!(
                            "{}: {e}",
                            self.t("企业源保存未成功状态", "Enterprise Threat Intel Source Save Failed Status")
                        );
                        self.add_log(self.package_message.clone());
                    }
                }
            }
            Err(e) => {
                self.package_message = format!(
                    "{}: {e}",
                    self.t("企业源导入未成功状态", "Enterprise Threat Intel Source Import Failed Status")
                );
                self.add_log(self.package_message.clone());
            }
        }
    }
}
