//! Built-in / compiled detection rule tables used by matcher + heuristics.
//!
//! Prefer Detection-as-Data packs for org-specific growth; keep this module reviewable.

use ipnet::IpNet;

use regex::Regex;

use std::collections::HashMap;

use std::net::IpAddr;

use url::Url;

use crate::model::*;

/// Threat-intel rule payload (type/severity/label).

type RuleMeta = (ThreatType, Severity, String);

/// Enterprise IR rule index.

///

/// Exact domain/URL/IP lookups are O(1) HashMap hits. Linear scans remain only for

/// wildcards, CIDR, regex, and keywords (typically a small minority of packages).

/// Previous Vec linear scan over ~50k domains made portal pages with hundreds of

/// external links burn multi-minute CPU during live scan.

pub struct RuleSet {
    exact_urls: HashMap<String, RuleMeta>,

    exact_domains: HashMap<String, RuleMeta>,

    /// Lowercased DNS suffixes including leading `.` (from `*.example.com` → `.example.com`).
    wildcard_domains: Vec<(String, ThreatType, Severity, String)>,

    exact_ips: HashMap<IpAddr, RuleMeta>,

    cidr_ranges: Vec<(IpNet, ThreatType, Severity, String)>,

    regex_rules: Vec<(Regex, ThreatType, Severity, String)>,

    /// Lowercased keyword → meta.
    keyword_rules: Vec<(String, ThreatType, Severity, String)>,
}

impl RuleSet {
    pub fn new() -> Self {
        Self {
            exact_urls: HashMap::new(),

            exact_domains: HashMap::new(),

            wildcard_domains: Vec::new(),

            exact_ips: HashMap::new(),

            cidr_ranges: Vec::new(),

            regex_rules: Vec::new(),

            keyword_rules: Vec::new(),
        }
    }

    pub fn load_domains(&mut self, content: &str) {
        for line in content.lines() {
            let line = line.trim();

            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let parts: Vec<&str> = line.split_whitespace().collect();

            if parts.is_empty() {
                continue;
            }

            let indicator = parts[0].to_string();

            let threat_type = parts
                .get(1)
                .and_then(|s| parse_threat_type(s))
                .unwrap_or(ThreatType::Illegal);

            let severity = parts
                .get(2)
                .and_then(|s| parse_severity(s))
                .unwrap_or(Severity::High);

            let rule = parts.get(3).unwrap_or(&"threat-intel package").to_string();

            let indicator_type = parts
                .get(4)
                .copied()
                .unwrap_or_else(|| infer_indicator_type(&indicator));

            if indicator.starts_with("REGEX:") {
                let pattern = indicator.strip_prefix("REGEX:").unwrap();

                match Regex::new(pattern) {
                    Ok(re) => self.regex_rules.push((re, threat_type, severity, rule)),

                    Err(e) => tracing::warn!("Invalid regex rule '{}': {}", pattern, e),
                }

                continue;
            }

            if indicator.starts_with("KEYWORD:") {
                let keyword = indicator
                    .strip_prefix("KEYWORD:")
                    .unwrap()
                    .to_ascii_lowercase();

                // First-wins (same as previous sequential load order for duplicates).

                if !self.keyword_rules.iter().any(|(k, _, _, _)| k == &keyword) {
                    self.keyword_rules
                        .push((keyword, threat_type, severity, rule));
                }

                continue;
            }

            match indicator_type {
                "url" => {
                    if let Some(url) = normalize_rule_url(&indicator) {
                        self.exact_urls
                            .entry(url)
                            .or_insert((threat_type, severity, rule));
                    }
                }

                "ip" => match indicator.parse::<IpAddr>() {
                    Ok(ip) => {
                        self.exact_ips
                            .entry(ip)
                            .or_insert((threat_type, severity, rule));
                    }

                    Err(e) => tracing::warn!("Invalid IP rule '{}': {}", indicator, e),
                },

                "cidr" => match indicator.parse::<IpNet>() {
                    Ok(range) => self.cidr_ranges.push((range, threat_type, severity, rule)),

                    Err(e) => tracing::warn!("Invalid CIDR rule '{}': {}", indicator, e),
                },

                _ => {
                    if indicator.starts_with("*.") {
                        let suffix = indicator.strip_prefix('*').unwrap().to_ascii_lowercase();

                        self.wildcard_domains
                            .push((suffix, threat_type, severity, rule));
                    } else {
                        let domain = indicator.to_ascii_lowercase();

                        self.exact_domains
                            .entry(domain)
                            .or_insert((threat_type, severity, rule));
                    }
                }
            }
        }
    }

    pub fn match_url(&self, url: &str) -> Option<DetectionResult> {
        let parsed = Url::parse(url).ok()?;

        let domain = parsed.host_str()?.to_ascii_lowercase();

        if let Some(normalized_url) = normalize_rule_url(url) {
            if let Some((threat_type, severity, rule)) = self.exact_urls.get(&normalized_url) {
                return Some(DetectionResult::with_context(
                    domain.clone(),
                    threat_type.clone(),
                    severity.clone(),
                    format!("Exact URL match: {}", rule),
                    format!(
                        "URL {} matched a threat-intelligence rule: {}",
                        normalized_url, rule
                    ),
                ));
            }
        }

        if let Some((threat_type, severity, rule)) = self.exact_domains.get(&domain) {
            return Some(DetectionResult::with_context(
                domain.clone(),
                threat_type.clone(),
                severity.clone(),
                format!("Exact domain match: {}", rule),
                format!(
                    "Domain {} matched a threat-intelligence rule: {}",
                    domain, rule
                ),
            ));
        }

        for (suffix, threat_type, severity, rule) in &self.wildcard_domains {
            if domain.ends_with(suffix.as_str()) {
                return Some(DetectionResult::with_context(
                    domain.clone(),
                    threat_type.clone(),
                    severity.clone(),
                    format!("Wildcard domain match: {}", rule),
                    format!(
                        "Domain {} matched a wildcard threat-intelligence rule: {}",
                        domain, rule
                    ),
                ));
            }
        }

        for (re, threat_type, severity, rule) in &self.regex_rules {
            if re.is_match(url) {
                return Some(DetectionResult::with_context(
                    domain.clone(),
                    threat_type.clone(),
                    severity.clone(),
                    format!("Regex match: {}", rule),
                    format!("URL matched a regex rule: {}", rule),
                ));
            }
        }

        let url_l = url.to_ascii_lowercase();

        for (keyword, threat_type, severity, rule) in &self.keyword_rules {
            if url_l.contains(keyword.as_str()) {
                return Some(DetectionResult::with_context(
                    domain.clone(),
                    threat_type.clone(),
                    severity.clone(),
                    format!("Keyword match: {}", rule),
                    format!("URL matched keyword threat rule: {}", rule),
                ));
            }
        }

        None
    }

    pub fn match_ip(&self, ip: IpAddr, original_host: &str) -> Option<DetectionResult> {
        if let Some((threat_type, severity, rule)) = self.exact_ips.get(&ip) {
            return Some(DetectionResult::with_context(
                original_host.to_string(),
                threat_type.clone(),
                severity.clone(),
                format!("Exact IP match: {}", rule),
                format!(
                    "Resolved IP {} matched a threat-intelligence rule: {}",
                    ip, rule
                ),
            ));
        }

        for (range, threat_type, severity, rule) in &self.cidr_ranges {
            if range.contains(&ip) {
                return Some(DetectionResult::with_context(
                    original_host.to_string(),
                    threat_type.clone(),
                    severity.clone(),
                    format!("CIDR match: {}", rule),
                    format!("Resolved IP {} matched CIDR threat rule: {}", ip, rule),
                ));
            }
        }

        None
    }

    /// Approximate rule counts for diagnostics / tests.

    pub fn exact_domain_len(&self) -> usize {
        self.exact_domains.len()
    }

    pub fn wildcard_len(&self) -> usize {
        self.wildcard_domains.len()
    }
}

fn parse_threat_type(s: &str) -> Option<ThreatType> {
    match s.to_ascii_lowercase().as_str() {
        "illegal" | "gambling" | "porn" | "adult" | "spam" => Some(ThreatType::Illegal),

        "malware" => Some(ThreatType::Malware),

        "phishing" => Some(ThreatType::Phishing),

        "scam" => Some(ThreatType::Scam),

        "hidden" => Some(ThreatType::Hidden),

        "obfuscation" => Some(ThreatType::Obfuscation),

        "redirect" => Some(ThreatType::Redirect),

        "suspicious" | "suspicious_tld" | "suspicioustld" => Some(ThreatType::SuspiciousTld),

        "directip" | "direct_ip" => Some(ThreatType::DirectIp),

        "networkabuse" | "network_abuse" => Some(ThreatType::NetworkAbuse),

        "custom" => Some(ThreatType::Custom),

        _ => None,
    }
}

fn parse_severity(s: &str) -> Option<Severity> {
    match s.to_ascii_lowercase().as_str() {
        "critical" => Some(Severity::Critical),

        "high" => Some(Severity::High),

        "medium" => Some(Severity::Medium),

        "low" | "info" => Some(Severity::Low),

        _ => None,
    }
}

fn infer_indicator_type(indicator: &str) -> &'static str {
    if indicator.starts_with("http://") || indicator.starts_with("https://") {
        "url"
    } else if indicator.contains('/') && indicator.parse::<IpNet>().is_ok() {
        "cidr"
    } else if indicator.parse::<IpAddr>().is_ok() {
        "ip"
    } else {
        "domain"
    }
}

fn normalize_rule_url(raw: &str) -> Option<String> {
    let parsed = Url::parse(raw).ok()?;

    let host = parsed.host_str()?.to_ascii_lowercase();

    let mut out = format!("{}://{}", parsed.scheme(), host);

    if let Some(port) = parsed.port() {
        out.push(':');

        out.push_str(&port.to_string());
    }

    out.push_str(parsed.path());

    if let Some(q) = parsed.query() {
        out.push('?');

        out.push_str(q);
    }

    Some(out)
}

#[cfg(test)]

mod tests {

    use super::*;

    #[test]

    fn exact_domain_match_is_case_insensitive_and_o1_index() {
        let mut set = RuleSet::new();

        set.load_domains("Bad.Example MALWARE High ti-test domain\n");

        set.load_domains("good.example SUSPICIOUS Low ti-ok domain\n");

        let hit = set
            .match_url("https://bad.example/path")
            .expect("should hit");

        assert_eq!(hit.domain, "bad.example");

        assert!(hit.matched_rule.contains("Exact domain"));

        assert!(set.match_url("https://other.example/").is_none());

        assert_eq!(set.exact_domain_len(), 2);
    }

    #[test]

    fn wildcard_and_url_and_ip_rules() {
        let mut set = RuleSet::new();
        set.load_domains(
            "*.evil.test MALWARE High wild domain
",
        );
        set.load_domains(
            "https://exact.url.test/drop MALWARE High u1 url
",
        );
        set.load_domains(
            "1.2.3.4 MALWARE High ip1 ip
",
        );
        set.load_domains(
            "10.0.0.0/8 MALWARE Medium c1 cidr
",
        );
        set.load_domains(
            "KEYWORD:phish-kit MALWARE High k1
",
        );

        assert!(set
            .match_url("https://sub.evil.test/a")
            .unwrap()
            .matched_rule
            .contains("Wildcard"));

        assert!(set
            .match_url("https://exact.url.test/drop")
            .unwrap()
            .matched_rule
            .contains("Exact URL"));

        assert!(set
            .match_ip("1.2.3.4".parse().unwrap(), "h")
            .unwrap()
            .matched_rule
            .contains("Exact IP"));

        assert!(set
            .match_ip("10.1.2.3".parse().unwrap(), "h")
            .unwrap()
            .matched_rule
            .contains("CIDR"));

        assert!(set
            .match_url("https://cdn.example/phish-kit/x")
            .unwrap()
            .matched_rule
            .contains("Keyword"));
    }

    #[test]

    fn first_wins_on_duplicate_exact_domain() {
        let mut set = RuleSet::new();

        set.load_domains("dup.test MALWARE High first domain\n");

        set.load_domains("dup.test PHISHING Low second domain\n");

        let hit = set.match_url("http://dup.test/").unwrap();

        let blob = format!("{} {}", hit.matched_rule, hit.recommendation);
        assert!(
            blob.contains("first"),
            "expected first-wins rule label, got {blob}"
        );
    }
}
