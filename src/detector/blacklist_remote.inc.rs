// Remote source types, builtin catalog, fetch/parse helpers for BlacklistStore.
// Included into `blacklist.rs` (#2138 file-size SRP). Do not add a separate mod —
// private items must stay in the same module as BlacklistStore methods.
// **No behavior change / no new sources.**

#[derive(Clone)]
struct RemoteSource {
    name: String,
    urls: Vec<&'static str>,
    homepage: &'static str,
    authority: &'static str,
    format: SourceFormat,
    threat_type: &'static str,
    severity: &'static str,
    description: &'static str,
    confidence: f32,
    refresh_hint: &'static str,
    retries: Option<usize>,
    timeout_secs: Option<u64>,
}

struct FetchedSource {
    url: String,
    payload: SourcePayload,
}

enum SourcePayload {
    Entries(Vec<BlacklistEntry>),
    Indicators(Vec<String>),
}

#[derive(Debug, Clone, Copy)]
enum SourceFormat {
    Hostfile,
    UrlList,
    Adblock,
    ThreatFoxCsv,
    SpamhausDrop,
    IpCsv,
    IpList,
    DshieldBlock,
}

impl SourceFormat {
    fn name(self) -> &'static str {
        match self {
            Self::Hostfile => "hostfile",
            Self::UrlList => "url-list",
            Self::Adblock => "adblock",
            Self::ThreatFoxCsv => "threatfox-csv",
            Self::SpamhausDrop => "spamhaus-drop",
            Self::IpCsv => "ip-csv",
            Self::IpList => "ip-list",
            Self::DshieldBlock => "dshield-block",
        }
    }

    fn indicator_type(self) -> &'static str {
        match self {
            Self::Hostfile | Self::Adblock | Self::ThreatFoxCsv => "domain",
            Self::UrlList => "url",
            Self::SpamhausDrop | Self::DshieldBlock => "cidr",
            Self::IpCsv | Self::IpList => "ip",
        }
    }

    fn extract_indicators(self, content: &str) -> Vec<String> {
        let mut indicators = Vec::new();

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty()
                || line.starts_with('#')
                || line.starts_with('!')
                || line.starts_with('[')
            {
                continue;
            }

            match self {
                Self::Hostfile => {
                    if let Some(domain) = parse_hostfile_line(line) {
                        indicators.push(domain);
                    }
                }
                Self::UrlList => {
                    for url in extract_url_candidates(line) {
                        if let Some(url) = normalize_url_token(&url) {
                            indicators.push(url);
                        }
                    }
                }
                Self::Adblock => {
                    if let Some(domain) = parse_adblock_line(line) {
                        indicators.push(domain);
                    }
                }
                Self::ThreatFoxCsv => {}
                Self::SpamhausDrop => {
                    if let Some(cidr) = line.split(';').next().and_then(normalize_cidr_token) {
                        indicators.push(cidr);
                    }
                }
                Self::IpCsv => {
                    for token in line.split([',', ';', ' ', '\t']) {
                        if let Some(ip) = normalize_ip_token(token) {
                            indicators.push(ip);
                            break;
                        }
                    }
                }
                Self::IpList => {
                    if let Some(ip) = line.split_whitespace().next().and_then(normalize_ip_token) {
                        indicators.push(ip);
                    }
                }
                Self::DshieldBlock => {
                    if let Some(cidr) = parse_dshield_block_line(line) {
                        indicators.push(cidr);
                    }
                }
            }
        }

        indicators.sort();
        indicators.dedup();
        indicators
    }
}

fn builtin_sources() -> Vec<RemoteSource> {
    vec![
        RemoteSource {
            name: "abuse.ch URLhaus hostfile".to_string(),
            urls: vec!["https://urlhaus.abuse.ch/downloads/hostfile/"],
            homepage: "https://urlhaus.abuse.ch/",
            authority: "abuse.ch",
            format: SourceFormat::Hostfile,
            threat_type: "malware",
            severity: "high",
            description: "Malware URL distribution hosts from URLhaus",
            confidence: 0.9,
            refresh_hint: "frequent",
            retries: None,
            timeout_secs: None,
        },
        RemoteSource {
            name: "abuse.ch URLhaus online URL list".to_string(),
            urls: vec!["https://urlhaus.abuse.ch/downloads/text_online/"],
            homepage: "https://urlhaus.abuse.ch/",
            authority: "abuse.ch",
            format: SourceFormat::UrlList,
            threat_type: "malware",
            severity: "critical",
            description: "Currently active malware URLs from URLhaus",
            confidence: 0.92,
            refresh_hint: "frequent",
            retries: None,
            timeout_secs: Some(30),
        },
        RemoteSource {
            name: "OpenPhish community feed".to_string(),
            urls: vec!["https://openphish.com/feed.txt"],
            homepage: "https://openphish.com/",
            authority: "OpenPhish",
            format: SourceFormat::UrlList,
            threat_type: "phishing",
            severity: "high",
            description: "Phishing URLs from the OpenPhish community feed",
            confidence: 0.78,
            refresh_hint: "frequent",
            retries: None,
            timeout_secs: None,
        },
        RemoteSource {
            name: "abuse.ch Feodo Tracker C2 IP blocklist".to_string(),
            urls: vec!["https://feodotracker.abuse.ch/downloads/ipblocklist.csv"],
            homepage: "https://feodotracker.abuse.ch/",
            authority: "abuse.ch",
            format: SourceFormat::IpCsv,
            threat_type: "malware",
            severity: "critical",
            description: "Malware C2 IP indicators from Feodo Tracker",
            confidence: 0.92,
            refresh_hint: "frequent",
            retries: None,
            timeout_secs: None,
        },
        RemoteSource {
            name: "abuse.ch ThreatFox recent IOCs".to_string(),
            urls: vec!["https://threatfox.abuse.ch/export/csv/recent/"],
            homepage: "https://threatfox.abuse.ch/",
            authority: "abuse.ch",
            format: SourceFormat::ThreatFoxCsv,
            threat_type: "malware",
            severity: "high",
            description: "Recent malware and payload-delivery IOCs from ThreatFox",
            confidence: 0.86,
            refresh_hint: "frequent",
            retries: None,
            timeout_secs: Some(30),
        },
        RemoteSource {
            name: "Emerging Threats compromised IPs".to_string(),
            urls: vec!["https://rules.emergingthreats.net/blockrules/compromised-ips.txt"],
            homepage: "https://rules.emergingthreats.net/",
            authority: "Proofpoint Emerging Threats",
            format: SourceFormat::IpList,
            threat_type: "network-abuse",
            severity: "high",
            description: "Compromised host IP indicators from Emerging Threats",
            confidence: 0.82,
            refresh_hint: "regular",
            retries: None,
            timeout_secs: None,
        },
        RemoteSource {
            name: "CINS Score badguys IP list".to_string(),
            urls: vec!["https://cinsscore.com/list/ci-badguys.txt"],
            homepage: "https://cinsscore.com/",
            authority: "CINS Score / CI Army",
            format: SourceFormat::IpList,
            threat_type: "network-abuse",
            severity: "medium",
            description: "Poor-reputation attacking IP indicators from CINS Score",
            confidence: 0.72,
            refresh_hint: "regular",
            retries: None,
            timeout_secs: Some(20),
        },
        RemoteSource {
            name: "DShield top attacking subnets".to_string(),
            urls: vec![
                "https://feeds.dshield.org/block.txt",
                "https://www.dshield.org/block.txt",
            ],
            homepage: "https://isc.sans.edu/",
            authority: "SANS ISC / DShield",
            format: SourceFormat::DshieldBlock,
            threat_type: "network-abuse",
            severity: "medium",
            description: "Recent top attacking /24 subnets from DShield",
            confidence: 0.7,
            refresh_hint: "daily",
            retries: None,
            timeout_secs: Some(15),
        },
        RemoteSource {
            name: "CERT Polska Warning List".to_string(),
            urls: vec!["https://hole.cert.pl/domains/v2/domains_ublock.txt"],
            homepage: "https://hole.cert.pl/",
            authority: "CERT Polska",
            format: SourceFormat::Adblock,
            threat_type: "phishing",
            severity: "high",
            description: "Malicious domains from CERT Polska warning list",
            confidence: 0.88,
            refresh_hint: "frequent",
            retries: None,
            timeout_secs: None,
        },
        RemoteSource {
            name: "Spamhaus DROP".to_string(),
            urls: vec!["https://www.spamhaus.org/drop/drop.txt"],
            homepage: "https://www.spamhaus.org/drop/",
            authority: "Spamhaus",
            format: SourceFormat::SpamhausDrop,
            threat_type: "network-abuse",
            severity: "medium",
            description: "Network ranges from Spamhaus DROP for incident triage context",
            confidence: 0.85,
            refresh_hint: "regular",
            retries: None,
            timeout_secs: None,
        },
    ]
}

async fn fetch_source(
    client: &reqwest::Client,
    source: &RemoteSource,
    retries: usize,
) -> Result<FetchedSource> {
    let mut errors = Vec::new();

    for url in &source.urls {
        let attempts = source.retries.unwrap_or(retries).max(1);
        for attempt in 1..=attempts {
            match download_source(client, url, source.timeout_secs).await {
                Ok(content) => match parse_source_content(source, url, &content) {
                    Ok(fetched) => return Ok(fetched),
                    Err(e) => errors.push(format!("{} attempt {} parse: {}", url, attempt, e)),
                },
                Err(e) => errors.push(format!("{} attempt {} fetch: {}", url, attempt, e)),
            }

            if attempt < attempts {
                tokio::time::sleep(std::time::Duration::from_millis(400 * attempt as u64)).await;
            }
        }
    }

    anyhow::bail!("{}", errors.join(" | "))
}

fn parse_source_content(source: &RemoteSource, url: &str, content: &str) -> Result<FetchedSource> {
    if let Ok(entries) = serde_json::from_str::<Vec<BlacklistEntry>>(content) {
        if entries.is_empty() {
            anyhow::bail!("no entries parsed");
        }
        return Ok(FetchedSource {
            url: url.to_string(),
            payload: SourcePayload::Entries(entries),
        });
    }

    if matches!(source.format, SourceFormat::ThreatFoxCsv) {
        let entries = parse_threatfox_csv(content, source);
        if entries.is_empty() {
            anyhow::bail!("no indicators parsed");
        }
        return Ok(FetchedSource {
            url: url.to_string(),
            payload: SourcePayload::Entries(entries),
        });
    }

    let indicators = source.format.extract_indicators(content);
    if indicators.is_empty() {
        anyhow::bail!("no indicators parsed");
    }

    Ok(FetchedSource {
        url: url.to_string(),
        payload: SourcePayload::Indicators(indicators),
    })
}

async fn download_source(
    client: &reqwest::Client,
    url: &str,
    timeout_secs: Option<u64>,
) -> Result<String> {
    let mut request = client
        .get(url)
        .header(reqwest::header::ACCEPT, "text/plain,*/*;q=0.8")
        .header(reqwest::header::ACCEPT_ENCODING, "gzip, identity")
        .header(reqwest::header::CACHE_CONTROL, "no-cache");

    if let Some(seconds) = timeout_secs {
        request = request.timeout(std::time::Duration::from_secs(seconds));
    }

    let response = request.send().await?;

    let status = response.status();
    if !status.is_success() {
        anyhow::bail!("HTTP {}", status);
    }

    let encoding = response
        .headers()
        .get(reqwest::header::CONTENT_ENCODING)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();

    let bytes = response.bytes().await?;
    if bytes.is_empty() {
        anyhow::bail!("empty response");
    }

    if encoding.contains("gzip") {
        let mut decoder = GzDecoder::new(bytes.as_ref());
        let mut decoded = String::new();
        decoder.read_to_string(&mut decoded)?;
        return Ok(decoded);
    }

    Ok(String::from_utf8_lossy(&bytes).to_string())
}

fn parse_hostfile_line(line: &str) -> Option<String> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() >= 2 && looks_like_ip(parts[0]) {
        normalize_domain_token(parts[1])
    } else {
        normalize_domain_token(parts.first().copied().unwrap_or_default())
    }
}

fn parse_adblock_line(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix("||") {
        let domain = rest.split(['^', '/', '$']).next().unwrap_or_default();
        return normalize_domain_token(domain);
    }

    if let Some(rest) = trimmed.strip_prefix("|http") {
        return domain_from_url(&format!("http{}", rest));
    }

    normalize_domain_token(trimmed)
}

fn parse_dshield_block_line(line: &str) -> Option<String> {
    let mut parts = line.split_whitespace();
    let start_ip = parts.next()?.parse::<IpAddr>().ok()?;
    let _end_ip = parts.next()?;
    let prefix = parts.next()?.parse::<u8>().ok()?;

    IpNet::new(start_ip, prefix)
        .ok()
        .map(|range| range.to_string())
}

fn parse_threatfox_csv(content: &str, source: &RemoteSource) -> Vec<BlacklistEntry> {
    let mut entries = Vec::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields = parse_csv_fields(line);
        if fields.len() < 11
            || fields
                .first()
                .is_some_and(|value| value == "first_seen_utc")
        {
            continue;
        }

        let ioc_value = fields.get(2).map(String::as_str).unwrap_or_default();
        let ioc_type = fields
            .get(3)
            .map(|value| value.to_ascii_lowercase())
            .unwrap_or_default();
        let threat_type = fields
            .get(4)
            .map(String::as_str)
            .unwrap_or(source.threat_type);
        let malware = fields
            .get(7)
            .map(String::as_str)
            .filter(|value| !value.is_empty() && *value != "None")
            .unwrap_or("malware");
        let confidence = fields
            .get(9)
            .and_then(|value| value.parse::<f32>().ok())
            .map(|value| (value / 100.0).clamp(0.0, 1.0))
            .unwrap_or(source.confidence);

        let Some((indicator_type, indicator)) = normalize_threatfox_indicator(ioc_value, &ioc_type)
        else {
            continue;
        };
        let severity = if confidence >= 0.9 {
            "high"
        } else if confidence >= 0.65 {
            "medium"
        } else {
            "low"
        };

        entries.push(BlacklistEntry {
            domain: indicator,
            indicator_type: indicator_type.to_string(),
            threat_type: source.threat_type.to_string(),
            severity: severity.to_string(),
            description: format!("{}: {} ({})", source.description, malware, threat_type),
            source: source.name.clone(),
            added_at: Utc::now(),
            expires_at: None,
            confidence,
        });
    }

    entries.sort_by(|a, b| {
        a.indicator_type
            .cmp(&b.indicator_type)
            .then(a.domain.cmp(&b.domain))
    });
    entries.dedup_by(|a, b| a.indicator_type == b.indicator_type && a.domain == b.domain);
    entries
}

fn parse_csv_fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars().peekable();
    let mut in_quotes = false;

    while let Some(ch) = chars.next() {
        match ch {
            '"' if in_quotes && chars.peek() == Some(&'"') => {
                current.push('"');
                chars.next();
            }
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                fields.push(current.trim().to_string());
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    fields.push(current.trim().to_string());
    fields
}

fn normalize_threatfox_indicator(value: &str, ioc_type: &str) -> Option<(&'static str, String)> {
    match ioc_type {
        "domain" | "hostname" => normalize_domain_token(value).map(|value| ("domain", value)),
        "url" => normalize_url_token(value).map(|value| ("url", value)),
        "ip:port" => {
            let ip = value.rsplit_once(':').map(|(ip, _)| ip).unwrap_or(value);
            normalize_ip_token(ip).map(|value| ("ip", value))
        }
        "ip" | "ipv4" | "ipv6" => normalize_ip_token(value).map(|value| ("ip", value)),
        _ => None,
    }
}

fn extract_url_candidates(line: &str) -> Vec<String> {
    let mut urls = Vec::new();
    for token in line.split([',', '"', '\'', ' ', '\t']) {
        let token = token.trim();
        if token.starts_with("http://") || token.starts_with("https://") {
            urls.push(token.to_string());
        }
    }
    urls
}

fn domain_from_url(raw: &str) -> Option<String> {
    url::Url::parse(raw)
        .ok()
        .and_then(|url| url.host_str().map(|host| host.to_string()))
        .and_then(|host| normalize_domain_token(&host))
}

fn normalize_url_token(token: &str) -> Option<String> {
    let token = token
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim_end_matches([',', ';', ')', ']'])
        .to_string();

    let mut parsed = url::Url::parse(&token).ok()?;
    parsed.set_fragment(None);
    parsed.host_str()?;
    Some(parsed.to_string())
}

fn normalize_domain_token(token: &str) -> Option<String> {
    let token = token
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim_matches('.')
        .trim_start_matches("*.")
        .to_ascii_lowercase();

    if token.is_empty()
        || token == "localhost"
        || token.contains(' ')
        || token.contains('/')
        || token.contains('\\')
    {
        return None;
    }

    Some(token)
}

fn normalize_cidr_token(token: &str) -> Option<String> {
    let token = token.trim().to_ascii_lowercase();
    token.parse::<IpNet>().ok().map(|cidr| cidr.to_string())
}

fn normalize_ip_token(token: &str) -> Option<String> {
    let token = token.trim().trim_matches('"').trim_matches('\'');
    token.parse::<IpAddr>().ok().map(|ip| ip.to_string())
}

fn looks_like_ip(token: &str) -> bool {
    token
        .chars()
        .all(|ch| ch.is_ascii_digit() || ch == '.' || ch == ':')
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{:02x}", byte)).collect()
}

fn producer_host() -> Option<String> {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .ok()
        .filter(|value| !value.trim().is_empty())
}

fn default_indicator_type() -> String {
    "domain".to_string()
}

pub fn indicator_type_for_value(value: &str) -> &'static str {
    if value.parse::<IpAddr>().is_ok() {
        "ip"
    } else if value.parse::<IpNet>().is_ok() {
        "cidr"
    } else if url::Url::parse(value).is_ok() {
        "url"
    } else {
        "domain"
    }
}

fn ensure_package_extension(path: &str) -> Result<()> {
    let extension = Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    if extension != PACKAGE_EXTENSION {
        anyhow::bail!(
            "BlackLink threat package must use the .{} extension",
            PACKAGE_EXTENSION
        );
    }

    Ok(())
}

fn atomic_write_package(path: &Path, content: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let tmp_path = path.with_extension(format!(
        "{}.tmp-{}",
        PACKAGE_EXTENSION,
        Utc::now()
            .timestamp_nanos_opt()
            .unwrap_or_else(|| Utc::now().timestamp_micros())
    ));
    let backup_path = path.with_extension(format!("{}.bak", PACKAGE_EXTENSION));

    {
        let mut file = File::create(&tmp_path)?;
        file.write_all(content)?;
        file.sync_all()?;
    }

    if path.exists() {
        let _ = std::fs::remove_file(&backup_path);
        std::fs::rename(path, &backup_path)?;
    }

    match std::fs::rename(&tmp_path, path) {
        Ok(()) => {
            let _ = std::fs::remove_file(&backup_path);
            Ok(())
        }
        Err(e) => {
            if backup_path.exists() && !path.exists() {
                let _ = std::fs::rename(&backup_path, path);
            }
            let _ = std::fs::remove_file(&tmp_path);
            Err(e.into())
        }
    }
}

pub struct UpdateResult {
    pub success: usize,
    pub sources_updated: Vec<String>,
    pub errors: Vec<String>,
}

impl UpdateResult {
    fn new() -> Self {
        Self {
            success: 0,
            sources_updated: Vec::new(),
            errors: Vec::new(),
        }
    }
}

pub struct VerifiedPackageImport {
    pub store: BlacklistStore,
    pub report: crate::detector::package_sign::PackageVerifyReport,
}

pub struct DataStatus {
    pub total_entries: usize,
    pub sources: usize,
    pub last_updated: DateTime<Utc>,
    pub age_hours: i64,
    pub is_stale: bool,
    pub data_file: PathBuf,
    pub package_schema: String,
    /// Present when the on-disk package envelope can be read.
    pub payload_sha256: Option<String>,
    pub signature_present: bool,
    pub signature_alg: Option<String>,
}

fn dirs() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn load_builtin() -> String {
    include_str!("../../data/blacklist.txt").to_string()
}
