//! Built-in Detection-as-Data pack catalog for GUI quick-fill (v3).
//! Single source of truth for Dashboard / Intel / Scan advanced pickers.
use eframe::egui;

use super::super::super::widgets;
use super::super::super::theme::colors;
use super::super::{App, WorkspacePage};
use crate::profile::ProfileKind;

#[derive(Clone, Copy)]
pub(super) struct PackEntry {
    pub id: &'static str,
    pub label_zh: &'static str,
    pub label_en: &'static str,
    pub path: &'static str,
}

pub(super) const EXTRACT_PACKS: &[PackEntry] = &[
    PackEntry {
        id: "multi-stack-ir-peels",
        label_zh: "企业多栈",
        label_en: "Multi-stack IR",
        path: "examples/extract-packs/multi-stack-ir-peels.json",
    },
    PackEntry {
        id: "web-compromise-sinks",
        label_zh: "Web 入侵",
        label_en: "Web Compromise",
        path: "examples/extract-packs/web-compromise-sinks.json",
    },
    PackEntry {
        id: "cms-seo-inject-sinks",
        label_zh: "CMS/SEO",
        label_en: "CMS/SEO Inject",
        path: "examples/extract-packs/cms-seo-inject-sinks.json",
    },
    PackEntry {
        id: "supply-chain-script-sinks",
        label_zh: "供应链脚本",
        label_en: "Supply-Chain Scripts",
        path: "examples/extract-packs/supply-chain-script-sinks.json",
    },
    PackEntry {
        id: "redirect-obfuscation-sinks",
        label_zh: "跳转混淆",
        label_en: "Redirect Obfuscation",
        path: "examples/extract-packs/redirect-obfuscation-sinks.json",
    },
    PackEntry {
        id: "websocket-worker-sinks",
        label_zh: "实时/Worker",
        label_en: "WebSocket/Worker",
        path: "examples/extract-packs/websocket-worker-sinks.json",
    },
    PackEntry {
        id: "tracking-beacon-sinks",
        label_zh: "追踪信标",
        label_en: "Tracking Beacon",
        path: "examples/extract-packs/tracking-beacon-sinks.json",
    },
    PackEntry {
        id: "mail-phish-sinks",
        label_zh: "邮件钓鱼",
        label_en: "Mail/Phish",
        path: "examples/extract-packs/mail-phish-sinks.json",
    },
    PackEntry {
        id: "media-embed-sinks",
        label_zh: "媒体嵌入",
        label_en: "Media Embed",
        path: "examples/extract-packs/media-embed-sinks.json",
    },
    PackEntry {
        id: "remote-access-sinks",
        label_zh: "远程接入",
        label_en: "Remote Access",
        path: "examples/extract-packs/remote-access-sinks.json",
    },
    PackEntry {
        id: "k8s-service-mesh-sinks",
        label_zh: "K8s/服务网格",
        label_en: "K8s/Service Mesh",
        path: "examples/extract-packs/k8s-service-mesh-sinks.json",
    },
    PackEntry {
        id: "message-queue-sinks",
        label_zh: "队列",
        label_en: "MQ",
        path: "examples/extract-packs/message-queue-sinks.json",
    },
    PackEntry {
        id: "secrets-manager-sinks",
        label_zh: "密钥管理",
        label_en: "Secrets Manager",
        path: "examples/extract-packs/secrets-manager-sinks.json",
    },
    PackEntry {
        id: "db-admin-sinks",
        label_zh: "数据库",
        label_en: "DB Admin",
        path: "examples/extract-packs/db-admin-sinks.json",
    },
    PackEntry {
        id: "demo-seo-sinks",
        label_zh: "SEO 演示",
        label_en: "SEO Demo",
        path: "examples/extract-packs/demo-seo-sinks.json",
    },
];

pub(super) const HEURISTIC_PACKS: &[PackEntry] = &[
    PackEntry {
        id: "ir-url-indicators",
        label_zh: "IR URL 指标",
        label_en: "IR URL Indicators",
        path: "examples/heuristic-packs/ir-url-indicators.json",
    },
    PackEntry {
        id: "malware-delivery-paths",
        label_zh: "恶意投递",
        label_en: "Malware Delivery",
        path: "examples/heuristic-packs/malware-delivery-paths.json",
    },
    PackEntry {
        id: "oa-erp-exposure",
        label_zh: "OA/ERP",
        label_en: "OA/ERP Exposure",
        path: "examples/heuristic-packs/oa-erp-exposure.json",
    },
    PackEntry {
        id: "cloud-console-exposure",
        label_zh: "云控制台",
        label_en: "Cloud Console",
        path: "examples/heuristic-packs/cloud-console-exposure.json",
    },
    PackEntry {
        id: "dev-debug-exposure",
        label_zh: "开发调试",
        label_en: "Dev/Debug",
        path: "examples/heuristic-packs/dev-debug-exposure.json",
    },
    PackEntry {
        id: "ci-cd-registry-exposure",
        label_zh: "CI/CD 注册表",
        label_en: "CI/CD Registry",
        path: "examples/heuristic-packs/ci-cd-registry-exposure.json",
    },
    PackEntry {
        id: "secret-config-exposure",
        label_zh: "密钥配置",
        label_en: "Secret/Config",
        path: "examples/heuristic-packs/secret-config-exposure.json",
    },
    PackEntry {
        id: "identity-sso-exposure",
        label_zh: "身份/SSO",
        label_en: "Identity/SSO",
        path: "examples/heuristic-packs/identity-sso-exposure.json",
    },
    PackEntry {
        id: "observability-ui-exposure",
        label_zh: "可观测性 UI",
        label_en: "Observability UI",
        path: "examples/heuristic-packs/observability-ui-exposure.json",
    },
    PackEntry {
        id: "backup-storage-exposure",
        label_zh: "备份存储",
        label_en: "Backup/Storage",
        path: "examples/heuristic-packs/backup-storage-exposure.json",
    },
    PackEntry {
        id: "mq-broker-exposure",
        label_zh: "MQ 代理暴露",
        label_en: "MQ Broker Exposure",
        path: "examples/heuristic-packs/mq-broker-exposure.json",
    },
    PackEntry {
        id: "vault-secrets-exposure",
        label_zh: "Vault/密钥库",
        label_en: "Vault/Secrets",
        path: "examples/heuristic-packs/vault-secrets-exposure.json",
    },
    PackEntry {
        id: "db-console-exposure",
        label_zh: "DB 控制台暴露",
        label_en: "DB Console Exposure",
        path: "examples/heuristic-packs/db-console-exposure.json",
    },
    PackEntry {
        id: "demo-seo-keywords",
        label_zh: "SEO 演示",
        label_en: "SEO Demo",
        path: "examples/heuristic-packs/demo-seo-keywords.json",
    },
];



/// Short analyst-facing summary of configured pack path lists (count + stems).
pub(in super::super) fn pack_paths_summary(paths: &[String], max_names: usize) -> String {
    if paths.is_empty() {
        return "0".to_string();
    }
    let names: Vec<String> = paths
        .iter()
        .take(max_names)
        .map(|p| {
            std::path::Path::new(p)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(p.as_str())
                .to_string()
        })
        .collect();
    let extra = paths.len().saturating_sub(names.len());
    if extra > 0 {
        format!("{}[{}+{}]", paths.len(), names.join(","), extra)
    } else {
        format!("{}[{}]", paths.len(), names.join(","))
    }
}

#[derive(Clone, Copy)]
pub(in super::super) enum PackScenario {
    IrBaseline,
    SupplyChain,
    CloudOps,
    SecretsIdentity,
    MediaBeacon,
    RemoteBackup,
    K8sObservability,
    MessageQueue,
    SecretsVault,
    DbConsole,
}


/// SOC playbook tips for Dashboard / Intel scenario-launch chips (excludes IR baseline primary CTA).
pub(in super::super) fn scenario_launch_chip_tips() -> &'static [(PackScenario, &'static str, &'static str)] {
    &[
        (
            PackScenario::SupplyChain,
            "供应链脚本 + CI/CD 注册表",
            "supply-chain scripts + CI/CD registry",
        ),
        (
            PackScenario::CloudOps,
            "跳转混淆 + 云控制台",
            "redirect obfuscation + cloud console",
        ),
        (
            PackScenario::SecretsIdentity,
            "邮件钓鱼 + 身份/SSO",
            "mail phishing + identity/SSO",
        ),
        (
            PackScenario::MediaBeacon,
            "媒体嵌入 + 开发调试",
            "media + debug",
        ),
        (
            PackScenario::RemoteBackup,
            "远程接入 + 备份存储",
            "remote + backup",
        ),
        (
            PackScenario::K8sObservability,
            "K8s/网格 + 可观测 UI",
            "k8s/mesh + observability UI",
        ),
        (
            PackScenario::MessageQueue,
            "消息队列 + MQ 代理暴露",
            "message queue + broker exposure",
        ),
        (
            PackScenario::SecretsVault,
            "密钥/Vault 暴露",
            "secrets / vault exposure",
        ),
        (
            PackScenario::DbConsole,
            "DB 管理台暴露",
            "db-admin console",
        ),
    ]
}


impl App {
    /// Compact Detection-as-Data pack picker (combo + clear + IR recommended).
    /// Replaces long horizontal_wrapped button rows as pack count grows.
    pub(in super::super) fn show_pack_catalog_picker(
        &mut self,
        ui: &mut egui::Ui,
        show_ir_recommended: bool,
        show_open_scan: bool,
    ) {
        ui.horizontal_wrapped(|ui| {
            if show_ir_recommended {
                // v3 #233: IR recommended is the sole strong pack action beside combos.
                if ui
                    .button(
                        egui::RichText::new(self.t("应用规则包", "Apply Detection Packs Action"))
                            .strong(),
                    )
                    .on_hover_text(self.t("Web 入侵 + IR URL", "Web Compromise + IR URL Detection Packs Hover"))
                    .clicked()
                {
                    self.apply_pack_scenario(PackScenario::IrBaseline);
                }
            }

            // Scenario presets (SOC playbooks)
            egui::ComboBox::from_id_salt("pack_catalog_scenario")
                .selected_text(self.t("场景…", "Detection Scenario Menu…"))
                .width(140.0)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(false, self.t("IR 基线", "IR Baseline Detection Pack Option"))
                        .on_hover_text(self.t("Web 入侵 + IR URL", "Web Compromise + IR URL Detection Packs Hover"))
                        .clicked()
                    {
                        self.apply_pack_scenario(PackScenario::IrBaseline);
                    }
                    if ui
                        .selectable_label(false, self.t("供应链", "Supply Chain Detection Packs Chip"))
                        .on_hover_text(self.t("供应链 + CI/CD", "Supply Chain + CI/CD Detection Packs Hover"))
                        .clicked()
                    {
                        self.apply_pack_scenario(PackScenario::SupplyChain);
                    }
                    if ui
                        .selectable_label(false, self.t("云运维", "Cloud Ops Detection Packs Chip"))
                        .on_hover_text(self.t("跳转 + 云运维", "Redirect + Cloud Ops Detection Packs Hover"))
                        .clicked()
                    {
                        self.apply_pack_scenario(PackScenario::CloudOps);
                    }
                    if ui
                        .selectable_label(false, self.t("密钥/身份", "Secrets Identity Detection Packs Chip"))
                        .on_hover_text(self.t("邮件相关包", "Mail Secrets Identity Detection Packs Hover"))
                        .clicked()
                    {
                        self.apply_pack_scenario(PackScenario::SecretsIdentity);
                    }
                    if ui
                        .selectable_label(false, self.t("媒体", "Media Beacon Detection Packs Chip"))
                        .on_hover_text(self.t("媒体 + 调试", "Media + Debug Beacon Detection Packs Hover"))
                        .clicked()
                    {
                        self.apply_pack_scenario(PackScenario::MediaBeacon);
                    }
                    if ui
                        .selectable_label(false, self.t("备份", "Remote Backup Detection Packs Chip"))
                        .on_hover_text(self.t("远程 + 备份", "Remote + Backup Detection Packs Hover"))
                        .clicked()
                    {
                        self.apply_pack_scenario(PackScenario::RemoteBackup);
                    }
                    if ui
                        .selectable_label(false, self.t("K8s", "K8s Observability Detection Packs Chip"))
                        .on_hover_text(self.t("K8s + 可观测", "K8s + Observability Detection Packs Hover"))
                        .clicked()
                    {
                        self.apply_pack_scenario(PackScenario::K8sObservability);
                    }
                    if ui
                        .selectable_label(false, self.t("消息队列", "Message Queue Detection Packs Chip"))
                        .on_hover_text(self.t("消息队列包", "Message Queue Detection Packs Hover"))
                        .clicked()
                    {
                        self.apply_pack_scenario(PackScenario::MessageQueue);
                    }
                    if ui
                        .selectable_label(false, self.t("密钥/身份", "Secrets Identity Detection Packs Chip"))
                        .on_hover_text(self.t("密钥库包", "Secrets Vault Detection Packs Hover"))
                        .clicked()
                    {
                        self.apply_pack_scenario(PackScenario::SecretsVault);
                    }
                    if ui
                        .selectable_label(false, self.t("数据库", "DB Console Detection Packs Chip"))
                        .on_hover_text(self.t("数据库管理包", "DB Admin Console Detection Packs Hover"))
                        .clicked()
                    {
                        self.apply_pack_scenario(PackScenario::DbConsole);
                    }
                });

            // Extract combo
            let extract_label = self.current_extract_pack_label();
            egui::ComboBox::from_id_salt("pack_catalog_extract")
                .selected_text(format!(
                    "{}: {}",
                    self.t("提取包", "Extract Detection Pack Selection Panel"),
                    extract_label
                ))
                .width(220.0)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(self.extract_pack_paths.trim().is_empty(), self.t("未选包状态", "No Detection Pack Selected Yet Status"))
                        .clicked()
                    {
                        self.extract_pack_paths.clear();
                    }
                    for entry in EXTRACT_PACKS {
                        let selected = self.extract_pack_paths.trim() == entry.path;
                        let label = self.t(entry.label_zh, entry.label_en);
                        if ui.selectable_label(selected, label).on_hover_text(entry.path).clicked()
                        {
                            self.extract_pack_paths = entry.path.to_string();
                        }
                    }
                });

            // Heuristic combo
            let heur_label = self.current_heuristic_pack_label();
            egui::ComboBox::from_id_salt("pack_catalog_heuristic")
                .selected_text(format!(
                    "{}: {}",
                    self.t("启发式包", "Heuristic Detection Pack Selection Panel"),
                    heur_label
                ))
                .width(220.0)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(
                            self.heuristic_pack_paths.trim().is_empty(),
                            self.t("未选包状态", "No Detection Pack Selected Yet Status"),
                        )
                        .clicked()
                    {
                        self.heuristic_pack_paths.clear();
                    }
                    for entry in HEURISTIC_PACKS {
                        let selected = self.heuristic_pack_paths.trim() == entry.path;
                        let label = self.t(entry.label_zh, entry.label_en);
                        if ui.selectable_label(selected, label).on_hover_text(entry.path).clicked()
                        {
                            self.heuristic_pack_paths = entry.path.to_string();
                        }
                    }
                });

            // v3 #233: clear / open-scan are recovery under ··· (combos stay primary chrome).
            ui.menu_button("···", |ui| {
                if ui.button(self.t("清空包路径", "Clear Detection Pack Paths Action")).clicked() {
                    self.extract_pack_paths.clear();
                    self.heuristic_pack_paths.clear();
                    ui.close_menu();
                }
                if show_open_scan {
                    if ui
                        .button(self.t("高级包", "Advanced Detection Packs Menu"))
                        .clicked()
                    {
                        self.advanced_settings_expanded = true;
                        self.page = WorkspacePage::Scan;
                        ui.close_menu();
                    }
                }
            })
            .response
            // v3 #529: pack tip on ··· hover for simple + full.
            .on_hover_text(self.t(
                "规则包可选 · 日常 ①",
                "Packs Optional · Start ① Path",
            ));
        });

        // v3 #529: ··· hover owns pack tip for simple + full (no Tips fold).
    }


    /// Apply a named SOC scenario (paired extract + heuristic packs).

    /// Apply scenario packs + Incident profile and open Scan (advanced expanded).

    /// Shared SOC scenario-launch chip row (Dashboard / Intel parity).
    pub(in super::super) fn show_scenario_launch_chips(&mut self, ui: &mut egui::Ui) {
        // v3 #275: chips first (action), muted caption after (education).
        ui.horizontal_wrapped(|ui| {
            for (sc, tip_zh, tip_en) in scenario_launch_chip_tips() {
                if ui
                    .small_button(self.pack_scenario_label(*sc))
                    .on_hover_text(self.t(tip_zh, tip_en))
                    .clicked()
                {
                    self.launch_scan_with_scenario(*sc);
                }
            }
        });
        ui.label(
            egui::RichText::new(self.t(
                "场景包 · 日常 ①",
                "Scenario Packs · Daily ① Heading",
            ))
            .small()
            .color(colors::TEXT_MUTED),
        );
    }

    pub(in super::super) fn launch_scan_with_scenario(&mut self, scenario: PackScenario) {
        self.apply_pack_scenario(scenario);
        self.profile = ProfileKind::Incident;
        let cfg = ProfileKind::Incident.build_config();
        self.depth = cfg.crawler.max_depth;
        self.max_pages = cfg.crawler.max_pages;
        self.concurrency = cfg.crawler.concurrency;
        self.timeout = cfg.crawler.timeout;
        self.advanced_settings_expanded = true;
        self.page = WorkspacePage::Scan;
    }

    pub(in super::super) fn pack_scenario_label(&self, scenario: PackScenario) -> String {
        match scenario {
            PackScenario::IrBaseline => self.t("IR 基线", "IR Baseline Detection Pack Option").to_string(),
            PackScenario::SupplyChain => self.t("供应链", "Supply Chain Detection Packs Chip").to_string(),
            PackScenario::CloudOps => self.t("云运维", "Cloud Ops Detection Packs Chip").to_string(),
            PackScenario::SecretsIdentity => self.t("密钥/身份", "Secrets Identity Detection Packs Chip").to_string(),
            PackScenario::MediaBeacon => self.t("媒体", "Media Beacon Detection Packs Chip").to_string(),
            PackScenario::RemoteBackup => self.t("备份", "Remote Backup Detection Packs Chip").to_string(),
            PackScenario::K8sObservability => self.t("K8s", "K8s Observability Detection Packs Chip").to_string(),
            PackScenario::MessageQueue => self.t("消息队列", "Message Queue Detection Packs Chip").to_string(),
            PackScenario::SecretsVault => self.t("密钥/身份", "Secrets Identity Detection Packs Chip").to_string(),
            PackScenario::DbConsole => self.t("数据库", "DB Console Detection Packs Chip").to_string(),
        }
    }

    pub(in super::super) fn active_pack_scenario(&self) -> Option<PackScenario> {
        let e = self.extract_pack_paths.trim();
        let h = self.heuristic_pack_paths.trim();
        let pairs = [
            (
                PackScenario::IrBaseline,
                "examples/extract-packs/web-compromise-sinks.json",
                "examples/heuristic-packs/ir-url-indicators.json",
            ),
            (
                PackScenario::SupplyChain,
                "examples/extract-packs/supply-chain-script-sinks.json",
                "examples/heuristic-packs/ci-cd-registry-exposure.json",
            ),
            (
                PackScenario::CloudOps,
                "examples/extract-packs/redirect-obfuscation-sinks.json",
                "examples/heuristic-packs/cloud-console-exposure.json",
            ),
            (
                PackScenario::SecretsIdentity,
                "examples/extract-packs/mail-phish-sinks.json",
                "examples/heuristic-packs/secret-config-exposure.json",
            ),
            (
                PackScenario::MediaBeacon,
                "examples/extract-packs/media-embed-sinks.json",
                "examples/heuristic-packs/dev-debug-exposure.json",
            ),
            (
                PackScenario::RemoteBackup,
                "examples/extract-packs/remote-access-sinks.json",
                "examples/heuristic-packs/backup-storage-exposure.json",
            ),
            (
                PackScenario::K8sObservability,
                "examples/extract-packs/k8s-service-mesh-sinks.json",
                "examples/heuristic-packs/observability-ui-exposure.json",
            ),
            (
                PackScenario::MessageQueue,
                "examples/extract-packs/message-queue-sinks.json",
                "examples/heuristic-packs/mq-broker-exposure.json",
            ),
            (
                PackScenario::SecretsVault,
                "examples/extract-packs/secrets-manager-sinks.json",
                "examples/heuristic-packs/vault-secrets-exposure.json",
            ),
            (
                PackScenario::DbConsole,
                "examples/extract-packs/db-admin-sinks.json",
                "examples/heuristic-packs/db-console-exposure.json",
            ),
        ];
        for (sc, ep, hp) in pairs {
            if e == ep && h == hp {
                return Some(sc);
            }
        }
        None
    }

    pub(in super::super) fn apply_pack_scenario(&mut self, scenario: PackScenario) {
        match scenario {
            PackScenario::IrBaseline => {
                self.apply_recommended_ir_packs();
            }
            PackScenario::SupplyChain => {
                self.extract_pack_paths =
                    "examples/extract-packs/supply-chain-script-sinks.json".to_string();
                self.heuristic_pack_paths =
                    "examples/heuristic-packs/ci-cd-registry-exposure.json".to_string();
            }
            PackScenario::CloudOps => {
                self.extract_pack_paths =
                    "examples/extract-packs/redirect-obfuscation-sinks.json".to_string();
                self.heuristic_pack_paths =
                    "examples/heuristic-packs/cloud-console-exposure.json".to_string();
            }
            PackScenario::SecretsIdentity => {
                self.extract_pack_paths =
                    "examples/extract-packs/mail-phish-sinks.json".to_string();
                self.heuristic_pack_paths =
                    "examples/heuristic-packs/secret-config-exposure.json".to_string();
            }
            PackScenario::MediaBeacon => {
                self.extract_pack_paths =
                    "examples/extract-packs/media-embed-sinks.json".to_string();
                self.heuristic_pack_paths =
                    "examples/heuristic-packs/dev-debug-exposure.json".to_string();
            }
            PackScenario::RemoteBackup => {
                self.extract_pack_paths =
                    "examples/extract-packs/remote-access-sinks.json".to_string();
                self.heuristic_pack_paths =
                    "examples/heuristic-packs/backup-storage-exposure.json".to_string();
            }
            PackScenario::K8sObservability => {
                self.extract_pack_paths =
                    "examples/extract-packs/k8s-service-mesh-sinks.json".to_string();
                self.heuristic_pack_paths =
                    "examples/heuristic-packs/observability-ui-exposure.json".to_string();
            }
            PackScenario::MessageQueue => {
                self.extract_pack_paths =
                    "examples/extract-packs/message-queue-sinks.json".to_string();
                self.heuristic_pack_paths =
                    "examples/heuristic-packs/mq-broker-exposure.json".to_string();
            }
            PackScenario::SecretsVault => {
                self.extract_pack_paths =
                    "examples/extract-packs/secrets-manager-sinks.json".to_string();
                self.heuristic_pack_paths =
                    "examples/heuristic-packs/vault-secrets-exposure.json".to_string();
            }
            PackScenario::DbConsole => {
                self.extract_pack_paths =
                    "examples/extract-packs/db-admin-sinks.json".to_string();
                self.heuristic_pack_paths =
                    "examples/heuristic-packs/db-console-exposure.json".to_string();
            }
        }
    }

    fn current_extract_pack_label(&self) -> String {
        let path = self.extract_pack_paths.trim();
        if path.is_empty() {
            return self.t("未配置规则包状态", "No Detection Pack Configured Yet Status").to_string();
        }
        for entry in EXTRACT_PACKS {
            if path == entry.path || path.contains(entry.id) {
                return self.t(entry.label_zh, entry.label_en).to_string();
            }
        }
        // Truncate custom multi-path
        if path.len() > 28 {
            format!("{}…", &path[..28])
        } else {
            path.to_string()
        }
    }

    fn current_heuristic_pack_label(&self) -> String {
        let path = self.heuristic_pack_paths.trim();
        if path.is_empty() {
            return self.t("未配置规则包状态", "No Detection Pack Configured Yet Status").to_string();
        }
        for entry in HEURISTIC_PACKS {
            if path == entry.path || path.contains(entry.id) {
                return self.t(entry.label_zh, entry.label_en).to_string();
            }
        }
        if path.len() > 28 {
            format!("{}…", &path[..28])
        } else {
            path.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{pack_paths_summary, EXTRACT_PACKS, HEURISTIC_PACKS};
    use std::path::Path;

    #[test]
    fn catalog_pack_files_exist() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        for entry in EXTRACT_PACKS.iter().chain(HEURISTIC_PACKS.iter()) {
            let p = root.join(entry.path);
            assert!(
                p.is_file(),
                "catalog path missing: {} -> {}",
                entry.id,
                p.display()
            );
        }
    }


    #[test]
    fn pack_paths_summary_formats() {
        let empty = pack_paths_summary(&[], 2);
        assert_eq!(empty, "0");
        let one = pack_paths_summary(
            &["examples/extract-packs/web-compromise-sinks.json".to_string()],
            2,
        );
        assert!(one.starts_with("1["), "{one}");
        assert!(one.contains("web-compromise-sinks"), "{one}");
        let many = pack_paths_summary(
            &[
                "a/foo.json".into(),
                "b/bar.json".into(),
                "c/baz.json".into(),
            ],
            2,
        );
        assert_eq!(many, "3[foo,bar+1]");
    }

    #[test]
    fn catalog_ids_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for entry in EXTRACT_PACKS.iter().chain(HEURISTIC_PACKS.iter()) {
            assert!(
                seen.insert(entry.id),
                "duplicate pack catalog id: {}",
                entry.id
            );
        }
    }

    #[test]
    fn scenario_path_pairs_are_catalogued() {
        // Keep scenario pairs aligned with catalog entries.
        let extract_ids: Vec<_> = EXTRACT_PACKS.iter().map(|e| e.id).collect();
        let heur_ids: Vec<_> = HEURISTIC_PACKS.iter().map(|e| e.id).collect();
        for id in [
            "web-compromise-sinks",
            "supply-chain-script-sinks",
            "redirect-obfuscation-sinks",
            "mail-phish-sinks",
            "media-embed-sinks",
            "remote-access-sinks",
        ] {
            assert!(extract_ids.contains(&id), "scenario extract missing from catalog: {id}");
        }
        for id in [
            "ir-url-indicators",
            "ci-cd-registry-exposure",
            "cloud-console-exposure",
            "secret-config-exposure",
            "dev-debug-exposure",
            "backup-storage-exposure",
        ] {
            assert!(heur_ids.contains(&id), "scenario heuristic missing from catalog: {id}");
        }
    }

    #[test]
    fn catalog_covers_scenario_paths() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        for rel in [
            "examples/extract-packs/web-compromise-sinks.json",
            "examples/heuristic-packs/ir-url-indicators.json",
            "examples/extract-packs/supply-chain-script-sinks.json",
            "examples/heuristic-packs/ci-cd-registry-exposure.json",
            "examples/extract-packs/redirect-obfuscation-sinks.json",
            "examples/heuristic-packs/cloud-console-exposure.json",
            "examples/extract-packs/mail-phish-sinks.json",
            "examples/heuristic-packs/secret-config-exposure.json",
            "examples/extract-packs/media-embed-sinks.json",
            "examples/heuristic-packs/dev-debug-exposure.json",
            "examples/extract-packs/remote-access-sinks.json",
            "examples/heuristic-packs/backup-storage-exposure.json",
        ] {
            assert!(root.join(rel).is_file(), "scenario pack missing: {rel}");
        }
    }

    #[test]
    fn all_scenarios_have_unique_pair_paths() {
        // Mirrors Dashboard scenario launch + catalog picker exhaustiveness.
        let pairs = [
            ("examples/extract-packs/web-compromise-sinks.json", "examples/heuristic-packs/ir-url-indicators.json"),
            ("examples/extract-packs/supply-chain-script-sinks.json", "examples/heuristic-packs/ci-cd-registry-exposure.json"),
            ("examples/extract-packs/redirect-obfuscation-sinks.json", "examples/heuristic-packs/cloud-console-exposure.json"),
            ("examples/extract-packs/mail-phish-sinks.json", "examples/heuristic-packs/secret-config-exposure.json"),
            ("examples/extract-packs/media-embed-sinks.json", "examples/heuristic-packs/dev-debug-exposure.json"),
            ("examples/extract-packs/remote-access-sinks.json", "examples/heuristic-packs/backup-storage-exposure.json"),
            ("examples/extract-packs/k8s-service-mesh-sinks.json", "examples/heuristic-packs/observability-ui-exposure.json"),
            ("examples/extract-packs/message-queue-sinks.json", "examples/heuristic-packs/mq-broker-exposure.json"),
            ("examples/extract-packs/secrets-manager-sinks.json", "examples/heuristic-packs/vault-secrets-exposure.json"),
            ("examples/extract-packs/db-admin-sinks.json", "examples/heuristic-packs/db-console-exposure.json"),
        ];
        let mut seen_e = std::collections::BTreeSet::new();
        let mut seen_h = std::collections::BTreeSet::new();
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        for (e, h) in pairs {
            assert!(root.join(e).is_file(), "missing extract {e}");
            assert!(root.join(h).is_file(), "missing heuristic {h}");
            assert!(seen_e.insert(e), "duplicate extract path {e}");
            assert!(seen_h.insert(h), "duplicate heuristic path {h}");
            // catalog entries exist
            assert!(
                EXTRACT_PACKS.iter().any(|p| p.path == e),
                "extract not in catalog: {e}"
            );
            assert!(
                HEURISTIC_PACKS.iter().any(|p| p.path == h),
                "heuristic not in catalog: {h}"
            );
        }
        assert_eq!(pairs.len(), 10, "keep in sync with PackScenario variants");
        // chip row excludes IR baseline primary CTA => 9 chips
        assert_eq!(super::scenario_launch_chip_tips().len(), 9);
    }

}
