//! Core specialized peels (non-depth multi-stack rebuild) — modular split #2134.
//!
//! Owns keyword-gated rebuild peels referenced by the generated PEELS table
//! (`text_peels_prefilter.inc.rs`). Depth peels live in `text_peels_depth*`.
//! **No new peels in this slice** — relocate only.
//!
//! Secure-SDLC: defensive absolute-URL recovery only; budgeted via
//! `resource::MAX_PEEL_MATCHES`.

use regex::Regex;
use url::Url;

use super::super::text::re_cache;
use super::super::text::{
    decode_numeric_html_entities, expand_obfuscated_javascript, from_hex,
    try_decode_base64_to_utf8, try_decode_hex_to_utf8,
};
use super::super::util::*;
use crate::model::*;

pub(super) fn push_urls_from_decoded_blob(
    text: &str,
    source_tag: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let expanded = expand_obfuscated_javascript(text);
    let search = format!("{text}\n{expanded}");
    let url_re = &*re_cache::BLOB_ABS_URL;
    for u in url_re.captures_iter(&search) {
        if let Some(url) = u.get(1) {
            let candidate = url
                .as_str()
                .trim_end_matches([',', ';', '.', ')', ']', '}'])
                .to_string();
            push_link(&candidate, source_tag, false, base, site_domain, links);
        }
    }
}

/// PHP `strrev('...lru...')` URL rebuild (common SEO/malware loader).
pub(super) fn peel_strrev_url_tokens(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    // v3 #166: cheap keyword gate (was always-run empty prefilter gate).
    if !crate::resource::with_ascii_lowercase(html, |low| low.contains("strrev")) {
        return;
    }
    // Match strrev("...") even when SERVER_INJECT already saw it; reverse and hunt URLs.
    let re = &*re_cache::STRREV_ARG;
    let mut n = 0usize;
    for caps in re.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(raw) = caps.get(1) else { continue };
        let rev: String = raw.as_str().chars().rev().collect();
        if rev.contains("http://") || rev.contains("https://") || rev.contains("://") {
            push_urls_from_decoded_blob(&rev, "server-injection", base, site_domain, links);
            n += 1;
        }
    }
}

/// PHP `implode('', ['h','t','t','p', ...])` / `join('', [...])` char-array URL builders.
pub(super) fn peel_php_array_join_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    // v3 #166: skip implode/join char peels on clean HTML.
    if !crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("implode") || low.contains("join") || low.contains("array(")
    }) {
        return;
    }
    let re = &*re_cache::IMPLODE_JOIN_CHARS;
    let piece = &*re_cache::IMPLODE_JOIN_PIECE;
    let mut n = 0usize;
    for caps in re.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(body) = caps.get(1) else { continue };
        let mut built = String::new();
        for p in piece.captures_iter(body.as_str()) {
            if let Some(ch) = p.get(1) {
                built.push_str(ch.as_str());
            }
        }
        if built.starts_with("http://") || built.starts_with("https://") {
            push_link(&built, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// PHP `chr(104).chr(116)...` / `chr(0x68).chr(0x74)...` SEO/malware URL rebuild.

/// PHP `"ht"."tps://..."` string-dot concatenation URL rebuild (SEO/malware loaders) — budgeted #100.
/// Linear scan (no nested regex quantifiers) for enterprise-scale HTML safety.
pub(super) fn peel_php_dot_concat_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    if !crate::resource::with_ascii_lowercase(html, |low| {
        // Cheap gate: PHP string-dot cue + URL-ish fragments (avoid marketing title concats).
        (low.contains("\".") || low.contains("'.") || low.contains("\" .") || low.contains("' ."))
            && (low.contains("http")
                || low.contains("tps://")
                || low.contains("tp://")
                || low.contains("://")
                || low.contains(".bad.example")
                || low.contains(".com/")
                || low.contains(".php")
                || low.contains(".js"))
    }) {
        return;
    }

    let bytes = html.as_bytes();
    let mut n = 0usize;
    let mut i = 0usize;
    while i + 8 < bytes.len() && n < crate::resource::MAX_PEEL_MATCHES {
        let quote = bytes[i];
        if quote != b'"' && quote != b'\'' {
            i += 1;
            continue;
        }
        // Collect a chain of quoted pieces joined by `.`
        let mut joined = String::new();
        let mut parts = 0usize;
        let mut j = i;
        loop {
            if j >= bytes.len() || (bytes[j] != b'"' && bytes[j] != b'\'') {
                break;
            }
            let q = bytes[j];
            j += 1;
            let start_part = j;
            while j < bytes.len() {
                if bytes[j] == b'\\' {
                    j = (j + 2).min(bytes.len());
                    continue;
                }
                if bytes[j] == q {
                    break;
                }
                j += 1;
            }
            if j >= bytes.len() {
                break;
            }
            // append part (best-effort UTF-8)
            if let Ok(part) = std::str::from_utf8(&bytes[start_part..j]) {
                joined.push_str(part);
            }
            parts += 1;
            j += 1; // closing quote
                    // skip whitespace and a single dot
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'.' {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                // continue chain only if next is a quote
                if j < bytes.len() && (bytes[j] == b'"' || bytes[j] == b'\'') {
                    continue;
                }
            }
            break;
        }
        if parts >= 3
            && joined.len() >= 8
            && (joined.contains("http://")
                || joined.contains("https://")
                || joined.contains("://")
                || joined.contains("tps://")
                || (joined.contains('.') && joined.contains('/')))
        {
            push_urls_from_decoded_blob(&joined, "server-injection", base, site_domain, links);
            n += 1;
            i = j;
            continue;
        }
        i += 1;
    }
}

pub(super) fn extract_chr_concat_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    // v3 #166: chr() concat peels only when chr tokens exist.
    if !crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("chr(") || low.contains("chr (")
    }) {
        return;
    }
    let re = &*re_cache::CHR_RUN;
    let num_re = &*re_cache::CHR_NUM;
    let mut n_hits = 0usize;
    for m in re.find_iter(html) {
        if n_hits >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let mut out = String::new();
        for caps in num_re.captures_iter(m.as_str()) {
            let code = if let Some(hex) = caps.get(1) {
                u32::from_str_radix(hex.as_str(), 16).ok()
            } else if let Some(dec) = caps.get(2) {
                dec.as_str().parse::<u32>().ok()
            } else {
                None
            };
            if let Some(code) = code {
                if let Some(ch) = char::from_u32(code) {
                    out.push(ch);
                }
            }
        }
        if out.contains("http://") || out.contains("https://") || out.contains("://") {
            push_urls_from_decoded_blob(&out, "cms-injection", base, site_domain, links);
            n_hits += 1;
        }
    }
}

/// PHP rray_map("chr", [104,116,...]) URL rebuild (common SEO/malware loader).
pub(super) fn peel_array_map_chr_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    // v3 #166: array_map+chr peels only when both carriers may exist.
    if !crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("array_map") && low.contains("chr")
    }) {
        return;
    }
    let re = &*re_cache::ARRAY_MAP_CHR;
    let mut n = 0usize;
    for caps in re.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(nums) = caps.get(1) else { continue };
        let mut out = String::new();
        for part in nums.as_str().split(',') {
            let t = part.trim();
            if t.is_empty() {
                continue;
            }
            if let Ok(code) = t.parse::<u32>() {
                if let Some(ch) = char::from_u32(code) {
                    out.push(ch);
                }
            }
        }
        if out.contains("http://") || out.contains("https://") {
            push_urls_from_decoded_blob(&out, "server-injection", base, site_domain, links);
            n += 1;
        }
    }
}

/// Consecutive HTML numeric/hex entities that decode to absolute URLs (static/PHP dumps).
/// #87: also recover double-escaped `&amp;#...;` runs and allow whitespace between entities.
pub(super) fn peel_html_entity_url_runs(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    // Gate: plain `&#` OR double-escaped `&amp;#` (CMS text filters / JSON-in-HTML).
    let has_plain = html.contains("&#");
    let has_amp = html.contains("&amp;#") || html.contains("&AMP;#");
    if !has_plain && !has_amp {
        return;
    }
    let mut n = 0usize;
    // Pass 1: plain numeric entities (optional whitespace between tokens).
    if has_plain {
        let re = &*re_cache::ENTITY_URL_RUN;
        for m in re.find_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                break;
            }
            if let Some(decoded) = decode_numeric_html_entities(m.as_str()) {
                let compact: String = decoded.chars().filter(|c| !c.is_whitespace()).collect();
                let blob = if compact.contains("http://")
                    || compact.contains("https://")
                    || compact.contains("wss://")
                {
                    compact.as_str()
                } else if decoded.contains("http://")
                    || decoded.contains("https://")
                    || decoded.contains("wss://")
                {
                    decoded.as_str()
                } else {
                    continue;
                };
                push_urls_from_decoded_blob(blob, "server-injection", base, site_domain, links);
                n += 1;
            }
        }
    }
    // Pass 2: double-escaped entities — first un-amp, then numeric decode.
    if has_amp && n < crate::resource::MAX_PEEL_MATCHES {
        let re_amp = &*re_cache::ENTITY_URL_RUN_AMP;
        for m in re_amp.find_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                break;
            }
            // &amp;#104; -> &#104;
            let unamped = m.as_str().replace("&amp;#", "&#").replace("&AMP;#", "&#");
            if let Some(decoded) = decode_numeric_html_entities(&unamped) {
                let compact: String = decoded.chars().filter(|c| !c.is_whitespace()).collect();
                let blob = if compact.contains("http://")
                    || compact.contains("https://")
                    || compact.contains("wss://")
                {
                    compact.as_str()
                } else if decoded.contains("http://")
                    || decoded.contains("https://")
                    || decoded.contains("wss://")
                {
                    decoded.as_str()
                } else {
                    continue;
                };
                push_urls_from_decoded_blob(blob, "server-injection", base, site_domain, links);
                n += 1;
            }
        }
    }
}

pub(super) fn peel_strrev_base64_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    if !crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("base64_decode") && low.contains("strrev")
    }) {
        return;
    }
    let re = match Regex::new(
        r#"(?is)\bbase64_decode\s*\(\s*strrev\s*\(\s*['"]([^'"]{8,800})['"]\s*\)"#,
    ) {
        Ok(r) => r,
        Err(_) => return,
    };
    let mut n = 0usize;
    for caps in re.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(raw) = caps.get(1) else { continue };
        let rev: String = raw.as_str().chars().rev().collect();
        if let Some(decoded) = try_decode_base64_to_utf8(&rev) {
            if decoded.contains("http://") || decoded.contains("https://") {
                push_urls_from_decoded_blob(&decoded, "server-injection", base, site_domain, links);
                n += 1;
            }
        } else if rev.contains("http://") || rev.contains("https://") {
            push_urls_from_decoded_blob(&rev, "server-injection", base, site_domain, links);
            n += 1;
        }
    }
}

pub(super) fn looks_like_complete_http_url(raw: &str) -> bool {
    let raw = raw
        .trim()
        .trim_end_matches(['.', ',', ';', ')', ']', '}', '"', '\'']);
    let Ok(u) = url::Url::parse(raw) else {
        return false;
    };
    if u.scheme() != "http" && u.scheme() != "https" && u.scheme() != "wss" {
        return false;
    }
    let Some(host) = u.host_str() else {
        return false;
    };
    let host_l = host.to_ascii_lowercase();
    let parts: Vec<&str> = host_l.split('.').filter(|p| !p.is_empty()).collect();
    if parts.len() < 2 {
        return false;
    }
    let tld = parts[parts.len() - 1];
    if tld.len() < 2 || tld.len() > 24 || !tld.chars().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    for label in &parts {
        if label.is_empty() || label.len() > 63 {
            return false;
        }
        if !label
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return false;
        }
        if label.starts_with('-') || label.ends_with('-') {
            return false;
        }
    }
    // Truncation patterns from CMS window peels.
    if host_l.ends_with(".exampl")
        || host_l.ends_with(".examp")
        || host_l.ends_with(".exampl")
        || host_l.ends_with(".bad")
    {
        return false;
    }
    // Prefer multi-label IR hosts (a.b.example) or ordinary 2-label domains with short TLD.
    if parts.len() == 2 && tld.len() > 3 && parts[0].len() < 3 {
        return false;
    }
    true
}

/// PHP pack('C*', 104,116,...) and pack('H*', hex) URL rebuild (SEO/webshell loaders).
pub(super) fn peel_php_pack_urls(html: &str, base: &Url, site_domain: &str, links: &mut Vec<ExtractedLink>) {
    if !crate::resource::with_ascii_lowercase(html, |low| low.contains("pack")) {
        return;
    }
    let mut n = 0usize;
    let re_c = &*re_cache::PACK_C_BYTES;
    for caps in re_c.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(nums) = caps.get(1) else { continue };
        let mut out = String::new();
        for part in nums.as_str().split(',') {
            let t = part.trim();
            if t.is_empty() {
                continue;
            }
            if let Ok(code) = t.parse::<u32>() {
                if let Some(ch) = char::from_u32(code) {
                    out.push(ch);
                }
            }
        }
        if out.contains("http://") || out.contains("https://") {
            push_urls_from_decoded_blob(&out, "server-injection", base, site_domain, links);
            n += 1;
        }
    }
    let re_h = &*re_cache::PACK_H_STAR;
    for caps in re_h.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(hex) = caps.get(1) else { continue };
        if let Some(decoded) = try_decode_hex_to_utf8(hex.as_str()) {
            if decoded.contains("http://") || decoded.contains("https://") {
                push_urls_from_decoded_blob(&decoded, "server-injection", base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// Java `Base64.getDecoder().decode("...")` / DatatypeConverter absolute URL recovery.
pub(super) fn peel_java_base64_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    if !crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("base64") || low.contains("datatypeconverter")
    }) {
        return;
    }
    let re = &*re_cache::JAVA_B64_DECODE;
    let mut n = 0usize;
    for caps in re.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(raw) = caps.get(1) else { continue };
        if let Some(decoded) = try_decode_base64_to_utf8(raw.as_str()) {
            if decoded.contains("http://") || decoded.contains("https://") {
                push_urls_from_decoded_blob(&decoded, "server-injection", base, site_domain, links);
                n += 1;
            }
        }
    }
    // DatatypeConverter.parseBase64Binary("...")
    let re2 = match Regex::new(
        r#"(?is)\bDatatypeConverter\.parseBase64Binary\s*\(\s*["']([A-Za-z0-9+/=\s]{16,4000})["']"#,
    ) {
        Ok(r) => r,
        Err(_) => return,
    };
    for caps in re2.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(raw) = caps.get(1) else { continue };
        if let Some(decoded) = try_decode_base64_to_utf8(raw.as_str()) {
            if decoded.contains("http://") || decoded.contains("https://") {
                push_urls_from_decoded_blob(&decoded, "server-injection", base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// PHP convert_uudecode('...') — recover absolute URLs from decoded payload (bounded).
pub(super) fn peel_convert_uudecode_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    if !crate::resource::with_ascii_lowercase(html, |low| low.contains("convert_uudecode")) {
        return;
    }
    let re = &*re_cache::CONVERT_UUDECODE;
    let mut n = 0usize;
    for caps in re.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(raw) = caps.get(1) else { continue };
        // Prefer payloads that already contain an absolute URL after light cleanup.
        let cleaned = raw.as_str().replace("\\n", "\n").replace("\\r", "\r");
        if cleaned.contains("http://") || cleaned.contains("https://") {
            push_urls_from_decoded_blob(&cleaned, "server-injection", base, site_domain, links);
            n += 1;
            continue;
        }
        // UU-encoded absolute URL often starts with begin line; try crude uudecode when short.
        if let Some(decoded) = try_uudecode_light(&cleaned) {
            if decoded.contains("http://") || decoded.contains("https://") {
                push_urls_from_decoded_blob(&decoded, "server-injection", base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// Lightweight uudecode for short IR samples (no full POSIX uu fidelity required).
pub(super) fn try_uudecode_light(input: &str) -> Option<String> {
    // Accept either full begin/end form or raw body lines.
    let mut body = String::new();
    let mut in_body = false;
    for line in input.lines() {
        let t = line.trim();
        if t.to_ascii_lowercase().starts_with("begin ") {
            in_body = true;
            continue;
        }
        if t.eq_ignore_ascii_case("end") {
            break;
        }
        if in_body
            || (!t.is_empty()
                && t.as_bytes().first().copied().unwrap_or(0) >= b' '
                && t.as_bytes().first().copied().unwrap_or(0) <= b'`')
        {
            // line length encoded in first char
            let bytes = t.as_bytes();
            if bytes.is_empty() {
                continue;
            }
            let len = (bytes[0].saturating_sub(32)) as usize & 63;
            if len == 0 {
                continue;
            }
            let mut out = Vec::with_capacity(len);
            let mut i = 1usize;
            while i + 3 < bytes.len() && out.len() < len {
                let a = bytes[i].saturating_sub(32) & 63;
                let b = bytes[i + 1].saturating_sub(32) & 63;
                let c = bytes[i + 2].saturating_sub(32) & 63;
                let d = bytes[i + 3].saturating_sub(32) & 63;
                out.push(((a << 2) | (b >> 4)) as u8);
                if out.len() < len {
                    out.push(((b << 4) | (c >> 2)) as u8);
                }
                if out.len() < len {
                    out.push(((c << 6) | d) as u8);
                }
                i += 4;
            }
            if let Ok(s) = std::str::from_utf8(&out) {
                body.push_str(s);
            }
            in_body = true;
        }
    }
    if body.contains("http://") || body.contains("https://") {
        Some(body)
    } else {
        None
    }
}

/// PHP sprintf/vsprintf absolute URL first-arg recovery.
pub(super) fn peel_sprintf_urls(html: &str, base: &Url, site_domain: &str, links: &mut Vec<ExtractedLink>) {
    if !crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("sprintf") || low.contains("vsprintf")
    }) {
        return;
    }
    let re = &*re_cache::SPRINTF_URL;
    let mut n = 0usize;
    for caps in re.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(raw) = caps.get(1) else { continue };
        let s = raw.as_str();
        // Format string may be "%s" + URL or contain URL directly.
        if s.contains("http://") || s.contains("https://") {
            push_urls_from_decoded_blob(s, "server-injection", base, site_domain, links);
            n += 1;
        }
    }
    let re2 = &*re_cache::VSPRINTF_ARRAY_URL;
    for caps in re2.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(raw) = caps.get(1) else { continue };
        push_link(
            raw.as_str(),
            "server-injection",
            false,
            base,
            site_domain,
            links,
        );
        n += 1;
    }
}

/// Java StringBuilder/StringBuffer append/insert absolute URL peels.
pub(super) fn peel_java_stringbuilder_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    if !crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("stringbuilder")
            || low.contains("stringbuffer")
            || low.contains(".append(")
            || low.contains(".insert(")
    }) {
        return;
    }
    let re = &*re_cache::JAVA_SB_APPEND;
    let mut n = 0usize;
    for caps in re.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(raw) = caps.get(1) else { continue };
        push_link(
            raw.as_str(),
            "server-injection",
            false,
            base,
            site_domain,
            links,
        );
        n += 1;
    }
}

/// PHP double-quoted `\x68\x74\x74\x70...` absolute URL rebuild.
pub(super) fn peel_php_hex_escape_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    if !(html.contains("\\x") || html.contains("\\X")) {
        return;
    }
    let re = &*re_cache::PHP_HEX_ESC_RUN;
    let mut n = 0usize;
    for caps in re.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(raw) = caps.get(1) else { continue };
        let bytes = raw.as_str().as_bytes();
        let mut out = String::new();
        let mut i = 0usize;
        while i + 3 < bytes.len() {
            // \xHH
            if bytes[i] == b'\\' && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
                if let (Some(a), Some(b)) = (from_hex(bytes[i + 2]), from_hex(bytes[i + 3])) {
                    out.push((a << 4 | b) as char);
                    i += 4;
                    continue;
                }
            }
            i += 1;
        }
        if out.contains("http://") || out.contains("https://") {
            push_urls_from_decoded_blob(&out, "server-injection", base, site_domain, links);
            n += 1;
        }
    }
}

/// PHP chunk_split("base64...") — recover absolute URLs from base64 body.
pub(super) fn peel_chunk_split_b64_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    if !crate::resource::with_ascii_lowercase(html, |low| low.contains("chunk_split")) {
        return;
    }
    let re = &*re_cache::CHUNK_SPLIT_B64;
    let mut n = 0usize;
    for caps in re.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(raw) = caps.get(1) else { continue };
        if let Some(decoded) = try_decode_base64_to_utf8(raw.as_str()) {
            if decoded.contains("http://") || decoded.contains("https://") {
                push_urls_from_decoded_blob(&decoded, "server-injection", base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// Multi-language remote I/O absolute-URL peels (Python/Node/Go/Ruby/Laravel) — budgeted #79.
pub(super) fn peel_multilang_remote_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("requests.")
            || low.contains("urllib")
            || low.contains("httpx")
            || low.contains("aiohttp")
            || low.contains("clientsession")
            || low.contains("node-fetch")
            || low.contains("got(")
            || low.contains("net::http")
            || low.contains("http.get(")
            || low.contains("http.post(")
            || low.contains("http.newrequest")
            || low.contains("illuminate")
            || low.contains("facades\\http")
            || low.contains("axios.")
            || low.contains("urlopen(")
            || low.contains("child_process")
            || low.contains("require(\"https")
            || low.contains("require('https")
            || low.contains("require(\"http")
            || low.contains("require('http")
            || low.contains("execsync")
            || low.contains("spawnsync")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::MLANG_REQUESTS,
        &*re_cache::MLANG_URLLIB,
        &*re_cache::MLANG_HTTPX,
        &*re_cache::MLANG_PY_AIOHTTP,
        &*re_cache::MLANG_NODE_FETCH,
        &*re_cache::MLANG_GO_HTTP,
        &*re_cache::MLANG_GO_NEW_REQUEST,
        &*re_cache::MLANG_NODE_HTTPS,
        &*re_cache::MLANG_NODE_CHILD,
        &*re_cache::MLANG_RUBY_NET,
        &*re_cache::MLANG_LARAVEL_HTTP,
        &*re_cache::MLANG_LARAVEL_CHAIN,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// CMS platform absolute-URL peels (Shopify/Magento/ThinkPHP/Presta/Woo) — budgeted.
pub(super) fn peel_cms_platform_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let mut n = 0usize;
    // Prefer specific CMS carriers over bare "redirect" (matches almost every marketing page).
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("shopify")
            || low.contains("loadscript")
            || low.contains("seturi")
            || low.contains("tools::redirect")
            || low.contains("controller::redirect")
            || low.contains("->redirect(")
            || low.contains("objectmanager")
            || low.contains("mage::")
            || low.contains("laminas")
            || low.contains("think\\")
            || low.contains("http::")
            || low.contains("woocommerce")
            || low.contains("theme.liquid")
            || low.contains("wp_remote")
    });
    if !hit {
        return;
    }

    for re in [
        &*re_cache::CMS_LIQUID_SCRIPT,
        &*re_cache::CMS_SET_URI,
        &*re_cache::CMS_HTTP_FACADE,
        &*re_cache::CMS_REDIRECT_CALL,
        &*re_cache::CMS_WP_REMOTE_ARRAY,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "cms-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// ASP.NET / classic ASP absolute-URL peels (Server.Transfer/Execute, Html.Raw, ScriptManager, ResolveUrl) — budgeted #84.
pub(super) fn peel_aspnet_urls(html: &str, base: &Url, site_domain: &str, links: &mut Vec<ExtractedLink>) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("server.transfer")
            || low.contains("server.execute")
            || low.contains("html.raw")
            || low.contains("registerclientscript")
            || low.contains("registerstartupscript")
            || low.contains("scriptmanager")
            || low.contains("resolveurl")
            || low.contains("resolveclienturl")
            || low.contains("navigateurl")
            || low.contains("clientscript.")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::ASP_SERVER_TRANSFER,
        &*re_cache::ASP_HTML_RAW,
        &*re_cache::ASP_REGISTER_SCRIPT,
        &*re_cache::ASP_RESOLVE_URL,
        &*re_cache::ASP_LITERAL_TEXT,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(m) = caps.get(1) else { continue };
            let raw = m.as_str().trim();
            // Html.Raw may capture a longer HTML fragment — hunt first absolute URL.
            if raw.starts_with("http://") || raw.starts_with("https://") {
                push_link(raw, "server-injection", false, base, site_domain, links);
                n += 1;
                continue;
            }
            if let Some(pos) = raw.find("https://").or_else(|| raw.find("http://")) {
                let sub = &raw[pos..];
                let end = sub
                    .find(|c: char| {
                        c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | ')' | ']')
                    })
                    .unwrap_or(sub.len().min(300));
                let u = sub[..end].trim_end_matches(['/', ',', ';']);
                if u.starts_with("http://") || u.starts_with("https://") {
                    push_link(u, "server-injection", false, base, site_domain, links);
                    n += 1;
                }
            }
        }
    }
}

/// Template-engine / SPA bind absolute-URL peels (Thymeleaf/Vue/Angular/Twig/Blade/FreeMarker/Velocity/JSTL) — budgeted #82.
pub(super) fn peel_template_engine_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("th:href")
            || low.contains("th:src")
            || low.contains("data-th-")
            || low.contains("v-bind:")
            || low.contains("ng-href")
            || low.contains("ng-src")
            || low.contains("<#assign")
            || low.contains("<#local")
            || low.contains("#set(")
            || low.contains("jsp:include")
            || low.contains("c:import")
            || low.contains("c:redirect")
            || low.contains("{{")
            || low.contains("freemarker")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::TPL_THYMELEAF,
        &*re_cache::TPL_THYMELEAF_DATA,
        &*re_cache::TPL_VUE_BIND,
        &*re_cache::TPL_ANGULAR_NG,
        &*re_cache::TPL_TWIG_ABS,
        &*re_cache::TPL_BLADE_ABS,
        &*re_cache::TPL_FREEMARKER,
        &*re_cache::TPL_VELOCITY,
        &*re_cache::TPL_JSP_INCLUDE,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            // FreeMarker has optional group 1 or 2
            let raw = caps
                .get(1)
                .or_else(|| caps.get(2))
                .map(|m| m.as_str().trim())
                .unwrap_or("");
            if raw.starts_with("http://") || raw.starts_with("https://") {
                push_link(raw, "template-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// Common CMS compromise markers (WP/Joomla/Drupal-style footer/header dumps).
pub(super) fn extract_cms_marker_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    // v3 #166: CMS marker / googleoff blocks — skip clean marketing HTML.
    if !crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("googleoff")
            || low.contains("googleon")
            || low.contains("noindex")
            || low.contains("wordpress")
            || low.contains("wp-content")
            || low.contains("drupal")
            || low.contains("joomla")
            || low.contains("shopify")
            || low.contains("magento")
    }) {
        return;
    }
    let decoded = decode_common_html_entities(html);
    // googleoff/googleon blocks often used to hide SEO spam from some crawlers.
    let googleoff_re = &*re_cache::GOOGLEOFF;
    for caps in googleoff_re.captures_iter(&decoded) {
        if let Some(body) = caps.get(1) {
            for nested in super::super::extract_links(body.as_str(), base.as_str()) {
                let mut n = nested;
                n.source_tag = "cms-injection".to_string();
                n.visible = false;
                links.push(n);
            }
        }
    }

    // WP/Joomla/Drupal path markers + absolute URLs nearby (windowed, cue-gated).
    let marker_re = &*re_cache::CMS_MARKER;
    let url_re = &*re_cache::BLOB_ABS_URL;
    for m in marker_re.find_iter(&decoded) {
        let start = m.start().saturating_sub(200);
        let end = (m.end() + 400).min(decoded.len());
        let window = &decoded[start..end];
        let wl = window.to_ascii_lowercase();
        if !(wl.contains("base64")
            || wl.contains("eval(")
            || wl.contains("display:none")
            || wl.contains("document.write")
            || wl.contains("fromcharcode")
            || wl.contains("https%3a")
            || wl.contains("<!--")
            || wl.contains("header(")
            || wl.contains("wp_redirect")
            || wl.contains("sendbeacon")
            || wl.contains("xmlhttprequest")
            || wl.contains("fetch(")
            || wl.contains("gzinflate")
            || wl.contains("str_rot13")
            || wl.contains("hex2bin")
            || wl.contains("pack(")
            || wl.contains("gzuncompress")
            || wl.contains("fsockopen")
            || wl.contains("curl_setopt")
            || wl.contains("jquery")
            || wl.contains("axios")
            || wl.contains("magento")
            || wl.contains("shopify")
            || wl.contains("thinkphp")
            || wl.contains("objectmanager")
            || wl.contains("theme.liquid")
            || wl.contains("curl_setopt")
            || wl.contains("file_get_contents")
            || wl.contains("http::")
            || wl.contains("zend_http")
            || wl.contains("laminas")
            || wl.contains("prestashop")
            || wl.contains("opencart")
            || wl.contains("springframework")
            || wl.contains("resttemplate")
            || wl.contains("webclient")
            || wl.contains("okhttp")
            || wl.contains("feignclient")
            || wl.contains("dispatcherservlet")
            || wl.contains("boot-inf")
            || wl.contains("mybatis")
            || wl.contains("nacos")
            || wl.contains("discuz")
            || wl.contains("uc_server")
            || wl.contains("dedecms")
            || wl.contains("dede/")
            || wl.contains("phpcms")
            || wl.contains("empirecms")
            || wl.contains("typecho")
            || wl.contains("zblog")
            || wl.contains("dfsockopen")
            || wl.contains("uc_fopen")
            || wl.contains("loadscript")
            || wl.contains("downimagekeep")
            || wl.contains("wp_remote")
            || wl.contains("call_user_func"))
        {
            continue;
        }
        for u in url_re.captures_iter(window) {
            if let Some(raw) = u.get(1) {
                let candidate = raw
                    .as_str()
                    .trim_end_matches([',', ';', '.', ')', ']', '}'])
                    .to_string();
                let cl = candidate.to_ascii_lowercase();
                if cl.contains("wordpress.org")
                    || cl.contains("w.org/")
                    || cl.contains("jquery.com")
                    || cl.contains("googleapis.com")
                    || cl.contains("gstatic.com")
                {
                    continue;
                }
                // Drop truncated host leftovers (e.g. https://sprin/ from partial windows).
                if !looks_like_complete_http_url(&candidate) {
                    continue;
                }
                push_link(&candidate, "cms-injection", false, base, site_domain, links);
            }
        }
    }
}
