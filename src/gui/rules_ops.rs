//! Threat package bootstrap / online update worker helpers.
use super::{App, Language, ScanUpdate};
use crate::detector::blacklist::BlacklistStore;

impl App {

    pub(super) fn start_initial_rule_bootstrap(&mut self) {
        self.updating_rules = true;
        self.status_level = super::super::theme::StatusLevel::Busy;
        self.status_message = self
            .t(
                "正在更新规则状态…",
                "Updating Detection Rules Status…",
            )
            .to_string();
        self.package_message = self
            .t(
                "正在更新规则状态…",
                "Updating Detection Rules Status…",
            )
            .to_string();
        self.add_log(self.t("更新规则状态中…", "Updating Detection Rule Pack Status…").to_string());

        let tx = self.tx.clone();
        // v3 #901: rule bootstrap runtime Status residual parity (ZH/EN).
        let language = self.language;
        std::thread::spawn(move || {
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    let error = match language {
                        Language::Zh => format!("检测规则运行时启动失败状态：{}", e),
                        Language::En => {
                            format!("Detection Rules Runtime Start Failed Status: {}", e)
                        }
                    };
                    let _ = tx.send(ScanUpdate::RuleUpdateError {
                        automatic: true,
                        error,
                    });
                    return;
                }
            };

            match rt.block_on(async {
                let mut store = BlacklistStore::load_local().unwrap_or_default();
                store.update_from_remote().await
            }) {
                Ok(result) => {
                    let _ = tx.send(ScanUpdate::RuleUpdateFinished {
                        automatic: true,
                        success: result.success,
                        sources_updated: result.sources_updated,
                        errors: result.errors,
                    });
                }
                Err(e) => {
                    let _ = tx.send(ScanUpdate::RuleUpdateError {
                        automatic: true,
                        error: e.to_string(),
                    });
                }
            }
        });
    }

    pub(super) fn start_rule_update(&mut self) {
        if self.updating_rules {
            self.add_log(
                self.t(
                    "威胁检测规则库更新中状态…",
                    "Updating Detection Rules Status…",
                )
                .to_string(),
            );
            return;
        }

        self.updating_rules = true;
        self.status_level = super::super::theme::StatusLevel::Busy;
        self.status_message = self
            .t(
                "正在更新规则状态…",
                "Updating Detection Rules Status…",
            )
            .to_string();
        self.package_message = self.t("规则更新状态中…", "Updating Detection Rule Pack Status…").to_string();
        self.add_log(self.t("开始更新规则库状态…", "Starting Detection Rule Pack Update Status…").to_string());

        let tx = self.tx.clone();
        // v3 #901: rule update runtime Status residual parity (ZH/EN).
        let language = self.language;
        std::thread::spawn(move || {
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    let error = match language {
                        Language::Zh => format!("检测规则运行时启动失败状态：{}", e),
                        Language::En => {
                            format!("Detection Rules Runtime Start Failed Status: {}", e)
                        }
                    };
                    let _ = tx.send(ScanUpdate::RuleUpdateError {
                        automatic: false,
                        error,
                    });
                    return;
                }
            };

            match rt.block_on(async {
                let mut store = BlacklistStore::load_local().unwrap_or_default();
                store.update_from_remote().await
            }) {
                Ok(result) => {
                    let _ = tx.send(ScanUpdate::RuleUpdateFinished {
                        automatic: false,
                        success: result.success,
                        sources_updated: result.sources_updated,
                        errors: result.errors,
                    });
                }
                Err(e) => {
                    let _ = tx.send(ScanUpdate::RuleUpdateError {
                        automatic: false,
                        error: e.to_string(),
                    });
                }
            }
        });
    }
}

