//! Threat/severity string parsers for heuristic-pack rules.
use crate::model::{Severity, ThreatType};

pub(super) fn parse_threat(s: &str) -> Option<ThreatType> {
    match s.to_ascii_lowercase().as_str() {
        "illegal" => Some(ThreatType::Illegal),
        "phishing" => Some(ThreatType::Phishing),
        "malware" => Some(ThreatType::Malware),
        "redirect" => Some(ThreatType::Redirect),
        "scam" => Some(ThreatType::Scam),
        "suspicious" | "suspicious_tld" | "suspicioustld" => Some(ThreatType::SuspiciousTld),
        "directip" | "direct_ip" | "direct-ip" => Some(ThreatType::DirectIp),
        "hidden" => Some(ThreatType::Hidden),
        "obfuscation" => Some(ThreatType::Obfuscation),
        "network-abuse" | "networkabuse" | "abuse" => Some(ThreatType::NetworkAbuse),
        "custom" => Some(ThreatType::Custom),
        _ => None,
    }
}

pub(super) fn parse_severity(s: &str) -> Option<Severity> {
    match s.to_ascii_lowercase().as_str() {
        "low" => Some(Severity::Low),
        "medium" => Some(Severity::Medium),
        "high" => Some(Severity::High),
        "critical" => Some(Severity::Critical),
        _ => None,
    }
}
