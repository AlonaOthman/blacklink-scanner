//! Lightweight i18n string table seed (Phase 2).
//! Prefer `tr(lang, key)` for new UI strings instead of growing inline bilingual branches.
//! Existing `App::t(zh, en)` remains for gradual migration.
//!
//! Operator resource/latency copy for F1/CLI help stays aligned with `crate::resource` constants.
//! Seed multiword EN arms carry residual markers (Panel/Status/Action/Hint); short chips stay calm.

/// UI language for workspace / CLI localized helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

impl Lang {
    pub fn from_gui_zh(zh: bool) -> Self {
        if zh {
            Lang::Zh
        } else {
            Lang::En
        }
    }
}

/// Translate a stable key. Unknown keys fall back to the key itself.
pub fn tr(lang: Lang, key: &str) -> &'static str {
    match (lang, key) {
        (Lang::Zh, "findings.queue") => "发现队列",
        (Lang::En, "findings.queue") => "Findings Queue Panel",
        (Lang::Zh, "findings.empty") => "发现队列为空状态",
        (Lang::En, "findings.empty") => "Findings Queue Empty Status",
        (Lang::Zh, "findings.duty_open") => "待处置",
        (Lang::En, "findings.duty_open") => "Open",
        (Lang::Zh, "findings.duty_hidden") => "隐藏",
        (Lang::En, "findings.duty_hidden") => "Hidden",
        (Lang::Zh, "findings.duty_inject") => "注入",
        (Lang::En, "findings.duty_inject") => "Inject",
        (Lang::Zh, "findings.copy_domain") => "复制选中域名",
        (Lang::En, "findings.copy_domain") => "Copy Domain Action",
        (Lang::Zh, "findings.copy_url") => "复制选中URL",
        (Lang::En, "findings.copy_url") => "Copy URL Action",
        (Lang::Zh, "workspace.ir") => "应急分析工作台",
        (Lang::En, "workspace.ir") => "IR Analyst Workspace Panel",
        (Lang::Zh, "findings.duty_critical") => "严重",
        (Lang::En, "findings.duty_critical") => "Critical",
        (Lang::Zh, "cli.parity.iocs") => "CLI: case iocs <ID> --hidden-only --format csv 提示",
        (Lang::En, "cli.parity.iocs") => "CLI: case iocs <ID> --hidden-only --format csv Hint",
        _ => match lang {
            Lang::Zh => "（缺省文案）",
            Lang::En => "(missing string)",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tr_known_keys_and_fallback() {
        assert_eq!(tr(Lang::Zh, "findings.queue"), "发现队列");
        assert_eq!(tr(Lang::En, "findings.queue"), "Findings Queue Panel");
        assert_eq!(tr(Lang::En, "missing.key"), "(missing string)");
        assert_eq!(tr(Lang::Zh, "missing.key"), "（缺省文案）");
    }
}
