//! Shared display helpers for CLI `data` subcommands.
use chrono::{DateTime, Local, Utc};

use super::super::Lang;

pub(super) fn format_local_time(value: DateTime<Utc>, with_seconds: bool) -> String {
    let local = value.with_timezone(&Local);
    if with_seconds {
        local.format("%Y-%m-%d %H:%M:%S %:z").to_string()
    } else {
        local.format("%Y-%m-%d %H:%M %:z").to_string()
    }
}

pub(super) fn source_display_name(name: &str, lang: Lang) -> String {
    if matches!(lang, Lang::En) {
        return name.to_string();
    }

    match name {
        "abuse.ch URLhaus hostfile" => "abuse.ch URLhaus 恶意主机列表".to_string(),
        "abuse.ch URLhaus online URL list" => "abuse.ch URLhaus 活动恶意 URL 列表".to_string(),
        "abuse.ch ThreatFox recent IOCs" => "abuse.ch ThreatFox 近期恶意指标".to_string(),
        "abuse.ch Feodo Tracker C2 IP blocklist" => "abuse.ch Feodo Tracker C2 IP 列表".to_string(),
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

pub(super) fn source_display_list(names: &[String], lang: Lang) -> String {
    names
        .iter()
        .map(|name| source_display_name(name, lang))
        .collect::<Vec<_>>()
        .join(", ")
}

pub(super) fn indicator_type_display_name(name: &str, lang: Lang) -> String {
    if matches!(lang, Lang::En) {
        return name.to_string();
    }

    match name {
        "domain" => "域名".to_string(),
        "url" => "URL".to_string(),
        "ip" => "IP".to_string(),
        "cidr" => "CIDR 网段".to_string(),
        other => other.to_string(),
    }
}
