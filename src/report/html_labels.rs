//! HTML report localization labels and small render helpers.
use crate::model::*;

pub(super) fn verification_html(verification: Option<&LinkVerification>, zh: bool) -> String {
    let Some(verification) = verification else {
        return String::new();
    };

    let mut parts = Vec::new();
    if let Some(status) = verification.http_status {
        parts.push(format!("HTTP {}", status));
    }
    if let Some(final_url) = &verification.final_url {
        parts.push(format!(
            "{}: {}",
            t(zh, "最终 URL", "Final URL"),
            html_escape(final_url)
        ));
    }
    if let Some(content_type) = &verification.content_type {
        parts.push(format!("Content-Type: {}", html_escape(content_type)));
    }
    if let Some(title) = &verification.title {
        parts.push(format!(
            "{}: {}",
            t(zh, "标题", "Title"),
            html_escape(title)
        ));
    }
    if !verification.resolved_ips.is_empty() {
        parts.push(format!(
            "{}: {}",
            t(zh, "解析 IP", "Resolved IPs"),
            html_escape(&verification.resolved_ips.join(", "))
        ));
    }
    if let Some(owner) = &verification.network_owner {
        parts.push(format!(
            "{}: {}",
            t(zh, "网络归属", "Network owner"),
            html_escape(owner)
        ));
    }
    if let Some(cdn) = &verification.cdn_provider {
        parts.push(format!("CDN/edge: {}", html_escape(cdn)));
    }
    let tls = verification.tls_chip_line();
    if !tls.is_empty() {
        parts.push(format!(
            "{}: {}",
            t(zh, "TLS证书", "TLS cert"),
            html_escape(&tls)
        ));
    }

    let chain = if verification.redirect_chain.len() > 1 {
        format!(
            "<ol>{}</ol>",
            verification
                .redirect_chain
                .iter()
                .map(|hop| format!("<li><code>{}</code></li>", html_escape(hop)))
                .collect::<Vec<_>>()
                .join("")
        )
    } else {
        String::new()
    };

    if parts.is_empty() && chain.is_empty() {
        String::new()
    } else {
        format!("{}{}", parts.join(" | "), chain)
    }
}

pub fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn t<'a>(zh: bool, zh_text: &'a str, en_text: &'a str) -> &'a str {
    if zh {
        zh_text
    } else {
        en_text
    }
}

pub(super) fn threat_name(threat_type: &ThreatType, zh: bool) -> &'static str {
    match (zh, threat_type) {
        (true, ThreatType::Illegal) => "违规/非法内容",
        (true, ThreatType::Phishing) => "钓鱼",
        (true, ThreatType::Malware) => "恶意软件",
        (true, ThreatType::Redirect) => "恶意跳转",
        (true, ThreatType::Scam) => "诈骗",
        (true, ThreatType::SuspiciousTld) => "可疑顶级域",
        (true, ThreatType::DirectIp) => "直连 IP",
        (true, ThreatType::Hidden) => "隐藏链接",
        (true, ThreatType::Obfuscation) => "混淆",
        (true, ThreatType::NetworkAbuse) => "网络滥用",
        (true, ThreatType::Custom) => "人工规则",
        (false, ThreatType::Illegal) => "Illegal",
        (false, ThreatType::Phishing) => "Phishing",
        (false, ThreatType::Malware) => "Malware",
        (false, ThreatType::Redirect) => "Redirect",
        (false, ThreatType::Scam) => "Scam",
        (false, ThreatType::SuspiciousTld) => "Suspicious TLD",
        (false, ThreatType::DirectIp) => "Direct IP",
        (false, ThreatType::Hidden) => "Hidden link",
        (false, ThreatType::Obfuscation) => "Obfuscation",
        (false, ThreatType::NetworkAbuse) => "Network abuse",
        (false, ThreatType::Custom) => "Custom",
    }
}

pub(super) fn severity_name(severity: &Severity, zh: bool) -> &'static str {
    match (zh, severity) {
        (true, Severity::Low) => "低",
        (true, Severity::Medium) => "中",
        (true, Severity::High) => "高",
        (true, Severity::Critical) => "严重",
        (false, Severity::Low) => "Low",
        (false, Severity::Medium) => "Medium",
        (false, Severity::High) => "High",
        (false, Severity::Critical) => "Critical",
    }
}

pub(super) fn priority_name(priority: &IncidentPriority, zh: bool) -> &'static str {
    match (zh, priority) {
        (true, IncidentPriority::P1) => "P1 - 高度可能已发生入侵或挂马",
        (true, IncidentPriority::P2) => "P2 - 高风险外链注入",
        (true, IncidentPriority::P3) => "P3 - 可疑暴露",
        (true, IncidentPriority::P4) => "P4 - 暂无紧急发现",
        (false, IncidentPriority::P1) => "P1 - active compromise likely",
        (false, IncidentPriority::P2) => "P2 - high risk external injection",
        (false, IncidentPriority::P3) => "P3 - suspicious exposure",
        (false, IncidentPriority::P4) => "P4 - no immediate finding",
    }
}

pub(super) fn source_tag_name(source_tag: &str, zh: bool) -> String {
    crate::labels::source_tag_name(source_tag, zh)
}

pub(super) fn rule_text(rule: &str, zh: bool) -> String {
    if !zh {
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
    if let Some(value) = rule.strip_prefix("Resolved IP ") {
        return format!("DNS 解析 IP {}", value);
    }
    if let Some(value) = rule.strip_prefix("DNS resolved to non-public address: ") {
        return format!("DNS 解析到非公网/保留地址：{}", value);
    }
    rule.to_string()
}

pub(super) fn recommendation_text(recommendation: &str, zh: bool) -> String {
    if !zh {
        return recommendation.to_string();
    }
    if recommendation == "No suspicious external link was detected in the crawled scope. Keep routine monitoring and review crawler errors." {
        return "在本次爬取范围内未发现可疑外链。建议保持例行监控，并复核爬取过程中的错误或覆盖受限页面。".to_string();
    }
    if recommendation == "Suspicious external indicator detected. Validate business ownership and monitor for repeat appearance." {
        return "发现可疑外部指标。建议核验业务归属，并持续监控是否重复出现。".to_string();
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
            .replace("Obfuscated IPv4 literal ", "混淆 IPv4 写法 ")
            .replace(" resolves to ", " 解析为 ")
            .replace(
                ". Review whether it bypasses hostname-based controls or hides the destination.",
                "。请复核是否绕过基于主机名的管控或隐藏真实落点。",
            );
    }
    if recommendation.starts_with("URL contains userinfo before the host ") {
        return recommendation
            .replace("URL contains userinfo before the host ", "URL 在真实主机前包含 userinfo ")
            .replace(
                ". Browsers connect to the host after '@'; review for phishing or host-disguise abuse.",
                "。浏览器实际连接 '@' 后面的主机；请复核是否为钓鱼或主机伪装滥用。",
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

pub(super) fn explanation_text(explanation: &str, zh: bool) -> String {
    if !zh {
        return explanation.to_string();
    }
    if let Some(value) = explanation.strip_prefix("Matched rule: ") {
        return format!("命中规则：{}", rule_text(value, true));
    }
    if let Some(value) = explanation.strip_prefix("Evidence source: ") {
        return format!("证据来源：{}", source_tag_name(value, true));
    }
    match explanation {
        "Exact URL matched threat intelligence." => "精确 URL 命中威胁情报。".to_string(),
        "Domain matched threat intelligence." => "域名命中威胁情报。".to_string(),
        "Resolved IP matched threat intelligence." => "DNS 解析 IP 命中威胁情报。".to_string(),
        "DNS resolved to a non-public or reserved address; analyst validation is recommended." => {
            "DNS 解析结果包含非公网或保留地址，建议结合站点业务和 DNS 配置复核。".to_string()
        }
        "Resolved IP fell inside a malicious or abusive CIDR range." => {
            "DNS 解析 IP 落入恶意或滥用 CIDR 网段。".to_string()
        }
        "Heuristic signal; analyst validation is recommended." => {
            "启发式风险信号，建议分析员复核。".to_string()
        }
        "The malicious indicator was reached through an external redirect chain." => {
            "恶意指标是通过外部跳转链到达的。".to_string()
        }
        "The malicious indicator was embedded in a redirect parameter." => {
            "恶意指标嵌入在跳转参数中。".to_string()
        }
        "The link was extracted from non-visible or script/style context." => {
            "链接来自不可见内容或脚本/样式上下文。".to_string()
        }
        "The indicator was found in an uncommon hidden container used for link concealment." => {
            "指标出现在非常见隐藏容器中，常见于隐蔽链接放置。".to_string()
        }
        "The indicator was discovered through client-side JavaScript analysis." => {
            "指标通过客户端 JavaScript 分析发现。".to_string()
        }
        "The indicator appeared in a browser-composed GET form destination." => {
            "指标出现在浏览器组合后的 GET 表单目标中。".to_string()
        }
        other => other.to_string(),
    }
}

pub(super) fn verdict_text(verdict: &str, zh: bool) -> String {
    recommendation_text(verdict, zh)
}

pub(super) fn phase_text(phase: &str, zh: bool) -> String {
    if !zh {
        return phase.to_string();
    }
    match phase {
        "Identify" => "识别".to_string(),
        "Contain" => "遏制".to_string(),
        "Eradicate" => "清除".to_string(),
        "Recover" => "恢复".to_string(),
        "Lessons learned" => "复盘改进".to_string(),
        other => other.to_string(),
    }
}

pub(super) fn action_text(action: &str, zh: bool) -> String {
    if !zh {
        return action.to_string();
    }
    match action {
        "Confirm the affected URL, source tag, matched rule, and first-seen time from this report." => "确认受影响 URL、来源标签、命中规则和首次发现时间。",
        "Disable or remove the suspicious link, redirect, widget, or compromised template after preserving a copy." => "保留证据副本后，禁用或移除可疑链接、跳转、组件或被篡改模板。",
        "Search the codebase, CMS database, object storage, and scheduled tasks for the same domains and URLs." => "在代码库、CMS 数据库、对象存储和计划任务中检索相同域名与 URL。",
        "Redeploy known-good content, purge CDN/cache, rotate credentials if write access is suspicious, then rescan." => "重新部署可信内容，清理 CDN/缓存；若怀疑写权限泄露则轮换凭据，然后重新扫描。",
        "Document root cause, dwell time, affected assets, detection gap, and a preventive control owner." => "记录根因、驻留时间、受影响资产、检测缺口和预防性控制责任人。",
        other => other,
    }
    .to_string()
}

pub(super) fn owner_text(owner: &str, zh: bool) -> String {
    if !zh {
        return owner.to_string();
    }
    match owner {
        "Incident commander / web owner" => "应急负责人 / 网站负责人",
        "Web owner / CMS administrator" => "网站负责人 / CMS 管理员",
        "Engineering / platform team" => "研发 / 平台团队",
        "Web owner / CDN operator" => "网站负责人 / CDN 运维",
        "Security lead" => "安全负责人",
        other => other,
    }
    .to_string()
}

pub(super) fn evidence_text(evidence: &str, zh: bool) -> String {
    if !zh {
        return evidence.to_string();
    }
    match evidence {
        "Scanner finding row and report export" => "扫描器发现行和报告导出",
        "Page source, CMS revision, access logs" => "页面源码、CMS 修订记录、访问日志",
        "Repository search results, DB dump excerpt, object metadata" => {
            "代码仓库检索结果、数据库摘录、对象元数据"
        }
        "Deployment ID, CDN purge ID, credential rotation ticket" => {
            "部署 ID、CDN 清理 ID、凭据轮换工单"
        }
        "Post-incident review record" => "事件复盘记录",
        "Rendered DOM snapshot for affected pages" => "受影响页面的渲染 DOM 快照",
        other => other,
    }
    .to_string()
}
