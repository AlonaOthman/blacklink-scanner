//! Shared URL normalize/dedup/domain helpers for crawler extractors.
//!
//! Unit tests: `util_host_plausibility_tests` / `util_crawlable_api_seed_tests` (#2136).
use scraper::ElementRef;
use url::{form_urlencoded, Url};

use crate::model::*;

pub(super) fn source_priority(source_tag: &str) -> u8 {
    // Lower wins on dedup. Structured inject peels beat CMS window markers and generic text peels.
    // Rationale: RestTemplate/etc. can also trip CMS_MARKER windows and re-tag the same URL as
    // cms-injection; alphabetical same-priority ties previously kept cms over server/js.
    match source_tag {
        "redirect-param" => 0,
        "js-redirect" | "meta-refresh" | "http-refresh" | "base-hijack" | "spa-router"
        | "sw-worker" => 1,
        "a" | "area" | "iframe" | "frame" | "form" | "input" | "button" | "object" | "embed" => 2,
        "canonical" | "alternate" | "amphtml" => 3,
        "meta-url" | "structured-data" => 3,
        "form-get" => 3,
        // Strong IR peels — absolute URL recovery with explicit language/API carriers.
        "server-injection" | "template-injection" => 3,
        "html-template" | "noscript" | "srcdoc" => 4,
        "script" | "link" | "link-resource" | "img" | "source" | "video" | "audio" | "track" => 4,
        "blockquote" | "q" | "ins" | "del" => 4,
        "data-url" | "data-href" | "data-link" | "data-src" | "data-target" | "data-redirect"
        | "data-url-template" | "data-original" | "data-lazy-src" | "data-bg" => 4,
        "javascript" | "js-bundle" | "event-handler" | "js-obfuscated" | "js-rendered"
        | "js-chunk" | "importmap" | "modulepreload" | "css" | "css-import" | "inline-style" => 5,
        // CMS path/window markers are useful but weaker provenance than structured peels / JS carriers.
        "cms-injection" => 6,
        "quoted-page" | "comment-page" | "comment-injection" | "value-url" | "json-embedded"
        | "json-field" | "percent-encoded" | "data-html" | "svg-xlink" | "robots-meta"
        | "pack-rule" => 6,
        "raw-url" | "escaped-url" => 9,
        _ => 6,
    }
}

pub(super) fn push_link(
    raw: &str,
    source_tag: &str,
    visible: bool,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let unescaped = unescape_common_url_text(raw.trim());
    let raw = unescaped
        .trim()
        .trim_end_matches(['`', ',', ';', '.', ')', ']', '}', '\\']);
    if should_skip_raw_link(raw) {
        return;
    }

    let normalized = normalize_raw_link(raw, base);

    let resolved = match base.join(&normalized) {
        Ok(url) => url,
        Err(_) => return,
    };

    push_resolved_link(raw, source_tag, visible, &resolved, site_domain, links);

    for nested in extract_nested_url_values(&resolved) {
        let normalized = normalize_raw_link(&nested, base);
        if let Ok(nested_url) = base.join(&normalized) {
            push_resolved_link(
                &nested,
                "redirect-param",
                false,
                &nested_url,
                site_domain,
                links,
            );
        }
    }
}

/// Remove zero-width / BOM / soft-hyphen noise used to break URL scanners (SEO steganography).
pub(super) fn strip_zero_width_chars(raw: &str) -> String {
    raw.chars()
        .filter(|c| {
            !matches!(
                *c,
                '\u{200b}' // ZWSP
                | '\u{200c}' // ZWNJ
                | '\u{200d}' // ZWJ
                | '\u{2060}' // word joiner
                | '\u{feff}' // BOM / ZWNBSP
                | '\u{00ad}' // soft hyphen
                | '\u{180e}' // mongolian vowel separator (historic)
            )
        })
        .collect()
}

pub(super) fn unescape_common_url_text(raw: &str) -> String {
    strip_zero_width_chars(&decode_common_html_entities(raw))
        .replace("\\/", "/")
        .replace("\\u002f", "/")
        .replace("\\u002F", "/")
        .replace("\\U002f", "/")
        .replace("\\U002F", "/")
        .replace("\\u003a", ":")
        .replace("\\u003A", ":")
        .replace("\\U003a", ":")
        .replace("\\U003A", ":")
        .replace("\\u003f", "?")
        .replace("\\u003F", "?")
        .replace("\\U003f", "?")
        .replace("\\U003F", "?")
        .replace("\\u003d", "=")
        .replace("\\u003D", "=")
        .replace("\\U003d", "=")
        .replace("\\U003D", "=")
        .replace("\\u0026", "&")
        .replace("\\U0026", "&")
}

pub(super) fn decode_common_html_entities(raw: &str) -> String {
    raw.replace("&amp;", "&")
        .replace("&#38;", "&")
        .replace("&#x26;", "&")
        .replace("&#X26;", "&")
        .replace("&quot;", "\"")
        .replace("&#34;", "\"")
        .replace("&#x22;", "\"")
        .replace("&#X22;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&#X27;", "'")
}

/// Enterprise FP gate: reject obfuscation leftovers mistaken as hosts
/// (sohu/sina-class JS noise: no-dot tokens, entity garbage, query junk).
/// Defensive IR only — drops non-DNS garbage so analysts see real external IOCs.
pub(super) fn is_plausible_http_host(host: &str) -> bool {
    let host = host
        .trim()
        .trim_matches(|c| matches!(c, '.' | ',' | '`' | '\'' | '"'));
    if host.is_empty() || host.len() > 253 {
        return false;
    }
    let lower = host.to_ascii_lowercase();
    if lower == "localhost" {
        return true;
    }
    // Bracketed IPv6 (basic shape check)
    if lower.starts_with('[') && lower.ends_with(']') {
        let inner = &lower[1..lower.len() - 1];
        return !inner.is_empty()
            && inner.len() <= 45
            && inner
                .chars()
                .all(|c| c.is_ascii_hexdigit() || c == ':' || c == '.');
    }
    // IPv4 dotted-quad (reject leading zeros / out-of-range octets)
    if lower.chars().all(|c| c.is_ascii_digit() || c == '.') {
        let parts: Vec<&str> = lower.split('.').collect();
        if parts.len() != 4 {
            return false;
        }
        return parts.iter().all(|p| {
            if p.is_empty() || p.len() > 3 || (p.len() > 1 && p.starts_with('0')) {
                return false;
            }
            matches!(p.parse::<u16>(), Ok(n) if n <= 255)
        });
    }
    // DNS name must contain a dot (single labels are FP magnets: autoplaytime, asc_ffjgebm)
    if !lower.contains('.') {
        return false;
    }
    // Sina/portal JS leftovers: //document.getElementById( parsed as host document.getelementbyid
    if looks_like_js_dom_api_host(&lower) {
        return false;
    }
    // HTML / query / encoding junk in host
    if lower.chars().any(|c| {
        matches!(
            c,
            '&' | '%'
                | '<'
                | '>'
                | '"'
                | '\''
                | ' '
                | '?'
                | '#'
                | '/'
                | '\\'
                | '@'
                | ';'
                | '='
                | '+'
                | '{'
                | '}'
                | '|'
                | '^'
                | '`'
                | '*'
        )
    }) {
        return false;
    }
    let labels: Vec<&str> = lower.split('.').collect();
    if labels.len() < 2 {
        return false;
    }
    let tld = labels[labels.len() - 1];
    if tld.len() < 2 {
        return false;
    }
    let tld_ok = tld.chars().all(|c| c.is_ascii_alphabetic())
        || (tld.starts_with("xn--")
            && tld.len() > 4
            && tld[4..]
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-'));
    if !tld_ok {
        return false;
    }
    for label in &labels {
        if label.is_empty() || label.len() > 63 {
            return false;
        }
        if label.starts_with('-') || label.ends_with('-') {
            return false;
        }
        if !label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return false;
        }
    }
    true
}

/// Portal/JS FP: protocol-relative scrape of DOM APIs (//document.getElementById(...)).
fn looks_like_js_dom_api_host(host_lower: &str) -> bool {
    const FRAGMENTS: &[&str] = &[
        "getelementbyid",
        "getelementsby",
        "queryselector",
        "addeventlistener",
        "createelement",
        "appendchild",
        "innerhtml",
        "outerhtml",
        "localstorage",
        "sessionstorage",
        "xmlhttprequest",
        "document.write",
        "createobjecturl",
        "fromcharcode",
    ];
    if FRAGMENTS.iter().any(|f| host_lower.contains(f)) {
        return true;
    }
    // object.property JS globals mistaken for hosts (//json.parse, //window.location).
    // Only reject short two-label shapes — real multi-label DNS like json.bad.example
    // must pass (v3 #190 fixture coverage / IR SEO JSON carriers).
    const PREFIXES: &[&str] = &[
        "document.",
        "window.",
        "location.",
        "console.",
        "math.",
        "json.",
        "object.",
        "array.",
        "string.",
        "promise.",
        "navigator.",
        "history.",
        "process.",
        "module.",
        "global.",
        "self.",
    ];
    if host_lower.chars().filter(|c| *c == '.').count() != 1 {
        return false;
    }
    PREFIXES.iter().any(|p| host_lower.starts_with(p))
}

pub(super) fn push_resolved_link(
    raw: &str,
    source_tag: &str,
    visible: bool,
    resolved: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let domain = resolved.host_str().unwrap_or_default().to_string();
    if domain.is_empty() || !is_plausible_http_host(&domain) {
        return;
    }
    let link_type = if is_associated_domain(&domain, site_domain) {
        LinkType::Internal
    } else {
        LinkType::External
    };

    links.push(ExtractedLink {
        href: raw.to_string(),
        resolved_url: Some(resolved.to_string()),
        link_type,
        source_tag: source_tag.to_string(),
        visible,
        source_file: String::new(),
        line_hint: None,
    });
}

pub(super) fn normalize_raw_link(raw: &str, base: &Url) -> String {
    if raw.starts_with("//") {
        format!("{}:{}", base.scheme(), raw)
    } else {
        raw.to_string()
    }
}

pub(super) fn extract_nested_url_values(url: &Url) -> Vec<String> {
    let mut urls = Vec::new();
    for (_, value) in url.query_pairs() {
        for candidate in nested_url_candidates(value.trim()) {
            if !urls.contains(&candidate) {
                urls.push(candidate);
            }
        }
    }
    if let Some(fragment) = url.fragment() {
        for value in fragment_nested_values(fragment) {
            for candidate in nested_url_candidates(&value) {
                if !urls.contains(&candidate) {
                    urls.push(candidate);
                }
            }
        }
    }
    urls
}

pub(super) fn fragment_nested_values(fragment: &str) -> Vec<String> {
    let mut values = Vec::new();
    for candidate in [
        fragment,
        fragment
            .split_once('?')
            .map(|(_, query)| query)
            .unwrap_or(""),
    ] {
        if candidate.is_empty() {
            continue;
        }
        if looks_like_redirect_value(candidate) {
            values.push(candidate.to_string());
        }
        for (_, value) in form_urlencoded::parse(candidate.as_bytes()) {
            let value = value.trim();
            if !value.is_empty() {
                values.push(value.to_string());
            }
        }
    }
    values.sort();
    values.dedup();
    values
}

pub(super) fn nested_url_candidates(value: &str) -> Vec<String> {
    let mut candidates = Vec::new();
    let mut current = value.trim().to_string();
    for _ in 0..=3 {
        if looks_like_absolute_or_scheme_relative_url(&current) {
            candidates.push(current.clone());
            break;
        }
        let Some(decoded) = percent_decode_once(&current) else {
            break;
        };
        let decoded = decoded.trim().to_string();
        if decoded == current {
            break;
        }
        current = decoded;
    }
    candidates
}

pub(super) fn looks_like_absolute_or_scheme_relative_url(value: &str) -> bool {
    value.starts_with("http://") || value.starts_with("https://") || value.starts_with("//")
}

pub(super) fn is_probable_page_path(value: &str) -> bool {
    let value = value.trim();
    if value.contains(char::is_whitespace) || should_skip_raw_link(value) {
        return false;
    }
    let path = value.split(['?', '#']).next().unwrap_or(value);
    let Some(segment) = path.rsplit('/').next() else {
        return false;
    };
    let Some(ext) = segment.rsplit('.').next() else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "html"
            | "htm"
            | "xhtml"
            | "php"
            | "asp"
            | "aspx"
            | "jsp"
            | "jspx"
            | "do"
            | "action"
            | "shtml"
            | "cfm"
            | "cgi"
    )
}

pub(super) fn percent_decode_once(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    if !bytes.contains(&b'%') {
        return None;
    }

    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    let mut changed = false;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) =
                (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
            {
                out.push((high << 4) | low);
                index += 3;
                changed = true;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }

    changed.then(|| String::from_utf8_lossy(&out).into_owned())
}

pub(super) fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

pub(super) fn should_skip_raw_link(raw: &str) -> bool {
    let lower = raw.trim().to_ascii_lowercase();
    // Namespace URIs and schema boilerplate are not blacklink carriers.
    if lower.contains("w3.org/")
        || lower.contains("schemas.microsoft.com/")
        || lower.contains("schema.org/")
        || lower.contains("xmlns.com/")
        || lower.contains("www.w3.org/")
    {
        return true;
    }

    if raw.is_empty()
        || raw.starts_with('#')
        || raw.starts_with("javascript:")
        || raw.starts_with("mailto:")
        || raw.starts_with("tel:")
        || raw.starts_with("data:")
    {
        return true;
    }

    // Early reject absolute / protocol-relative hosts that fail DNS plausibility
    // (sohu/sina-class JS/CSS ciphertext: //asc_ffJgeBM, entity garbage, etc.).
    // Defense-in-depth with push_resolved_link gate; also avoids wasteful Url::join.
    if let Some(host_hint) = absolute_or_protocol_relative_host_hint(raw) {
        if !is_plausible_http_host(host_hint) {
            return true;
        }
    }

    // Skip protocol-relative / absolute hosts that are clearly str_rot13 ciphertext
    // of common domains (e.g. //pzf.ebg.onq.rknzcyr from uggcf://...example).
    if looks_like_rot13_ciphertext_url(raw) {
        return true;
    }
    false
}

/// Cheap host extraction for absolute / protocol-relative raw tokens (pre-Url parse).
/// Strips optional userinfo and stops at path/query/fragment or HTML/entity junk.
fn absolute_or_protocol_relative_host_hint(raw: &str) -> Option<&str> {
    let s = raw.trim();
    let rest = if let Some(r) = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("HTTPS://"))
    {
        r
    } else if let Some(r) = s
        .strip_prefix("http://")
        .or_else(|| s.strip_prefix("HTTP://"))
    {
        r
    } else if let Some(r) = s.strip_prefix("//") {
        r
    } else {
        return None;
    };

    // Authority ends at path / query / fragment (do not cut on '@' yet — userinfo).
    let authority = rest
        .split(|c: char| matches!(c, '/' | '?' | '#' | '\\'))
        .next()
        .unwrap_or("");
    if authority.is_empty() {
        return None;
    }

    // Bracketed IPv6: keep [..] intact for is_plausible_http_host.
    if authority.starts_with('[') {
        let end = authority.find(']')?;
        return Some(&authority[..=end]);
    }

    // user:pass@host → host side. Sohu-class ciphertext may embed '@' as noise
    // (e.g. ...GfBF:@>Lgj...); only treat as userinfo when host side looks real.
    let host_port = if let Some((_user, host)) = authority.rsplit_once('@') {
        let host_looks_real = host.starts_with('[')
            || host
                .chars()
                .next()
                .map(|c| c.is_ascii_alphanumeric())
                .unwrap_or(false);
        if host_looks_real {
            host
        } else {
            authority
        }
    } else {
        authority
    };

    // Cut at first character that cannot appear in a DNS host or :port.
    // Sohu/sina-class tokens often continue as //asc_xxx<entity junk...
    let host_port = host_port
        .split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':')))
        .next()
        .unwrap_or("")
        .trim_matches(|c| matches!(c, '.' | ',' | ':'));

    // Strip trailing :port (digits only).
    let host = if let Some((h, port)) = host_port.rsplit_once(':') {
        if !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) {
            h
        } else {
            host_port
        }
    } else {
        host_port
    };

    if host.is_empty() {
        None
    } else {
        Some(host)
    }
}

fn rot13_char(c: char) -> char {
    match c {
        'a'..='z' => (((c as u8 - b'a' + 13) % 26) + b'a') as char,
        'A'..='Z' => (((c as u8 - b'A' + 13) % 26) + b'A') as char,
        _ => c,
    }
}

fn looks_like_rot13_ciphertext_url(raw: &str) -> bool {
    let s = raw.trim();
    let host_part = s
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("//")
        .split(|c| c == '/' || c == '?' || c == '#')
        .next()
        .unwrap_or("");
    if host_part.is_empty() || !host_part.contains('.') {
        return false;
    }
    // Only consider letter-heavy hosts (rot13 of domains)
    if host_part.chars().any(|c| c.is_ascii_digit()) {
        return false;
    }
    let decoded: String = host_part.chars().map(rot13_char).collect();
    let d = decoded.to_ascii_lowercase();
    // If rot13 produces a much more "domain-like" English TLD host, original is ciphertext.
    let looks_decoded = d.ends_with(".example")
        || d.ends_with(".com")
        || d.ends_with(".net")
        || d.ends_with(".org")
        || d.ends_with(".bad.example")
        || d.contains("example.com")
        || d.contains("bad.example");
    let host_l = host_part.to_ascii_lowercase();
    let looks_cipher = host_l.ends_with(".rknzcyr")
        || host_l.contains("rknzcyr")
        || host_l.starts_with("pzf.")
        || host_l.starts_with("uggcf");
    looks_decoded && (looks_cipher || d != host_l)
}

pub fn is_crawlable_page_url(raw: &str) -> bool {
    let Ok(url) = Url::parse(raw) else {
        return false;
    };

    if !matches!(url.scheme(), "http" | "https") {
        return false;
    }

    let path = url.path().to_ascii_lowercase();
    if is_probable_api_path(&path) {
        return false;
    }
    let Some(segment) = path.rsplit('/').next() else {
        return true;
    };

    if !segment.contains('.') {
        return true;
    }

    let Some(ext) = segment.rsplit('.').next() else {
        return true;
    };

    matches!(
        ext,
        "html"
            | "htm"
            | "xhtml"
            | "php"
            | "asp"
            | "aspx"
            | "jsp"
            | "jspx"
            | "do"
            | "action"
            | "shtml"
            | "cfm"
            | "cgi"
    )
}

pub(super) fn is_probable_api_path(path: &str) -> bool {
    path.contains("/api/")
        || path.contains("/rest/")
        || path.contains("/wp-json/")
        || path.contains("/json/")
        || path.contains("/ajax/")
        || path.ends_with("/api")
        || path.ends_with("/rest")
        || path.ends_with("/graphql")
}

pub fn normalize_crawl_url(raw: &str) -> Option<String> {
    let mut url = Url::parse(raw).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    canonicalize_basic_url(&mut url);

    let query = url.query().map(|q| {
        q.split('&')
            .filter(|part| {
                let key = part
                    .split('=')
                    .next()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                !is_trivial_tracking_param(&key)
            })
            .collect::<Vec<_>>()
            .join("&")
    });
    url.set_query(query.as_deref().filter(|q| !q.is_empty()));

    Some(url.to_string())
}

pub fn crawl_dedup_key(raw: &str, policy: &str) -> Option<String> {
    let mut url = Url::parse(raw).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    canonicalize_basic_url(&mut url);

    match policy.to_ascii_lowercase().as_str() {
        "path" => {
            url.set_query(None);
            Some(url.to_string())
        }
        "full" => {
            normalize_dedup_query(&mut url, |key, _| !is_trivial_tracking_param(key));
            Some(url.to_string())
        }
        _ => {
            let path = url.path().to_string();
            let search_result_path = is_probable_search_result_path(&path);
            let listing_path = is_probable_listing_path(&path);
            normalize_dedup_query(&mut url, |key, value| {
                should_keep_smart_query_param(key, value, search_result_path, listing_path)
            });
            Some(url.to_string())
        }
    }
}

pub(super) fn canonicalize_basic_url(url: &mut Url) {
    url.set_fragment(None);
    if let Some(host) = url.host_str().map(|host| host.to_ascii_lowercase()) {
        let _ = url.set_host(Some(&host));
    }

    let mut path = url
        .path()
        .split('/')
        .map(|segment| segment.split(';').next().unwrap_or(segment))
        .collect::<Vec<_>>()
        .join("/");
    if path.is_empty() {
        path.push('/');
    }

    let lower_path = path.to_ascii_lowercase();
    for index_name in [
        "/index.html",
        "/index.htm",
        "/index.php",
        "/default.htm",
        "/default.html",
        "/default.aspx",
    ] {
        if lower_path.ends_with(index_name) {
            let keep_len = path.len().saturating_sub(index_name.len()).max(1);
            path.truncate(keep_len);
            if !path.ends_with('/') {
                path.push('/');
            }
            break;
        }
    }
    url.set_path(&path);
}

pub(super) fn normalize_dedup_query(url: &mut Url, keep: impl Fn(&str, &str) -> bool) {
    let mut kept_pairs = url
        .query_pairs()
        .filter_map(|(key, value)| {
            let key_lower = key.to_ascii_lowercase();
            let value = value.to_string();
            if keep(&key_lower, &value) {
                Some((key_lower, value))
            } else {
                None
            }
        })
        .collect::<Vec<_>>();

    kept_pairs.sort();
    kept_pairs.dedup();
    url.set_query(None);
    if !kept_pairs.is_empty() {
        let mut query = url.query_pairs_mut();
        for (key, value) in kept_pairs {
            query.append_pair(&key, &value);
        }
    }
}

pub(super) fn is_trivial_tracking_param(key: &str) -> bool {
    key.starts_with("utm_")
        || key.starts_with("_hs")
        || key.starts_with("wt.")
        || key.starts_with("pk_")
        || key.starts_with("at_")
        || key.starts_with("__cf_chl")
        || key.starts_with("cf_chl")
        || matches!(
            key,
            "fbclid"
                | "gclid"
                | "msclkid"
                | "yclid"
                | "_ga"
                | "_gl"
                | "mc_cid"
                | "mc_eid"
                | "icid"
                | "ocid"
                | "linkid"
                | "clickfrom"
                | "subch"
                | "source_ext"
                | "pos"
                | "scm"
                | "pcm"
                | "edtcode"
                | "edtsign"
                | "ace"
                | "txid"
                | "adchannelid"
                | "fromsource"
                | "yb_channel"
                | "package_type"
                | "hidestatusbar"
                | "intcmp"
                | "acquisitiondata"
                | "refpvid"
                | "abcmp"
                | "adgroup"
                | "componenteventparams"
                | "hpt"
                | "iid"
                | "pvid"
                | "spmtag"
                | "babelchannel"
                | "lnk"
                | "itsct"
                | "itscg"
                | "sgfl"
                | "sspagename"
                | "spm"
                | "from"
                | "source"
                | "ref"
                | "referrer"
                | "form"
                | "qs"
                | "ver"
                | "version"
                | "sid"
                | "session"
                | "sessionid"
                | "jsessionid"
                | "phpsessid"
                | "aspsessionid"
                | "enc"
                | "adid"
                | "ad_id"
                | "campaign"
                | "campaignid"
                | "creative"
                | "creativeid"
                | "device"
                | "matchtype"
                | "network"
                | "placement"
        )
}

pub(super) fn should_keep_smart_query_param(
    key: &str,
    value: &str,
    search_result_path: bool,
    listing_path: bool,
) -> bool {
    if is_trivial_tracking_param(key) {
        return false;
    }
    if value.is_empty() {
        return false;
    }
    if is_redirect_like_param(key) && looks_like_redirect_value(value) {
        return true;
    }
    if is_default_pagination_value(key, value) {
        return false;
    }
    if search_result_path && is_search_variant_param(key) {
        return false;
    }
    if listing_path && is_faceted_listing_param(key) {
        return false;
    }

    matches!(
        key,
        "id" | "pid"
            | "page"
            | "p"
            | "q"
            | "query"
            | "s"
            | "search"
            | "keyword"
            | "wd"
            | "cid"
            | "cat"
            | "category"
            | "type"
            | "lang"
            | "locale"
    )
}

pub(super) fn is_redirect_like_param(key: &str) -> bool {
    matches!(
        key,
        "url"
            | "u"
            | "target"
            | "redirect"
            | "redirect_url"
            | "return"
            | "returnurl"
            | "next"
            | "go"
            | "to"
            | "link"
            | "href"
            | "src"
    )
}

pub(super) fn looks_like_redirect_value(value: &str) -> bool {
    let mut current = value.trim().to_string();
    for _ in 0..=3 {
        let lower = current.to_ascii_lowercase();
        if lower.starts_with("http://")
            || lower.starts_with("https://")
            || lower.starts_with("//")
            || lower.starts_with('/')
        {
            return true;
        }
        let Some(decoded) = percent_decode_once(&current) else {
            break;
        };
        let decoded = decoded.trim().to_string();
        if decoded == current {
            break;
        }
        current = decoded;
    }
    false
}

pub(super) fn is_default_pagination_value(key: &str, value: &str) -> bool {
    matches!(key, "page" | "p" | "start" | "offset") && matches!(value, "0" | "1")
}

pub(super) fn is_search_variant_param(key: &str) -> bool {
    matches!(
        key,
        "q" | "query"
            | "k"
            | "key"
            | "s"
            | "search"
            | "keyword"
            | "wd"
            | "wq"
            | "filters"
            | "first"
            | "pq"
            | "sp"
            | "sc"
    )
}

pub(super) fn is_probable_search_result_path(path: &str) -> bool {
    path.split('/').any(|segment| {
        let segment = segment.to_ascii_lowercase();
        matches!(
            segment.as_str(),
            "search" | "results" | "result" | "find" | "query" | "so"
        ) || (segment.contains("search") && !segment.contains("research"))
            || segment.ends_with("-results")
            || segment.ends_with("_results")
    })
}

pub(super) fn is_faceted_listing_param(key: &str) -> bool {
    matches!(
        key,
        "q" | "query"
            | "k"
            | "key"
            | "s"
            | "search"
            | "keyword"
            | "wd"
            | "wq"
            | "page"
            | "p"
            | "currentpage"
            | "start"
            | "offset"
            | "tab"
            | "sort"
            | "order"
            | "filter"
            | "filters"
            | "cat"
            | "category"
            | "topic"
            | "topics"
            | "tag"
            | "tags"
            | "type"
            | "color"
            | "size"
            | "brand"
            | "price"
            | "min"
            | "max"
            | "delta"
            | "include"
            | "family"
            | "theme"
            | "display"
    )
}

pub(super) fn is_probable_listing_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.split('/').any(|segment| {
        matches!(
            segment,
            "list"
                | "lists"
                | "category"
                | "categories"
                | "collection"
                | "collections"
                | "catalog"
                | "products"
                | "items"
                | "questions"
                | "topics"
                | "tags"
                | "tag"
                | "archive"
                | "archives"
                | "newsletters"
                | "programs"
                | "resources"
                | "shop"
                | "store"
                | "marketplace"
                | "library"
        ) || segment.ends_with("list")
            || segment.ends_with("list.html")
            || segment.contains("category")
            || segment.contains("collection")
            || segment.contains("catalog")
            || segment.contains("library")
    })
}

pub fn site_scope_domain(host: &str) -> String {
    let labels: Vec<&str> = host.split('.').filter(|part| !part.is_empty()).collect();
    if labels.len() <= 2 {
        return host.to_ascii_lowercase();
    }

    let second_level_suffixes = [
        "com.cn", "net.cn", "org.cn", "gov.cn", "edu.cn", "co.uk", "org.uk", "ac.uk", "com.au",
        "net.au", "org.au", "co.jp", "ne.jp", "or.jp",
    ];
    let last_two = labels[labels.len() - 2..].join(".");
    if second_level_suffixes.contains(&last_two.as_str()) && labels.len() >= 3 {
        return labels[labels.len() - 3..].join(".").to_ascii_lowercase();
    }

    labels[labels.len() - 2..].join(".").to_ascii_lowercase()
}

pub fn is_associated_domain(host: &str, site_domain: &str) -> bool {
    let host = host.to_ascii_lowercase();
    host == site_domain || host.ends_with(&format!(".{}", site_domain))
}

/// Element + ancestor visibility for SEO blacklink hide containers.
///
/// Child links inside `display:none` / offscreen parents must inherit non-visible,
/// which plain `element.html()` self-checks miss when the hide style is only on ancestors.
pub(super) fn check_element_visibility(element: &ElementRef<'_>) -> bool {
    // Own open-tag signature first (attributes only; avoids child style false matches).
    if is_hidden_by_signature(&element_attr_signature(element), HideScope::SelfNode) {
        return false;
    }
    // Walk ancestors for container-level concealment used by SEO injectors.
    let mut current = element.parent().and_then(ElementRef::wrap);
    let mut depth = 0u8;
    while let Some(parent) = current {
        if depth >= 12 {
            break;
        }
        if is_hidden_by_signature(&element_attr_signature(&parent), HideScope::Ancestor) {
            return false;
        }
        current = parent.parent().and_then(ElementRef::wrap);
        depth += 1;
    }
    true
}

#[derive(Clone, Copy)]
enum HideScope {
    SelfNode,
    Ancestor,
}

fn element_attr_signature(element: &ElementRef<'_>) -> String {
    let mut parts = Vec::with_capacity(8);
    let value = element.value();
    for (name, attr_value) in value.attrs() {
        let n = name.to_ascii_lowercase();
        if matches!(
            n.as_str(),
            "style" | "class" | "hidden" | "aria-hidden" | "type" | "width" | "height"
        ) || n.starts_with("data-")
        {
            parts.push(format!("{n}=\"{attr_value}\""));
        }
    }
    // Boolean hidden attribute without value
    if value.attrs().any(|(n, _)| n.eq_ignore_ascii_case("hidden")) {
        parts.push(" hidden".to_string());
    }
    parts.join(" ")
}

fn is_hidden_by_signature(sig: &str, scope: HideScope) -> bool {
    let lower = sig.to_lowercase();
    if lower.is_empty() {
        return false;
    }

    // Form/ARIA/boolean hidden attributes
    if lower.contains("type=\"hidden\"")
        || lower.contains("type='hidden'")
        || lower.contains("aria-hidden=\"true\"")
        || lower.contains("aria-hidden='true'")
        || lower.contains("hidden=\"\"")
        || lower.contains("hidden=\"hidden\"")
        || lower.contains("hidden='hidden'")
        || lower.contains(" hidden")
    {
        return true;
    }

    // Zero-size iframe/embed attrs (width="0" height="0" / 1x1 pixels) — classic cloaking.
    if lower.contains("width=\"0\"")
        || lower.contains("width='0'")
        || lower.contains("height=\"0\"")
        || lower.contains("height='0'")
        || lower.contains("width=\"1\"")
        || lower.contains("width='1'")
        || lower.contains("height=\"1\"")
        || lower.contains("height='1'")
    {
        return true;
    }
    // class token "hidden" / "d-none" on self only (avoid ancestor class noise)
    if matches!(scope, HideScope::SelfNode)
        && (lower.contains("class=\"hidden\"")
            || lower.contains("class='hidden'")
            || lower.contains(" class=\"hidden ")
            || lower.contains(" class='hidden ")
            || lower.contains("class=\"d-none\"")
            || lower.contains(" d-none\""))
    {
        return true;
    }

    // Container / self style hides
    if lower.contains("display:none")
        || lower.contains("display: none")
        || lower.contains("visibility:hidden")
        || lower.contains("visibility: hidden")
        || lower.contains("visibility:collapse")
        || lower.contains("visibility: collapse")
        || lower.contains("opacity:0")
        || lower.contains("opacity: 0")
        || lower.contains("opacity:0.0")
        || lower.contains("opacity: 0.0")
        || lower.contains("opacity:0.01")
        || lower.contains("opacity: 0.01")
        || lower.contains("opacity:.0")
        || lower.contains("opacity: .0")
        || lower.contains("filter:alpha(opacity=0)")
        || lower.contains("filter:opacity(0")
        || lower.contains("filter: opacity(0")
    {
        return true;
    }

    if lower.contains("clip-path:inset(50%")
        || lower.contains("clip-path: inset(50%")
        || lower.contains("clip-path:inset(100%")
        || lower.contains("clip-path: inset(100%")
        || lower.contains("clip-path:circle(0")
        || lower.contains("clip-path: circle(0")
        || lower.contains("clip:rect(0")
        || lower.contains("clip: rect(0")
        || lower.contains("transform:scale(0")
        || lower.contains("transform: scale(0")
        || lower.contains("transform:scale3d(0")
        || lower.contains("transform: scale3d(0")
        // #80 modern cloak
        || lower.contains("content-visibility:hidden")
        || lower.contains("content-visibility: hidden")
        || lower.contains("mix-blend-mode:difference")
        || lower.contains("mix-blend-mode: difference")
        || lower.contains("mix-blend-mode:color")
        || lower.contains("mix-blend-mode: color")
        || lower.contains("filter:opacity(0")
        || lower.contains("filter: opacity(0")
        || lower.contains("backdrop-filter:opacity(0")
        // #86 additional SEO cloak carriers
        || lower.contains("-webkit-text-fill-color:transparent")
        || lower.contains("-webkit-text-fill-color: transparent")
        || lower.contains("opacity:0.001")
        || lower.contains("opacity: 0.001")
        || lower.contains("opacity:.001")
        || lower.contains("opacity: .001")
        || lower.contains("font-size:0.01")
        || lower.contains("font-size: 0.01")
        || lower.contains("font-size:.01px")
        || lower.contains("font-size: .01px")
    {
        return true;
    }

    // Offscreen containers (common SEO)
    if (lower.contains("position:absolute")
        || lower.contains("position: absolute")
        || lower.contains("position:fixed")
        || lower.contains("position: fixed"))
        && (lower.contains("left:-")
            || lower.contains("left: -")
            || lower.contains("top:-")
            || lower.contains("top: -")
            || lower.contains("right:-")
            || lower.contains("right: -")
            || lower.contains("left:-9999")
            || lower.contains("left: -9999")
            || lower.contains("top:-9999")
            || lower.contains("top: -9999")
            || lower.contains("margin-left:-9999")
            || lower.contains("margin-left: -9999")
            || lower.contains("margin-top:-9999")
            || lower.contains("margin-top: -9999"))
    {
        return true;
    }

    if lower.contains("text-indent:-9999")
        || lower.contains("text-indent: -9999")
        || lower.contains("text-indent:-999")
        || lower.contains("text-indent: -999")
    {
        return true;
    }

    // Zero-box / micro-box containers (incl. max-height:1px SEO cloaking)
    if (lower.contains("height:0")
        || lower.contains("height: 0")
        || lower.contains("max-height:0")
        || lower.contains("max-height: 0")
        || lower.contains("max-height:1px")
        || lower.contains("max-height: 1px")
        || lower.contains("width:0")
        || lower.contains("width: 0")
        || lower.contains("width:1px")
        || lower.contains("width: 1px")
        || lower.contains("height:1px")
        || lower.contains("height: 1px"))
        && (lower.contains("overflow:hidden")
            || lower.contains("overflow: hidden")
            || lower.contains("font-size:0")
            || lower.contains("font-size: 0")
            || matches!(scope, HideScope::SelfNode))
    {
        return true;
    }

    // Self-level micro-text SEO (do not inherit pure color:transparent alone from ancestors
    // unless combined with other signals — color on parent alone is too noisy).
    match scope {
        HideScope::SelfNode => {
            if lower.contains("font-size:0")
                || lower.contains("font-size: 0")
                || lower.contains("font-size:1px")
                || lower.contains("font-size: 1px")
                || lower.contains("font-size:1pt")
                || lower.contains("font-size: 1pt")
                || lower.contains("line-height:0")
                || lower.contains("line-height: 0")
                || lower.contains("color:transparent")
                || lower.contains("color: transparent")
                || lower.contains("color:rgba(0,0,0,0)")
                || lower.contains("color: rgba(0,0,0,0)")
                || lower.contains("z-index:-")
                || lower.contains("z-index: -")
                || lower.contains("letter-spacing:-100")
                || lower.contains("letter-spacing: -100")
                || lower.contains("letter-spacing:-999")
                || lower.contains("letter-spacing: -999")
                || lower.contains("word-spacing:-100")
                || lower.contains("word-spacing: -100")
                || (lower.contains("text-shadow:none") && lower.contains("color:transparent"))
                // extreme negative letter-spacing alone (SEO micro-hide)
                || ((lower.contains("letter-spacing:-") || lower.contains("letter-spacing: -"))
                    && (lower.contains("font-size:0")
                        || lower.contains("font-size: 0")
                        || lower.contains("font-size:1px")
                        || lower.contains("font-size: 1px")
                        || lower.contains("opacity:0")
                        || lower.contains("opacity: 0")))
                || (lower.contains("white-space:nowrap")
                    && (lower.contains("overflow:hidden") || lower.contains("overflow: hidden"))
                    && (lower.contains("width:1px")
                        || lower.contains("width: 1px")
                        || lower.contains("height:1px")
                        || lower.contains("height: 1px")))
                || ((lower.contains("pointer-events:none") || lower.contains("pointer-events: none"))
                    && (lower.contains("opacity:0")
                        || lower.contains("opacity: 0")
                        || lower.contains("font-size:0")
                        || lower.contains("font-size: 0")))
                || lower.contains("sr-only")
                || lower.contains("visually-hidden")
                || lower.contains("u-hidden")
                || lower.contains("is-hidden")
                || lower.contains("hide-text")
            {
                return true;
            }
            // Legacy: overflow:hidden alone on self was previously treated as hidden.
            // Keep for self-style snippets that still use full HTML checks.
            if lower.contains("overflow:hidden") || lower.contains("overflow: hidden") {
                // only if also compact dimensions or clip-like
                if lower.contains("width:")
                    || lower.contains("height:")
                    || lower.contains("max-height")
                    || lower.contains("clip")
                {
                    return true;
                }
            }
        }
        HideScope::Ancestor => {
            // Parent font-size:0 is a classic SEO hide for whole link blocks.
            if lower.contains("font-size:0")
                || lower.contains("font-size: 0")
                || lower.contains("font-size:1px")
                || lower.contains("font-size: 1px")
            {
                return true;
            }
        }
    }

    false
}

#[cfg(test)]
#[path = "util_host_plausibility_tests.rs"]
mod host_plausibility_tests;

#[cfg(test)]
#[path = "util_crawlable_api_seed_tests.rs"]
mod crawlable_api_seed_tests;
