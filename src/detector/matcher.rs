//! Indicator matching (URL/domain/IP/CIDR) against the loaded threat package.
//!
//! Hot path must stay allocation-aware; package size is data, not an unbounded in-memory map of peels.

use regex::Regex;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use url::Url;

use super::heuristics::HeuristicModules;
use crate::model::*;

/// Run enabled URL heuristic modules in priority order.
/// Each module is independently gated by `HeuristicModules`.
pub fn heuristic_check(url: &str, modules: &HeuristicModules) -> Option<DetectionResult> {
    if !modules.is_master_on() {
        return None;
    }

    let parsed = match Url::parse(url) {
        Ok(u) => u,
        Err(_) => return None,
    };

    let domain = parsed.host_str().unwrap_or("").to_string();

    if modules.is_enabled("suspicious_tld") {
        if let Some(result) = check_suspicious_tld(&domain) {
            return Some(tag_module(result, "suspicious_tld"));
        }
    }

    if modules.is_enabled("direct_ip") {
        if let Some(result) = check_direct_ip(url, &domain) {
            return Some(tag_module(result, "direct_ip"));
        }
    }

    if modules.is_enabled("long_domain") {
        if let Some(result) = check_long_domain(&domain) {
            return Some(tag_module(result, "long_domain"));
        }
    }

    if modules.is_enabled("high_entropy") {
        if let Some(result) = check_high_entropy(&domain) {
            return Some(tag_module(result, "high_entropy"));
        }
    }

    if modules.is_enabled("suspicious_port") {
        if let Some(result) = check_suspicious_port(&parsed) {
            return Some(tag_module(result, "suspicious_port"));
        }
    }

    if modules.is_enabled("userinfo") {
        if let Some(result) = check_userinfo_obfuscation(&parsed) {
            return Some(tag_module(result, "userinfo"));
        }
    }

    if modules.is_enabled("url_obfuscation") {
        if let Some(result) = check_obfuscation(url) {
            return Some(tag_module(result, "url_obfuscation"));
        }
    }

    // Cleartext install-package downloads (wgt/apk/…) — supply-chain IR signal.
    if modules.is_enabled("url_obfuscation") || modules.is_enabled("suspicious_keywords") {
        if let Some(result) = check_cleartext_install_package(&parsed) {
            return Some(tag_module(result, "url_obfuscation"));
        }
    }

    if modules.is_enabled("suspicious_keywords") {
        if let Some(result) = check_suspicious_keywords(url) {
            return Some(tag_module(result, "suspicious_keywords"));
        }
    }

    None
}

/// True when URL path looks like a mobile/desktop install package (IR sideload surface).
pub fn looks_like_install_package_url(url: &str) -> bool {
    let Ok(parsed) = Url::parse(url) else {
        return false;
    };
    install_package_ext(parsed.path()).is_some()
}

fn install_package_ext(path: &str) -> Option<&'static str> {
    let lower = path.to_ascii_lowercase();
    // strip trailing slash noise
    let lower = lower.trim_end_matches('/');
    const EXTS: &[&str] = &[
        ".wgt", ".apk", ".xapk", ".apks", ".ipa", ".hap", ".appx", ".msix", ".msi", ".exe", ".dmg",
        ".pkg", ".deb", ".rpm", ".jar", ".war",
    ];
    EXTS.iter().copied().find(|ext| lower.ends_with(ext))
}

fn check_cleartext_install_package(parsed: &Url) -> Option<DetectionResult> {
    if parsed.scheme() != "http" {
        return None;
    }
    let ext = install_package_ext(parsed.path())?;
    let domain = parsed.host_str().unwrap_or("").to_string();
    Some(DetectionResult::with_context(
        domain,
        ThreatType::Obfuscation,
        Severity::Medium,
        format!("Cleartext install package ({ext})"),
        format!(
            "HTTP (cleartext) download of install package `{ext}` detected at {}. Verify package integrity, prefer HTTPS distribution, and confirm the update channel is authorized.",
            parsed
        ),
    ))
}

fn tag_module(mut result: DetectionResult, module_id: &str) -> DetectionResult {
    if !result.matched_rule.starts_with("heuristic:") {
        result.matched_rule = format!("heuristic:{}: {}", module_id, result.matched_rule);
    }
    result
        .explanations
        .push(format!("Raised by heuristic module `{}`.", module_id));
    result
}

fn check_suspicious_tld(domain: &str) -> Option<DetectionResult> {
    let suspicious_tlds = [
        ".top", ".xyz", ".cc", ".pw", ".tk", ".ml", ".ga", ".cf", ".gq", ".buzz", ".club", ".work",
        ".click", ".link", ".fit", ".lol", ".icu", ".cam", ".hair", ".mom", ".monster",
    ];

    let domain_lower = domain.to_lowercase();
    for tld in &suspicious_tlds {
        if domain_lower.ends_with(tld) {
            return Some(DetectionResult::with_context(
                domain.to_string(),
                ThreatType::SuspiciousTld,
                Severity::Medium,
                format!("Suspicious TLD: {}", tld),
                format!(
                    "Domain {} uses the {} TLD, which is commonly abused. Validate business ownership before trusting it.",
                    domain, tld
                ),
            ));
        }
    }
    None
}

fn check_direct_ip(raw_url: &str, domain: &str) -> Option<DetectionResult> {
    let raw_host = raw_url_host(raw_url).unwrap_or(domain);
    let normalized = domain.trim_matches(['[', ']']);
    let raw_normalized = raw_host.trim_matches(['[', ']']);
    let raw_obfuscated = parse_obfuscated_ipv4(raw_normalized);

    if let Some((ip, normalized_obfuscated)) = parse_ip_literal(normalized) {
        let obfuscated = normalized_obfuscated || raw_obfuscated.is_some();
        if !is_public_ip_literal(&IpAddr::V4(ip)) {
            return None;
        }
        let (rule, recommendation) = if obfuscated {
            (
                "Obfuscated IPv4 URL".to_string(),
                format!(
                    "Obfuscated IPv4 literal {} resolves to {}. Review whether it bypasses hostname-based controls or hides the destination.",
                    domain, ip
                ),
            )
        } else {
            (
                "Direct IP URL".to_string(),
                format!(
                    "Direct public IP link {} detected. Review whether it bypasses domain-based controls or attribution.",
                    domain
                ),
            )
        };
        return Some(DetectionResult::with_context(
            domain.to_string(),
            ThreatType::DirectIp,
            Severity::High,
            rule,
            recommendation,
        ));
    }
    if let Ok(IpAddr::V6(ip)) = normalized.parse::<IpAddr>() {
        if !is_public_ip_literal(&IpAddr::V6(ip)) {
            return None;
        }
        return Some(DetectionResult::with_context(
            domain.to_string(),
            ThreatType::DirectIp,
            Severity::High,
            "Direct IP URL".to_string(),
            format!(
                "Direct public IP link {} detected. Review whether it bypasses domain-based controls or attribution.",
                domain
            ),
        ));
    }
    None
}

fn raw_url_host(raw_url: &str) -> Option<&str> {
    let after_scheme = raw_url.split_once("://").map(|(_, rest)| rest)?;
    let authority = after_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or(after_scheme);
    let host_port = authority
        .rsplit_once('@')
        .map(|(_, host)| host)
        .unwrap_or(authority);
    if host_port.starts_with('[') {
        return host_port.find(']').and_then(|end| host_port.get(..=end));
    }
    Some(host_port.split(':').next().unwrap_or(host_port))
}

pub(crate) fn parse_ip_literal(value: &str) -> Option<(Ipv4Addr, bool)> {
    if let Ok(ip) = value.parse::<Ipv4Addr>() {
        return Some((ip, false));
    }
    parse_obfuscated_ipv4(value).map(|ip| (ip, true))
}

fn parse_obfuscated_ipv4(value: &str) -> Option<Ipv4Addr> {
    if value.is_empty()
        || value.contains(':')
        || value
            .chars()
            .any(|ch| !(ch.is_ascii_hexdigit() || ch == '.' || ch == 'x' || ch == 'X'))
    {
        return None;
    }

    let parts = value.split('.').collect::<Vec<_>>();
    if parts.is_empty() || parts.len() > 4 || parts.iter().any(|part| part.is_empty()) {
        return None;
    }

    let mut parsed = Vec::new();
    let mut obfuscated = parts.len() != 4;
    for part in parts {
        let (number, part_obfuscated) = parse_ipv4_number_part(part)?;
        obfuscated |= part_obfuscated;
        parsed.push(number);
    }
    if !obfuscated {
        return None;
    }

    let value = match parsed.len() {
        1 => parsed[0],
        2 if parsed[0] <= 0xff && parsed[1] <= 0x00ff_ffff => (parsed[0] << 24) | parsed[1],
        3 if parsed[0] <= 0xff && parsed[1] <= 0xff && parsed[2] <= 0xffff => {
            (parsed[0] << 24) | (parsed[1] << 16) | parsed[2]
        }
        4 if parsed.iter().all(|part| *part <= 0xff) => {
            (parsed[0] << 24) | (parsed[1] << 16) | (parsed[2] << 8) | parsed[3]
        }
        _ => return None,
    };

    Some(Ipv4Addr::from(value))
}

fn parse_ipv4_number_part(part: &str) -> Option<(u32, bool)> {
    let (digits, radix, obfuscated) =
        if let Some(rest) = part.strip_prefix("0x").or_else(|| part.strip_prefix("0X")) {
            (rest, 16, true)
        } else if part.len() > 1 && part.starts_with('0') {
            (&part[1..], 8, true)
        } else {
            (part, 10, false)
        };
    if digits.is_empty() {
        return Some((0, obfuscated));
    }
    u32::from_str_radix(digits, radix)
        .ok()
        .map(|value| (value, obfuscated))
}

fn check_long_domain(domain: &str) -> Option<DetectionResult> {
    let parts: Vec<&str> = domain.split('.').collect();
    if parts.len() >= 2 {
        let main_part = parts[0];
        if main_part.len() > 30 {
            return Some(DetectionResult::with_context(
                domain.to_string(),
                ThreatType::SuspiciousTld,
                Severity::Low,
                "Long domain label".to_string(),
                format!(
                    "Primary domain label is {} characters long. Review for DGA-like or obfuscated naming.",
                    main_part.len()
                ),
            ));
        }
    }
    None
}

fn check_high_entropy(domain: &str) -> Option<DetectionResult> {
    let parts: Vec<&str> = domain.split('.').collect();
    if parts.len() < 2 {
        return None;
    }

    let main = parts[0];
    if main.len() < 8 {
        return None;
    }

    let entropy = calculate_entropy(main);
    if entropy > 4.2 && main.len() > 10 {
        return Some(DetectionResult::with_context(
            domain.to_string(),
            ThreatType::SuspiciousTld,
            Severity::Medium,
            "High-entropy domain label".to_string(),
            format!(
                "Primary domain label entropy is {:.2}; character distribution looks unusually random.",
                entropy
            ),
        ));
    }
    None
}

fn calculate_entropy(s: &str) -> f64 {
    let len = s.len() as f64;
    let mut freq = std::collections::HashMap::new();

    for c in s.chars() {
        *freq.entry(c).or_insert(0u32) += 1;
    }

    let mut entropy = 0.0;
    for count in freq.values() {
        let p = *count as f64 / len;
        if p > 0.0 {
            entropy -= p * p.log2();
        }
    }

    entropy
}

fn check_suspicious_port(url: &Url) -> Option<DetectionResult> {
    let port = url.port().unwrap_or_else(|| match url.scheme() {
        "http" => 80,
        "https" => 443,
        _ => 0,
    });

    let suspicious_ports = [8080, 8443, 8888, 9999, 6666, 1337, 31337, 4444, 5555, 7777];

    if suspicious_ports.contains(&port) {
        let domain = url.host_str().unwrap_or("").to_string();
        return Some(DetectionResult::with_context(
            domain,
            ThreatType::Malware,
            Severity::Medium,
            format!("Suspicious port: {}", port),
            format!(
                "Non-standard port {} detected. Review for backdoor, proxy, or C2-style service exposure.",
                port
            ),
        ));
    }
    None
}

fn check_userinfo_obfuscation(url: &Url) -> Option<DetectionResult> {
    let username = url.username();
    let password_present = url.password().is_some();
    if username.is_empty() && !password_present {
        return None;
    }

    let host = url.host_str().unwrap_or_default().to_string();
    let userinfo = match url.password() {
        Some(password) => format!("{}:{}", username, password),
        None => username.to_string(),
    };
    let severity = if userinfo.contains('.') || userinfo.contains('@') || password_present {
        Severity::High
    } else {
        Severity::Medium
    };

    Some(DetectionResult::with_context(
        host,
        ThreatType::Phishing,
        severity,
        "URL userinfo host disguise".to_string(),
        format!(
            "URL contains userinfo before the host ('{}@'). Browsers connect to the host after '@'; review for phishing or host-disguise abuse.",
            userinfo
        ),
    ))
}

fn check_obfuscation(url: &str) -> Option<DetectionResult> {
    let percent_count = url.matches('%').count();
    if percent_count > 5 {
        let decoded = percent_decode_lossy(url);
        let decoded_lower = decoded.to_ascii_lowercase();
        let encoded_nested_url =
            decoded_lower.contains("http://") || decoded_lower.contains("https://");
        let dangerous_payload = decoded_lower.contains("javascript:")
            || decoded_lower.contains("vbscript:")
            || decoded_lower.contains("data:text/html")
            || decoded_lower.contains("<script")
            || decoded_lower.contains("../")
            || decoded_lower.contains("..\\");
        let suspicious_keyword = suspicious_keyword_in_text(&decoded_lower);

        if !(dangerous_payload || encoded_nested_url && suspicious_keyword.is_some()) {
            return None;
        }

        let domain = Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(|s| s.to_string()))
            .unwrap_or_default();
        let (severity, detail) = if dangerous_payload {
            (
                Severity::High,
                "Decoded URL contains script, dangerous scheme, or path traversal payload."
                    .to_string(),
            )
        } else {
            (
                Severity::Medium,
                format!(
                    "Decoded URL contains an encoded nested URL with suspicious keyword '{}'.",
                    suspicious_keyword.unwrap_or("unknown")
                ),
            )
        };

        return Some(DetectionResult::with_context(
            domain,
            ThreatType::Obfuscation,
            severity,
            "Heavy percent encoding".to_string(),
            format!(
                "URL contains heavy percent encoding and suspicious decoded content. {}",
                detail
            ),
        ));
    }

    let b64_re = Regex::new(r"(?i)(?:base64|b64)[=:]\s*([A-Za-z0-9+/=]{20,})").unwrap();
    if b64_re.is_match(url) {
        let domain = Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(|s| s.to_string()))
            .unwrap_or_default();

        return Some(DetectionResult::with_context(
            domain,
            ThreatType::Obfuscation,
            Severity::High,
            "Base64-like encoded content".to_string(),
            "URL contains Base64-like encoded content. Decode and review before trusting it."
                .to_string(),
        ));
    }

    None
}

fn check_suspicious_keywords(url: &str) -> Option<DetectionResult> {
    let url_lower = url.to_lowercase();

    for (keyword, threat_type) in suspicious_keywords() {
        if url_lower.contains(keyword) {
            let domain = Url::parse(url)
                .ok()
                .and_then(|u| u.host_str().map(|s| s.to_string()))
                .unwrap_or_default();

            return Some(DetectionResult::with_context(
                domain,
                threat_type.clone(),
                Severity::High,
                format!("Suspicious keyword: {}", keyword),
                format!(
                    "URL contains suspicious keyword '{}'. Validate the destination and business context.",
                    keyword
                ),
            ));
        }
    }

    None
}

fn suspicious_keywords() -> &'static [(&'static str, ThreatType)] {
    &[
        ("gambling", ThreatType::Illegal),
        ("casino", ThreatType::Illegal),
        ("porn", ThreatType::Illegal),
        ("xxx", ThreatType::Illegal),
        ("pharma", ThreatType::Scam),
        ("viagra", ThreatType::Scam),
        ("cialis", ThreatType::Scam),
        ("loan", ThreatType::Scam),
        ("payday", ThreatType::Scam),
        ("malware", ThreatType::Malware),
        ("trojan", ThreatType::Malware),
        ("exploit", ThreatType::Malware),
        ("phish", ThreatType::Phishing),
        ("login-verify", ThreatType::Phishing),
        ("account-suspended", ThreatType::Phishing),
    ]
}

fn suspicious_keyword_in_text(text: &str) -> Option<&'static str> {
    suspicious_keywords()
        .iter()
        .find_map(|(keyword, _)| text.contains(keyword).then_some(*keyword))
}

fn percent_decode_lossy(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) =
                (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
            {
                out.push((high << 4) | low);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn is_public_ip_literal(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_ipv4_literal(ip),
        IpAddr::V6(ip) => is_public_ipv6_literal(ip),
    }
}

fn is_public_ipv4_literal(ip: &Ipv4Addr) -> bool {
    let [a, b, c, d] = ip.octets();
    !(a == 0
        || a == 10
        || a == 127
        || a >= 224
        || (a == 100 && (64..=127).contains(&b))
        || (a == 169 && b == 254)
        || (a == 172 && (16..=31).contains(&b))
        || (a == 192 && b == 168)
        || (a == 192 && b == 0 && c == 0)
        || (a == 192 && b == 0 && c == 2)
        || (a == 198 && (b == 18 || b == 19))
        || (a == 198 && b == 51 && c == 100)
        || (a == 203 && b == 0 && c == 113)
        || (a == 255 && b == 255 && c == 255 && d == 255))
}

fn is_public_ipv6_literal(ip: &Ipv6Addr) -> bool {
    let segments = ip.segments();
    !(ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || (segments[0] & 0xfe00) == 0xfc00
        || (segments[0] & 0xffc0) == 0xfe80
        || (segments[0] == 0x2001 && segments[1] == 0x0db8)
        || (segments[0] == 0x2001 && segments[1] == 0x0002)
        || (segments[0] == 0x2001 && segments[1] == 0x0010)
        || (segments[0] == 0x2002)
        || (segments[0] == 0x0064 && segments[1] == 0xff9b && segments[2] == 0x0001)
        || (segments[0] == 0 && segments[1] == 0 && segments[2] == 0 && segments[3] == 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn benign_heavy_percent_encoded_search_url_is_not_flagged() {
        let url = "https://www.bing.com/images/search?view=detailV2&ccid=abc&id=https%3A%2F%2Fwww.bing.com%2Fth%2Fid%2FOIP.safe-image.png%3Fpid%3DApi%26rs%3D1&mediaurl=https%3A%2F%2Fexample-cdn.example%2Fimage.png";

        assert!(heuristic_check(url, &HeuristicModules::default()).is_none());
    }

    #[test]
    fn public_ip_literals_are_flagged() {
        let ipv4 = heuristic_check("http://8.8.8.8/login", &HeuristicModules::default())
            .expect("public IPv4 literal should be flagged");
        let ipv6 = heuristic_check(
            "https://[2001:4860:4860::8888]/",
            &HeuristicModules::default(),
        )
        .expect("public IPv6 literal should be flagged");

        assert_eq!(ipv4.threat_type, ThreatType::DirectIp);
        assert_eq!(ipv6.threat_type, ThreatType::DirectIp);
    }

    #[test]
    fn obfuscated_public_ipv4_literals_are_flagged() {
        for url in [
            "http://134744072/",
            "http://0x08080808/",
            "http://010.010.010.010/",
            "http://8.8.2056/",
            "http://0x8.010.8.8/",
        ] {
            let result = heuristic_check(url, &HeuristicModules::default())
                .unwrap_or_else(|| panic!("{} should be flagged", url));
            assert_eq!(result.threat_type, ThreatType::DirectIp);
            assert!(result.matched_rule.contains("Obfuscated IPv4 URL"));
        }
    }

    #[test]
    fn private_and_reserved_ip_literals_are_not_flagged() {
        for url in [
            "http://10.0.0.1/",
            "http://172.16.0.1/",
            "http://192.168.1.10/",
            "http://127.0.0.1/",
            "http://169.254.1.1/",
            "http://192.0.2.1/",
            "http://198.51.100.1/",
            "http://203.0.113.1/",
            "http://3232235777/",
            "http://0x0a000001/",
            "http://[::1]/",
            "http://[fe80::1]/",
            "http://[fc00::1]/",
            "http://[2001:db8::1]/",
        ] {
            assert!(
                heuristic_check(url, &HeuristicModules::default()).is_none(),
                "{} should not be flagged",
                url
            );
        }
    }

    #[test]
    fn userinfo_host_disguise_is_flagged() {
        let result = heuristic_check(
            "https://login.example.com@evil.example/path",
            &HeuristicModules::default(),
        )
        .expect("userinfo host disguise should be flagged");

        assert_eq!(result.threat_type, ThreatType::Phishing);
        assert_eq!(result.severity, Severity::High);
        assert_eq!(result.domain, "evil.example");
    }

    #[test]
    fn plain_userinfo_is_flagged_as_review_needed() {
        let result = heuristic_check(
            "https://user@example.com/profile",
            &HeuristicModules::default(),
        )
        .expect("userinfo URL should be flagged for review");

        assert_eq!(result.threat_type, ThreatType::Phishing);
        assert_eq!(result.severity, Severity::Medium);
        assert_eq!(result.domain, "example.com");
    }

    #[test]
    fn encoded_script_payload_is_flagged() {
        let url = "https://www.example.com/go?q=%3Cscript%3Ealert%281%29%3C%2Fscript%3E";
        let result = heuristic_check(url, &HeuristicModules::default())
            .expect("encoded script payload should be flagged");

        assert_eq!(result.threat_type, ThreatType::Obfuscation);
        assert_eq!(result.severity, Severity::High);
    }

    #[test]
    fn encoded_suspicious_nested_url_is_flagged() {
        let url = "https://www.example.com/go?next=https%3A%2F%2Fevil.example%2Faccount-suspended%3Fa%3D1%26b%3D2";
        let result = heuristic_check(url, &HeuristicModules::default())
            .expect("encoded suspicious nested URL should be flagged");

        assert_eq!(result.threat_type, ThreatType::Obfuscation);
        assert_eq!(result.severity, Severity::Medium);
    }

    #[test]
    fn disabled_modules_are_skipped() {
        let only_keywords =
            HeuristicModules::default().with_enabled_list(vec!["suspicious_keywords".into()]);
        // Direct IP should not fire when not in allow-list.
        assert!(heuristic_check("http://8.8.8.8/login", &only_keywords).is_none());

        let no_ip = HeuristicModules::default().with_disabled_list(vec!["direct_ip".into()]);
        assert!(heuristic_check("http://8.8.8.8/login", &no_ip).is_none());

        let ip_only = HeuristicModules::default().with_enabled_list(vec!["direct_ip".into()]);
        let hit = heuristic_check("http://8.8.8.8/login", &ip_only).expect("ip module on");
        assert!(hit.matched_rule.contains("heuristic:direct_ip"));
    }

    #[test]
    fn master_off_skips_all_modules() {
        let off = HeuristicModules::none();
        assert!(heuristic_check("http://8.8.8.8/login", &off).is_none());
        assert!(heuristic_check("https://evil.top/path", &off).is_none());
    }
}

#[cfg(test)]
mod package_download_tests {
    use super::*;
    use crate::detector::heuristics::HeuristicModules;

    #[test]
    fn looks_like_install_package_detects_wgt_apk() {
        assert!(looks_like_install_package_url(
            "http://m.pdrmtzx.com/app/fl/202605121533194966.wgt"
        ));
        assert!(looks_like_install_package_url(
            "https://cdn.example.com/app.apk?v=1"
        ));
        assert!(!looks_like_install_package_url(
            "https://cdn.example.com/app.html"
        ));
    }

    #[test]
    fn cleartext_wgt_package_is_flagged() {
        let modules = HeuristicModules::all_enabled();
        let hit = heuristic_check(
            "http://m.pdrmtzx.com/app/fl/202605121533194966.wgt",
            &modules,
        );
        assert!(hit.is_some(), "expected cleartext package hit");
        let hit = hit.unwrap();
        assert!(
            hit.matched_rule.to_ascii_lowercase().contains("package")
                || hit.matched_rule.to_ascii_lowercase().contains("cleartext")
                || hit
                    .explanations
                    .iter()
                    .any(|e| e.contains("url_obfuscation"))
        );
    }

    #[test]
    fn https_package_not_flagged_by_cleartext_rule() {
        let modules = HeuristicModules::all_enabled();
        let hit = heuristic_check(
            "https://m.pdrmtzx.com/app/fl/202605121533194966.wgt",
            &modules,
        );
        // May still hit other heuristics; cleartext rule itself must not fire alone.
        if let Some(h) = hit {
            assert!(
                !h.matched_rule.to_ascii_lowercase().contains("cleartext"),
                "https package should not be cleartext-flagged: {}",
                h.matched_rule
            );
        }
    }
}
