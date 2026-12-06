//! DNS/RDAP/CDN/title network enrichment helpers.
use reqwest::header::HeaderMap;
use std::net::IpAddr;
use url::Url;

use crate::model::*;

pub(super) fn extract_title(html: &str) -> Option<String> {
    let re = regex::Regex::new(r"(?is)<title[^>]*>\s*(.*?)\s*</title>").ok()?;
    let raw = re.captures(html)?.get(1)?.as_str();
    let title = raw
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"");
    if title.is_empty() {
        None
    } else {
        Some(title.chars().take(160).collect())
    }
}

pub(super) fn cdn_provider_from_url(url: &str) -> Option<String> {
    let host = Url::parse(url).ok()?.host_str()?.to_ascii_lowercase();
    if host.ends_with(".cloudflare.com") {
        Some("Cloudflare".to_string())
    } else if host.ends_with(".cloudfront.net") {
        Some("Amazon CloudFront".to_string())
    } else if host.ends_with(".fastly.net") || host.ends_with(".fastlylb.net") {
        Some("Fastly".to_string())
    } else if host.ends_with(".akamai.net") || host.ends_with(".akamaiedge.net") {
        Some("Akamai".to_string())
    } else {
        None
    }
}

pub(super) fn cdn_provider_from_headers(headers: &HeaderMap) -> Option<String> {
    let server = header_value(headers, "server");
    let via = header_value(headers, "via");
    let x_cache = header_value(headers, "x-cache");

    if headers.contains_key("cf-ray")
        || headers.contains_key("cf-cache-status")
        || server.contains("cloudflare")
    {
        Some("Cloudflare".to_string())
    } else if headers.contains_key("x-amz-cf-pop")
        || headers.contains_key("x-amz-cf-id")
        || via.contains("cloudfront")
        || x_cache.contains("cloudfront")
    {
        Some("Amazon CloudFront".to_string())
    } else if headers.contains_key("x-fastly-request-id")
        || headers.contains_key("x-served-by")
        || via.contains("fastly")
    {
        Some("Fastly".to_string())
    } else if server.contains("akamaighost") || x_cache.contains("akamai") {
        Some("Akamai".to_string())
    } else if headers.contains_key("x-azure-ref") || server.contains("microsoft-iis") {
        Some("Microsoft Azure / IIS".to_string())
    } else {
        None
    }
}

pub(super) fn header_value(headers: &HeaderMap, name: &str) -> String {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

pub(super) fn network_owner_hint(ips: &[IpAddr]) -> Option<String> {
    let mut hints = Vec::new();
    for ip in ips {
        let hint = match ip {
            IpAddr::V4(ip) if ip.is_private() => "private IPv4",
            IpAddr::V4(ip) if ip.is_loopback() => "loopback IPv4",
            IpAddr::V4(ip) if ip.is_link_local() => "link-local IPv4",
            IpAddr::V4(ip) if ip.is_multicast() => "multicast IPv4",
            IpAddr::V4(ip) if ip.octets()[0] == 100 && (64..=127).contains(&ip.octets()[1]) => {
                "carrier-grade NAT IPv4"
            }
            IpAddr::V6(ip) if ip.is_loopback() => "loopback IPv6",
            IpAddr::V6(ip) if ip.is_multicast() => "multicast IPv6",
            IpAddr::V6(ip) if ip.is_unspecified() => "unspecified IPv6",
            _ => continue,
        };
        if !hints.contains(&hint) {
            hints.push(hint);
        }
    }

    if hints.is_empty() {
        None
    } else {
        Some(hints.join(", "))
    }
}

pub(super) fn dns_anomaly_result(host: &str, ips: &[IpAddr]) -> Option<DetectionResult> {
    if ips.is_empty() || host.parse::<IpAddr>().is_ok() || !is_public_looking_domain(host) {
        return None;
    }

    let risky = ips
        .iter()
        .filter_map(|ip| non_public_dns_label(ip).map(|label| (*ip, label)))
        .collect::<Vec<_>>();
    if risky.is_empty() {
        return None;
    }

    let evidence = risky
        .iter()
        .map(|(ip, label)| format!("{} ({})", ip, label))
        .collect::<Vec<_>>()
        .join(", ");
    let severity = if risky.iter().any(|(_, label)| {
        matches!(
            *label,
            "loopback" | "private" | "link-local" | "unspecified"
        )
    }) {
        Severity::Medium
    } else {
        Severity::Low
    };

    Some(DetectionResult::with_context(
        host.to_string(),
        ThreatType::NetworkAbuse,
        severity,
        format!("DNS resolved to non-public address: {}", evidence),
        format!(
            "Domain {} resolved to non-public or reserved address(es): {}. Review for DNS rebinding, sinkhole, internal pivot, or misconfigured external link before containment.",
            host, evidence
        ),
    ))
}

pub(super) fn is_public_looking_domain(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if !host.contains('.') {
        return false;
    }
    if matches!(host.as_str(), "localhost" | "localhost.localdomain") {
        return false;
    }
    let internal_suffixes = [
        ".local",
        ".localhost",
        ".internal",
        ".intranet",
        ".lan",
        ".home",
        ".corp",
        ".test",
        ".example",
        ".invalid",
    ];
    !internal_suffixes
        .iter()
        .any(|suffix| host.ends_with(suffix))
}

pub(super) fn non_public_dns_label(ip: &IpAddr) -> Option<&'static str> {
    match ip {
        IpAddr::V4(ip) => {
            let octets = ip.octets();
            if ip.is_loopback() {
                Some("loopback")
            } else if ip.is_private() {
                Some("private")
            } else if ip.is_link_local() {
                Some("link-local")
            } else if ip.is_unspecified() {
                Some("unspecified")
            } else if ip.is_broadcast() {
                Some("broadcast")
            } else if ip.is_multicast() {
                Some("multicast")
            } else if octets[0] == 0 {
                Some("current-network")
            } else if octets[0] == 100 && (64..=127).contains(&octets[1]) {
                Some("shared-address")
            } else if (octets[0] == 192 && octets[1] == 0 && octets[2] == 2)
                || (octets[0] == 198 && octets[1] == 51 && octets[2] == 100)
                || (octets[0] == 203 && octets[1] == 0 && octets[2] == 113)
            {
                Some("documentation")
            } else if octets[0] == 192 && octets[1] == 0 && octets[2] == 0 {
                Some("ietf-protocol")
            } else {
                None
            }
        }
        IpAddr::V6(ip) => {
            let first = ip.segments()[0];
            if ip.is_loopback() {
                Some("loopback")
            } else if ip.is_unspecified() {
                Some("unspecified")
            } else if ip.is_multicast() {
                Some("multicast")
            } else if first & 0xfe00 == 0xfc00 {
                Some("unique-local")
            } else if first & 0xffc0 == 0xfe80 {
                Some("link-local")
            } else if ip.segments()[0] == 0x2001 && ip.segments()[1] == 0x0db8 {
                Some("documentation")
            } else {
                None
            }
        }
    }
}

pub(super) fn is_public_rdap_candidate(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            !(ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_multicast()
                || ip.is_broadcast()
                || ip.is_unspecified()
                || ip.octets()[0] == 0
                || ip.octets()[0] == 10
                || ip.octets()[0] == 127
                || (ip.octets()[0] == 100 && (64..=127).contains(&ip.octets()[1]))
                || (ip.octets()[0] == 169 && ip.octets()[1] == 254)
                || (ip.octets()[0] == 172 && (16..=31).contains(&ip.octets()[1]))
                || (ip.octets()[0] == 192 && ip.octets()[1] == 168))
        }
        IpAddr::V6(ip) => {
            !(ip.is_loopback()
                || ip.is_multicast()
                || ip.is_unspecified()
                || ip.segments()[0] & 0xfe00 == 0xfc00
                || ip.segments()[0] & 0xffc0 == 0xfe80)
        }
    }
}

pub(super) fn rdap_owner_from_json(value: &serde_json::Value) -> Option<String> {
    let mut parts = Vec::new();
    for key in ["name", "handle", "country"] {
        if let Some(text) = value.get(key).and_then(|value| value.as_str()) {
            push_unique_part(&mut parts, text);
        }
    }

    if let Some(entities) = value.get("entities").and_then(|value| value.as_array()) {
        for entity in entities.iter().take(4) {
            if let Some(handle) = entity.get("handle").and_then(|value| value.as_str()) {
                push_unique_part(&mut parts, handle);
            }
            if let Some(name) = entity
                .get("vcardArray")
                .and_then(|value| value.as_array())
                .and_then(|array| array.get(1))
                .and_then(|value| value.as_array())
                .and_then(|items| extract_vcard_name(items))
            {
                push_unique_part(&mut parts, &name);
            }
        }
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.into_iter().take(4).collect::<Vec<_>>().join(" / "))
    }
}

pub(super) fn extract_vcard_name(items: &[serde_json::Value]) -> Option<String> {
    for item in items {
        let Some(row) = item.as_array() else {
            continue;
        };
        let key = row
            .first()
            .and_then(|value| value.as_str())
            .unwrap_or_default();
        if key != "fn" && key != "org" {
            continue;
        }
        if let Some(value) = row.get(3).and_then(|value| value.as_str()) {
            return Some(value.to_string());
        }
        if let Some(values) = row.get(3).and_then(|value| value.as_array()) {
            if let Some(value) = values.first().and_then(|value| value.as_str()) {
                return Some(value.to_string());
            }
        }
    }
    None
}

pub(super) fn push_unique_part(parts: &mut Vec<String>, value: &str) {
    let cleaned = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if !cleaned.is_empty() && !parts.iter().any(|part| part.eq_ignore_ascii_case(&cleaned)) {
        parts.push(cleaned);
    }
}

/// Leaf TLS certificate summary for IR evidence (no full chain trust evaluation).
#[derive(Debug, Clone, Default)]
pub(super) struct TlsCertInfo {
    pub subject: Option<String>,
    pub issuer: Option<String>,
    pub not_before: Option<String>,
    pub not_after: Option<String>,
    pub is_expired: Option<bool>,
    pub is_self_signed: Option<bool>,
    pub san: Vec<String>,
}

/// Best-effort TLS leaf cert probe for `https://` URLs. Never panics; returns None on failure.
/// Uses a short timeout and does not require a successful HTTP response body.
pub(super) fn fetch_tls_cert_info(url: &str, timeout_secs: u64) -> Option<TlsCertInfo> {
    let parsed = Url::parse(url).ok()?;
    if parsed.scheme() != "https" {
        return None;
    }
    let host = parsed.host_str()?.to_string();
    if host.is_empty() {
        return None;
    }
    let port = parsed.port().unwrap_or(443);
    let timeout = std::time::Duration::from_secs(timeout_secs.max(1).min(30));

    // Blocking socket + rustls ClientConnection handshake to obtain peer certs.
    // Run inside spawn_blocking from async callers.
    let server_name = {
        use rustls_pki_types::ServerName;
        ServerName::try_from(host.clone()).ok()?.to_owned()
    };

    let mut cfg = rustls::ClientConfig::builder()
        .dangerous()
        .with_custom_certificate_verifier(std::sync::Arc::new(NoCertVerify))
        .with_no_client_auth();
    // We only need the leaf for metadata; ALPN optional.
    cfg.enable_sni = true;

    let connector = std::sync::Arc::new(cfg);
    let conn = rustls::ClientConnection::new(connector, server_name).ok()?;
    let sock = std::net::TcpStream::connect((host.as_str(), port)).ok()?;
    let _ = sock.set_read_timeout(Some(timeout));
    let _ = sock.set_write_timeout(Some(timeout));
    let mut tls = rustls::StreamOwned::new(conn, sock);
    // Force handshake by writing zero-length? Reading will progress handshake.
    use std::io::{Read, Write};
    // Trigger handshake with a minimal write/read cycle.
    let _ = tls.write(b"");
    let mut buf = [0u8; 1];
    let _ = tls.read(&mut buf);

    let certs = tls.conn.peer_certificates()?;
    let leaf = certs.first()?;
    parse_leaf_cert(leaf.as_ref())
}

fn parse_leaf_cert(der: &[u8]) -> Option<TlsCertInfo> {
    use x509_parser::prelude::*;
    let (_, cert) = X509Certificate::from_der(der).ok()?;
    let subject = cert.subject().to_string();
    let issuer = cert.issuer().to_string();
    let nb = cert.validity().not_before.to_string();
    let na = cert.validity().not_after.to_string();
    let now = chrono::Utc::now().timestamp();
    // ASN.1 Time -> try parse via timestamp if available
    let is_expired = match cert.validity().not_after.timestamp() {
        ts if ts > 0 => Some(now > ts),
        _ => None,
    };
    let is_self_signed = Some(subject == issuer);
    let mut san = Vec::new();
    if let Ok(Some(ext)) = cert.subject_alternative_name() {
        for name in &ext.value.general_names {
            if let GeneralName::DNSName(d) = name {
                san.push(d.to_string());
            }
        }
    }
    san.truncate(8);
    Some(TlsCertInfo {
        subject: Some(subject.chars().take(160).collect()),
        issuer: Some(issuer.chars().take(160).collect()),
        not_before: Some(nb),
        not_after: Some(na),
        is_expired,
        is_self_signed,
        san,
    })
}

/// Accept any cert — we only extract metadata for IR, not trust decisions.
#[derive(Debug)]
struct NoCertVerify;

impl rustls::client::danger::ServerCertVerifier for NoCertVerify {
    fn verify_server_cert(
        &self,
        _end_entity: &rustls_pki_types::CertificateDer<'_>,
        _intermediates: &[rustls_pki_types::CertificateDer<'_>],
        _server_name: &rustls_pki_types::ServerName<'_>,
        _ocsp_response: &[u8],
        _now: rustls_pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &rustls_pki_types::CertificateDer<'_>,
        _dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &rustls_pki_types::CertificateDer<'_>,
        _dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        rustls::crypto::ring::default_provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

#[cfg(test)]
mod tls_parse_tests {
    use super::parse_leaf_cert;

    #[test]
    fn parse_leaf_rejects_garbage() {
        assert!(parse_leaf_cert(b"not-a-cert").is_none());
    }
}
