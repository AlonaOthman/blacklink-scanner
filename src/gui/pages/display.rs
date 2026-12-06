//! Shared analyst-facing display helpers + nav chrome helpers.
use eframe::egui;

use super::super::super::widgets;
use super::super::{App, Language, WorkspacePage};
use crate::detector::blacklist::BlacklistStore;
use crate::model::*;

impl App {
    pub(in super::super) fn source_display_name(&self, name: &str) -> String {
        if matches!(self.language, Language::En) {
            return name.to_string();
        }

        match name {
            "abuse.ch URLhaus hostfile" => "abuse.ch URLhaus 恶意主机列表".to_string(),
            "abuse.ch URLhaus online URL list" => "abuse.ch URLhaus 活跃恶意 URL 列表".to_string(),
            "abuse.ch ThreatFox recent IOCs" => "abuse.ch ThreatFox 近期恶意指标".to_string(),
            "abuse.ch Feodo Tracker C2 IP blocklist" => {
                "abuse.ch Feodo Tracker C2 IP 列表".to_string()
            }
            "Emerging Threats compromised IPs" => "Emerging Threats 被入侵 IP 列表".to_string(),
            "CINS Score badguys IP list" => "CINS Score 恶意 IP 信誉列表".to_string(),
            "DShield top attacking subnets" => "DShield 近期攻击网段列表".to_string(),
            "OpenPhish community feed" => "OpenPhish 钓鱼链接社区源".to_string(),
            "Spamhaus DROP" => "Spamhaus DROP 恶意网段列表".to_string(),
            "CERT Polska Warning List" => "CERT Polska 恶意域名警示列表".to_string(),
            "custom" => "添加规则".to_string(),
            _ => name.to_string(),
        }
    }
    pub(in super::super) fn source_display_list(&self, names: &[String]) -> String {
        names
            .iter()
            .map(|name| self.source_display_name(name))
            .collect::<Vec<_>>()
            .join(", ")
    }

    pub(in super::super) fn indicator_type_display_name(&self, name: &str) -> String {
        if matches!(self.language, Language::En) {
            return name.to_string();
        }

        match name {
            "domain" => "域名".to_string(),
            "url" => "URL".to_string(),
            "ip" => "IP".to_string(),
            "cidr" => "CIDR网段".to_string(),
            other => other.to_string(),
        }
    }

    pub(in super::super) fn threat_type_display_name(&self, threat_type: &ThreatType) -> &'static str {
        match (self.language, threat_type) {
            (Language::Zh, ThreatType::Illegal) => {
                "违规/非法内容"
            }
            (Language::Zh, ThreatType::Phishing) => "钓鱼",
            (Language::Zh, ThreatType::Malware) => "恶意软件",
            (Language::Zh, ThreatType::Redirect) => "恶意跳转",
            (Language::Zh, ThreatType::Scam) => "诈骗",
            (Language::Zh, ThreatType::SuspiciousTld) => "可疑顶级域",
            (Language::Zh, ThreatType::DirectIp) => "直连 IP",
            (Language::Zh, ThreatType::Hidden) => "隐藏链接",
            (Language::Zh, ThreatType::Obfuscation) => "混淆",
            (Language::Zh, ThreatType::NetworkAbuse) => "网络滥用",
            (Language::Zh, ThreatType::Custom) => "人工规则",
            (Language::En, ThreatType::Illegal) => "Illegal Content Threat",
            (Language::En, ThreatType::Phishing) => "Phishing Threat",
            (Language::En, ThreatType::Malware) => "Malware Threat",
            (Language::En, ThreatType::Redirect) => "Redirect Threat",
            (Language::En, ThreatType::Scam) => "Scam Threat",
            (Language::En, ThreatType::SuspiciousTld) => "Suspicious TLD Threat",
            (Language::En, ThreatType::DirectIp) => "Direct IP Threat",
            (Language::En, ThreatType::Hidden) => "Hidden Evidence Link",
            (Language::En, ThreatType::Obfuscation) => "Obfuscation Threat",
            (Language::En, ThreatType::NetworkAbuse) => "Network Abuse Threat",
            (Language::En, ThreatType::Custom) => "Custom Detection Rule",
        }
    }

    pub(in super::super) fn severity_display_name(&self, severity: &Severity) -> &'static str {
        match (self.language, severity) {
            (Language::Zh, Severity::Low) => "低",
            (Language::Zh, Severity::Medium) => "中",
            (Language::Zh, Severity::High) => "高",
            (Language::Zh, Severity::Critical) => "严重",
            (Language::En, Severity::Low) => "Low",
            (Language::En, Severity::Medium) => "Medium",
            (Language::En, Severity::High) => "High",
            (Language::En, Severity::Critical) => "Critical",
        }
    }

    pub(in super::super) fn source_tag_display_name(&self, source_tag: &str) -> String {
        crate::labels::source_tag_name(source_tag, matches!(self.language, Language::Zh))
    }

    pub(in super::super) fn explanation_display_text(&self, explanation: &str) -> String {
        if matches!(self.language, Language::En) {
            return explanation.to_string();
        }

        if let Some(value) = explanation.strip_prefix("Matched rule: ") {
            return format!("命中规则：{}", value);
        }
        if let Some(value) = explanation.strip_prefix("Evidence source: ") {
            return format!(
                "证据来源：{}",
                self.source_tag_display_name(value)
            );
        }
        if explanation == "Exact URL matched threat intelligence." {
            return "精确 URL 命中威胁情报。"
                .to_string();
        }
        if explanation == "Domain matched threat intelligence." {
            return "域名命中威胁情报。"
                .to_string();
        }
        if explanation == "Resolved IP matched threat intelligence." {
            return "DNS 解析 IP 命中威胁情报。".to_string();
        }
        if explanation
            == "DNS resolved to a non-public or reserved address; analyst validation is recommended."
        {
            return "DNS 解析结果包含非公网或保留地址，建议结合站点业务和 DNS 配置复核。".to_string();
        }
        if explanation == "Resolved IP fell inside a malicious or abusive CIDR range." {
            return "DNS 解析 IP 落入恶意/滥用 CIDR 网段。".to_string();
        }
        if explanation == "Heuristic signal; analyst validation is recommended." {
            return "启发式风险信号，建议分析员复核。".to_string();
        }
        if explanation == "The malicious indicator was reached through an external redirect chain."
        {
            return "恶意指标是通过外部跳转链到达的。".to_string();
        }
        if explanation == "The malicious indicator was embedded in a redirect parameter." {
            return "恶意指标嵌入在跳转参数中。".to_string();
        }
        if explanation == "The link was extracted from non-visible or script/style context." {
            return "链接来自不可见内容或脚本/样式上下文。".to_string();
        }
        if explanation
            == "The indicator was found in an uncommon hidden container used for link concealment."
        {
            return "指标出现在非常见的隐藏容器中，常见于隐蔽链接放置。".to_string();
        }
        if explanation == "The indicator was discovered through client-side JavaScript analysis." {
            return "指标通过客户端 JavaScript 分析发现。".to_string();
        }
        if explanation == "The indicator appeared in a browser-composed GET form destination." {
            return "指标出现在浏览器组合后的 GET 表单目标中。".to_string();
        }
        if explanation == "Obfuscation heuristic; decoded content context was required before raising this finding." {
            return "混淆启发式信号；已要求解码后的上下文再触发告警。".to_string();
        }
        if explanation
            == "Resource-link context lowered confidence; static assets are noisy on real sites."
        {
            return "资源链接上下文已降低置信度；真实站点的静态资源噪声较高。".to_string();
        }
        if explanation
            == "Enterprise graylist lowered the confidence score but did not suppress the finding."
        {
            return "企业灰名单降低了置信度，但未抑制该发现。".to_string();
        }

        explanation.to_string()
    }

    pub(in super::super) fn rule_display_text(&self, rule: &str) -> String {
        if matches!(self.language, Language::En) {
            return rule.to_string();
        }

        if let Some(value) = rule.strip_prefix("Suspicious TLD: ") {
            return format!("可疑顶级域：{}", value);
        }
        if rule == "Direct IP URL" {
            return "直连公网 IP URL".to_string();
        }
        if rule == "Obfuscated IPv4 URL" {
            return "混淆 IPv4 URL".to_string();
        }
        if rule == "Long domain label" {
            return "主域名标签过长".to_string();
        }
        if rule == "High-entropy domain label" {
            return "高熵域名标签".to_string();
        }
        if let Some(value) = rule.strip_prefix("Suspicious port: ") {
            return format!("可疑端口：{}", value);
        }
        if rule == "Heavy percent encoding" {
            return "大量百分号编码".to_string();
        }
        if rule == "Base64-like encoded content" {
            return "类 Base64 编码内容".to_string();
        }
        if rule == "URL userinfo host disguise" {
            return "URL userinfo 主机伪装".to_string();
        }
        if let Some(value) = rule.strip_prefix("Suspicious keyword: ") {
            return format!("可疑关键词：{}", value);
        }
        if let Some(value) = rule.strip_prefix("Redirect chain(") {
            return format!("跳转链({}", value);
        }
        if let Some(value) = rule.strip_prefix("Resolved IP ") {
            return format!("DNS 解析 IP {}", value);
        }
        if let Some(value) = rule.strip_prefix("DNS resolved to non-public address: ") {
            return format!(
                "DNS 解析到非公网/保留地址：{}",
                value
            );
        }

        rule.to_string()
    }

    pub(in super::super) fn recommendation_display_text(&self, recommendation: &str) -> String {
        if matches!(self.language, Language::En) {
            return recommendation.to_string();
        }

        if recommendation.starts_with("Domain ")
            && recommendation.contains(" TLD, which is commonly abused.")
        {
            return recommendation
                .replace("Domain ", "域名 ")
                .replace(" uses the ", " 使用 ")
                .replace(
                    " TLD, which is commonly abused. Validate business ownership before trusting it.",
                    " 顶级域，该类顶级域常被滥用。建议先核验业务归属后再信任。",
                );
        }
        if recommendation.starts_with("Direct public IP link ") {
            return recommendation
                .replace("Direct public IP link ", "发现直连公网 IP 链接 ")
                .replace(
                    " detected. Review whether it bypasses domain-based controls or attribution.",
                    "。请复核它是否绕过基于域名的管控或归因。",
                );
        }
        if recommendation.starts_with("Domain ")
            && recommendation.contains(" resolved to non-public or reserved address(es): ")
        {
            return recommendation
                .replace("Domain ", "域名 ")
                .replace(
                    " resolved to non-public or reserved address(es): ",
                    " 解析到非公网或保留地址：",
                )
                .replace(
                    ". Review for DNS rebinding, sinkhole, internal pivot, or misconfigured external link before containment.",
                    "。处置前请复核是否存在 DNS rebinding、黑洞重定向、内网转跳或外链配置错误。",
                );
        }
        if recommendation.starts_with("Obfuscated IPv4 literal ") {
            return recommendation
                .replace(
                    "Obfuscated IPv4 literal ",
                    "混淆 IPv4 写法 ",
                )
                .replace(" resolves to ", " 解析为 ")
                .replace(
                    ". Review whether it bypasses hostname-based controls or hides the destination.",
                    "。请复核是否绕过基于主机名的管控或隐藏真实落点。",
                );
        }
        if recommendation.starts_with("Primary domain label is ") {
            return recommendation
                .replace("Primary domain label is ", "主域名标签长度为 ")
                .replace(
                    " characters long. Review for DGA-like or obfuscated naming.",
                    " 个字符。请复核是否类似 DGA 或混淆命名。",
                );
        }
        if recommendation.starts_with("Primary domain label entropy is ") {
            return recommendation
                .replace("Primary domain label entropy is ", "主域名标签熵值为 ")
                .replace(
                    "; character distribution looks unusually random.",
                    "；字符分布看起来异常随机。",
                );
        }
        if recommendation.starts_with("Non-standard port ") {
            return recommendation
                .replace("Non-standard port ", "发现非标准端口 ")
                .replace(
                    " detected. Review for backdoor, proxy, or C2-style service exposure.",
                    "。请复核是否存在后门、代理或 C2 类服务暴露。",
                );
        }
        if recommendation
            .starts_with("URL contains heavy percent encoding and suspicious decoded content.")
        {
            return recommendation.replace(
                "URL contains heavy percent encoding and suspicious decoded content.",
                "URL 包含大量百分号编码，且解码后存在可疑内容。",
            );
        }
        if recommendation
            == "URL contains Base64-like encoded content. Decode and review before trusting it."
        {
            return "URL 包含类 Base64 编码内容。信任前应先解码并复核。".to_string();
        }
        if recommendation.starts_with("URL contains userinfo before the host ") {
            return recommendation
                .replace(
                    "URL contains userinfo before the host ",
                    "URL 在真实主机前包含 userinfo ",
                )
                .replace(
                    ". Browsers connect to the host after '@'; review for phishing or host-disguise abuse.",
                    "。浏览器实际连接 '@' 后面的主机；请复核是否为钓鱼或主机伪装滥用。",
                );
        }
        if recommendation.starts_with("URL contains suspicious keyword ") {
            return recommendation
                .replace("URL contains suspicious keyword ", "URL 包含可疑关键词 ")
                .replace(
                    ". Validate the destination and business context.",
                    "。请核验落点和业务上下文。",
                );
        }
        if recommendation.starts_with("External redirect reached ") {
            return recommendation
                .replace("External redirect reached ", "外部跳转到达 ")
                .replace(
                    ". Review the full redirect chain before containment. Original finding: ",
                    "。处置前请复核完整跳转链。原始建议：",
                );
        }

        recommendation.to_string()
    }

    pub(in super::super) fn format_verification_display(&self, verification: &LinkVerification) -> String {
        let mut parts = Vec::new();
        if let Some(status) = verification.http_status {
            parts.push(format!("HTTP {}", status));
        }
        if let Some(final_url) = &verification.final_url {
            parts.push(format!(
                "{} {}",
                self.t("最终访问地址", "Final Response URL Header Label"),
                final_url
            ));
        }
        if let Some(content_type) = &verification.content_type {
            parts.push(format!(
                "{} {}",
                self.t("内容类型", "Response Content Type Header Label"),
                content_type
            ));
        }
        if let Some(title) = &verification.title {
            parts.push(format!("{} {}", self.t("页面标题", "Fetched Page Title Header Label"), title));
        }
        if !verification.resolved_ips.is_empty() {
            parts.push(format!("IP {}", verification.resolved_ips.join(", ")));
        }
        if let Some(owner) = &verification.network_owner {
            parts.push(format!(
                "{} {}",
                self.t("网络归属", "Network Ownership Details Header Label"),
                owner
            ));
        }
        if let Some(cdn) = &verification.cdn_provider {
            parts.push(format!("CDN {}", cdn));
        }
        let tls = verification.tls_chip_line();
        if !tls.is_empty() {
            parts.push(format!("{} {}", self.t("TLS 证书信息", "TLS Certificate Details Header Label"), tls));
        }

        parts.join(" | ")
    }

    pub(in super::super) fn indicator_type_summary(&self, store: &BlacklistStore) -> String {
        store
            .indicator_type_counts()
            .iter()
            .map(|(kind, count)| format!("{} {}", self.indicator_type_display_name(kind), count))
            .collect::<Vec<_>>()
            .join(", ")
    }


    pub(in super::super) fn nav_button(
        &mut self,
        ui: &mut egui::Ui,
        page: WorkspacePage,
        label: &str,
        shortcut: Option<&str>,
    ) {
        let selected = self.page == page;
        // v3 #901: nav shortcut hover residual parity (ZH/EN).
        let shortcut_hover = shortcut.map(|key| {
            format!(
                "{}: {key}",
                self.t("快捷键帮助面板", "Keyboard Shortcut Help Panel")
            )
        });
        if widgets::nav_item(ui, selected, label, shortcut, shortcut_hover.as_deref()).clicked() {
            // v3 #172/#377: guided simple locks Hosts/Rules/History until first scan/case.
            // Settings stays available (toggle guided mode / language / welcome).
            let locked_secondary = matches!(
                page,
                WorkspacePage::Inventory | WorkspacePage::Intel | WorkspacePage::History
            );
            if self.ui_simple && locked_secondary && !self.guided_path_unlocked() {
                // v3 #407: locked secondary nav explains Hosts/Rules/History unlock.
                self.set_status(
                    super::super::super::theme::StatusLevel::Info,
                    self.t(
                        "① 扫描后解锁 外链/规则/历史",
                        "① Scan Unlocks Hosts / Rules / History",
                    )
                    .to_string(),
                );
                return;
            }
            if self.ui_simple
                && matches!(page, WorkspacePage::Findings)
                && !self.guided_path_unlocked()
            {
                // v3 #402: cold Findings lock explains path (then focus auth if needed).
                self.set_status(
                    super::super::super::theme::StatusLevel::Info,
                    self.t(
                        "先完成 ① 扫描，再打开 ②",
                        "Finish ① Scan, Then Open ②",
                    )
                    .to_string(),
                );
                self.page = WorkspacePage::Scan;
                if !self.authorization_acknowledged {
                    self.scan_focus_auth = true;
                }
                return;
            }
            self.page = page;
            if matches!(page, WorkspacePage::History) {
                self.refresh_case_summaries();
            }
            if matches!(page, WorkspacePage::Scan)
                && self.ui_simple
                && !self.authorization_acknowledged
            {
                self.scan_focus_auth = true;
            }
        }
    }

    pub(in super::super) fn status_display_name(&self, status: &FindingStatus) -> &'static str {
        match (self.language, status) {
            (Language::Zh, FindingStatus::Open) => "开放",
            (Language::Zh, FindingStatus::Confirmed) => "已确认",
            (Language::Zh, FindingStatus::FalsePositive) => "误报",
            (Language::Zh, FindingStatus::Suppressed) => "已抑制",
            (Language::En, FindingStatus::Open) => "Open",
            (Language::En, FindingStatus::Confirmed) => "Confirmed Finding",
            // v3 #582: False positive daily language (not FalsePositive wire).
            (Language::En, FindingStatus::FalsePositive) => "False Positive",
            (Language::En, FindingStatus::Suppressed) => "Suppressed Finding",
        }
    }

    /// v3 #582: pipeline stage daily language (live card / chrome hover / Home).
    pub(in super::super) fn pipeline_stage_label(&self) -> &'static str {
        match self.pipeline_stage {
            ScanStage::Queued => self.t("排队中", "Scan Session Queued Stage"),
            // v3 #604: Discover stage readable (not bare Links cipher).
            // v3 #728: full stage labels residual calm (chips stay short).
            ScanStage::Discover => self.t("发现链接", "Discovering Links Stage"),
            ScanStage::Crawl => self.t("抓取中", "Crawling Pages Stage"),
            ScanStage::Match => self.t("匹配中", "Matching Detection Rules Stage"),
            ScanStage::Verify => self.t("核实中", "Verifying Findings Stage"),
            ScanStage::Report => self.t("写报告", "Writing Findings Report Stage"),
            ScanStage::Finished => self.t("已完成", "Scan Session Finished Stage"),
            ScanStage::Cancelled => self.t("扫描已停止", "Scan Session Cancelled Stage"),
        }
    }

    /// v3 #582: compact stage chip labels (full pipeline strip).
    pub(in super::super) fn pipeline_stage_chip_label(&self, stage: ScanStage) -> &'static str {
        match stage {
            ScanStage::Queued => self.t("排队", "Queued"),
            ScanStage::Discover => self.t("发现", "Discovering"),
            ScanStage::Crawl => self.t("抓取", "Crawling"),
            ScanStage::Match => self.t("匹配", "Matching"),
            ScanStage::Verify => self.t("核实", "Verifying"),
            ScanStage::Report => self.t("报告", "Reporting"),
            ScanStage::Finished => self.t("完成", "Finished"),
            ScanStage::Cancelled => self.t("已停", "Stopped"),
        }
    }
}
