//! JavaScript/CSS/raw-text extractors for link discovery.
//!
//! Decode/obfuscation expand helpers live in `text_decode.rs` (#2137) and are
//! re-exported here so `text::try_decode_*` / `expand_obfuscated_javascript` stay stable.
//!
//! Detection-depth notes (IR / blackhat SEO):
//! - Expand common JS obfuscation (`fromCharCode`, `\x..`, `atob`, string concat)
//! - Recover absolute URLs dumped in HTML comments and PHP/JSP/ASP injection fragments
//! - Keep source_tag provenance for confidence scoring downstream

use url::Url;

use super::util::*;
use crate::model::*;

/// Compiled regex cache — see `text_re_cache` (modular split #75).
#[path = "text_re_cache.rs"]
pub(super) mod text_re_cache;
pub(super) use text_re_cache as re_cache;

/// Decode / obfuscation expand helpers (#2137).
#[path = "text_decode.rs"]
mod text_decode;
pub(super) use text_decode::{
    decode_base64_bytes, decode_numeric_html_entities, expand_obfuscated_javascript, from_hex,
    percent_decode_light, rot13, try_decode_base64_layers_ex, try_decode_base64_to_utf8,
    try_decode_hex_to_utf8,
};

pub fn extract_links_from_javascript(js: &str, base_url: &str) -> Vec<ExtractedLink> {
    let mut links = Vec::new();
    let base = match Url::parse(base_url) {
        Ok(u) => u,
        Err(_) => return links,
    };
    let base_host = base.host_str().unwrap_or_default();
    let site_domain = site_scope_domain(base_host);
    extract_javascript_text_links(
        js,
        "js-bundle",
        "js-redirect",
        false,
        &base,
        &site_domain,
        &mut links,
    );
    // Same SPA/webpack + client-router peels as HTML path (offline .js IR fixtures).
    extract_spa_webpack_urls(js, &base, &site_domain, &mut links);
    links.sort_by(|a, b| {
        a.resolved_url
            .cmp(&b.resolved_url)
            .then(source_priority(&a.source_tag).cmp(&source_priority(&b.source_tag)))
            .then(a.source_tag.cmp(&b.source_tag))
    });
    links.dedup_by(|a, b| a.resolved_url == b.resolved_url);
    links
}

pub(super) fn extract_js_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let script_re = &*re_cache::SCRIPT;

    for script_match in script_re.captures_iter(html) {
        let attrs = script_match.get(1).map(|m| m.as_str()).unwrap_or("");
        let attrs_l = attrs.to_ascii_lowercase();
        // JSON / LD+JSON handled by extract_json_embedded_urls to preserve provenance.
        if attrs_l.contains("type=")
            && (attrs_l.contains("json") || attrs_l.contains("ld+json"))
            && !attrs_l.contains("javascript")
        {
            continue;
        }
        let Some(script_content) = script_match.get(2) else {
            continue;
        };
        extract_javascript_text_links(
            script_content.as_str(),
            "javascript",
            "js-redirect",
            false,
            base,
            site_domain,
            links,
        );
    }
}

pub(super) fn extract_javascript_text_links(
    content: &str,
    source_tag: &str,
    redirect_tag: &str,
    visible: bool,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    // Enterprise RSS: soft-clip huge bundles before expand/NET_SINKS.
    let content = {
        let max = crate::resource::MAX_JS_SCAN_BYTES;
        if content.len() <= max {
            content
        } else {
            let mut e = max;
            while e > 0 && !content.is_char_boundary(e) {
                e -= 1;
            }
            &content[..e]
        }
    };
    let decoded = decode_common_html_entities(content);
    let expanded = expand_obfuscated_javascript(&decoded);
    let search_space = if expanded.is_empty() {
        decoded.clone()
    } else {
        format!("{decoded}\n{expanded}")
    };
    let effective_source = if !expanded.is_empty()
        && matches!(source_tag, "javascript" | "js-bundle" | "event-handler")
    {
        "js-obfuscated"
    } else {
        source_tag
    };

    let url_re = &*re_cache::JS_QUOTED_URL;
    let dynamic_page_re = &*re_cache::JS_DYNAMIC_PAGE;
    let location_re = &*re_cache::JS_LOCATION;
    let call_redirect_re = &*re_cache::JS_CALL_REDIRECT;
    let bare_url_re = &*re_cache::BARE_ABS_URL;

    for url_match in url_re.captures_iter(&search_space) {
        if let Some(raw) = url_match.get(1) {
            push_link(
                raw.as_str(),
                effective_source,
                visible,
                base,
                site_domain,
                links,
            );
        }
    }
    for page_match in dynamic_page_re.captures_iter(&search_space) {
        if let Some(raw) = page_match.get(1) {
            push_link(
                raw.as_str(),
                effective_source,
                visible,
                base,
                site_domain,
                links,
            );
        }
    }
    for loc_match in location_re.captures_iter(&search_space) {
        if let Some(raw) = loc_match.get(1) {
            push_link(
                raw.as_str(),
                redirect_tag,
                visible,
                base,
                site_domain,
                links,
            );
        }
    }
    for call_match in call_redirect_re.captures_iter(&search_space) {
        if let Some(raw) = call_match.get(1).or_else(|| call_match.get(2)) {
            push_link(
                raw.as_str(),
                redirect_tag,
                visible,
                base,
                site_domain,
                links,
            );
        }
    }
    for capture in bare_url_re.captures_iter(&search_space) {
        if let Some(raw) = capture.get(0) {
            let candidate = raw
                .as_str()
                .trim_end_matches([',', ';', '.', ')', ']', '}'])
                .to_string();
            push_link(
                &candidate,
                effective_source,
                visible,
                base,
                site_domain,
                links,
            );
        }
    }
}

pub(super) fn extract_css_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let style_re = &*re_cache::STYLE_BLOCK;
    let url_re = &*re_cache::CSS_URL;
    let import_re = &*re_cache::CSS_IMPORT;
    // content:url(...) used for SEO spam pseudo-elements
    let content_url_re = &*re_cache::CSS_CONTENT_URL;
    let inline_style_re = &*re_cache::INLINE_STYLE_URL;

    for style_match in style_re.captures_iter(html) {
        let Some(style_content) = style_match.get(1) else {
            continue;
        };
        for url_match in url_re.captures_iter(style_content.as_str()) {
            if let Some(raw) = url_match.get(1) {
                push_link(raw.as_str(), "css", false, base, site_domain, links);
            }
        }
        for import_match in import_re.captures_iter(style_content.as_str()) {
            if let Some(raw) = import_match.get(1) {
                push_link(raw.as_str(), "css-import", false, base, site_domain, links);
            }
        }
        for content_match in content_url_re.captures_iter(style_content.as_str()) {
            if let Some(raw) = content_match.get(1) {
                push_link(raw.as_str(), "css", false, base, site_domain, links);
            }
        }
    }

    for style_match in inline_style_re.captures_iter(html) {
        if let Some(raw) = style_match.get(1).or_else(|| style_match.get(2)) {
            push_link(
                raw.as_str(),
                "inline-style",
                false,
                base,
                site_domain,
                links,
            );
        }
    }
    // Bare @import absolute URLs outside <style> (IR dumps / mis-rendered CSS fragments)
    let mut bare_import_n = 0usize;
    for import_match in import_re.captures_iter(html) {
        if bare_import_n >= 24 {
            break;
        }
        if let Some(raw) = import_match.get(1) {
            let s = raw.as_str().trim();
            if s.starts_with("http://") || s.starts_with("https://") || s.starts_with("//") {
                push_link(s, "css-import", false, base, site_domain, links);
                bare_import_n += 1;
            }
        }
    }
}

pub(super) fn extract_comment_page_paths(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    // Standard HTML comments + IE conditional comments (common SEO spam carrier).
    let comment_re = &*re_cache::HTML_COMMENT;
    let page_path_re = &*re_cache::PAGE_PATH;
    let absolute_re = &*re_cache::ABS_URL_CAPTURE;
    let injected_dump_re = &*re_cache::INJECTED_DUMP;

    for comment in comment_re.captures_iter(html) {
        let Some(content) = comment.get(1) else {
            continue;
        };
        let decoded = decode_common_html_entities(content.as_str());
        let expanded = expand_obfuscated_javascript(&decoded);
        let search = if expanded.is_empty() {
            decoded.clone()
        } else {
            format!("{decoded}\n{expanded}")
        };
        let source = if injected_dump_re.is_match(&decoded) || !expanded.is_empty() {
            "comment-injection"
        } else {
            "comment-page"
        };

        for capture in page_path_re.captures_iter(&search) {
            if let Some(raw) = capture.get(1) {
                push_link(raw.as_str(), source, false, base, site_domain, links);
            }
        }
        for capture in absolute_re.captures_iter(&search) {
            if let Some(raw) = capture.get(1) {
                let candidate = raw
                    .as_str()
                    .trim_end_matches([',', ';', '.', ')', ']', '}'])
                    .to_string();
                push_link(&candidate, source, false, base, site_domain, links);
            }
        }
    }

    super::text_server::extract_server_side_injection_urls(html, base, site_domain, links);
}

pub(super) fn extract_quoted_page_paths(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let decoded = decode_common_html_entities(html);
    let quoted_page_re = &*re_cache::QUOTED_PAGE;
    for capture in quoted_page_re.captures_iter(&decoded) {
        if let Some(raw) = capture.get(1) {
            push_link(raw.as_str(), "quoted-page", false, base, site_domain, links);
        }
    }
}

pub(super) fn extract_raw_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let mut decoded = decode_common_html_entities(html);
    // Zero-width noise may break absolute URL tokens; strip before and after raw hunt.
    decoded = strip_zero_width_chars(&decoded);
    let raw_url_re = &*re_cache::RAW_URL;

    for capture in raw_url_re.captures_iter(&decoded) {
        if let Some(raw) = capture.get(1) {
            let candidate = raw
                .as_str()
                .trim_end_matches([',', ';', '.', ')', ']', '}'])
                .to_string();
            push_link(&candidate, "raw-url", false, base, site_domain, links);
        }
    }
    // Recover URLs that still embed ZWSP inside the original body (pre-strip residual patterns).
    peel_zero_width_broken_urls(html, base, site_domain, links);
    crate::resource::reclaim_string(&mut decoded);
}

pub(super) fn extract_escaped_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let decoded = strip_zero_width_chars(&decode_common_html_entities(html));
    let escaped_url_re = &*re_cache::ESCAPED_URL;
    for capture in escaped_url_re.captures_iter(&decoded) {
        if let Some(raw) = capture.get(1) {
            let candidate = raw
                .as_str()
                .trim_end_matches([',', ';', '.', ')', ']', '}'])
                .to_string();
            push_link(&candidate, "escaped-url", false, base, site_domain, links);
        }
    }
}

pub(super) fn parse_srcset_candidates(srcset: &str) -> Vec<String> {
    srcset
        .split(',')
        .filter_map(|candidate| candidate.split_whitespace().next())
        .filter(|candidate| !candidate.is_empty())
        .map(|candidate| candidate.to_string())
        .collect()
}

/// Recover absolute URLs interrupted by zero-width characters (SEO steganography) — budgeted.
fn peel_zero_width_broken_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    // Cheap gate: only scan when zero-width / BOM present.
    if !(html.contains('\u{200b}')
        || html.contains('\u{200c}')
        || html.contains('\u{200d}')
        || html.contains('\u{feff}')
        || html.contains('\u{00ad}')
        || html.contains("&#8203;")
        || html.contains("&#x200b;")
        || html.contains("&#x200B;")
        || html.contains("\\u200b")
        || html.contains("\\u200B"))
    {
        return;
    }
    let cleaned = strip_zero_width_chars(
        &decode_common_html_entities(html)
            .replace("\\u200b", "")
            .replace("\\u200B", "")
            .replace("\\u200c", "")
            .replace("\\u200d", "")
            .replace("&#8203;", "")
            .replace("&#x200b;", "")
            .replace("&#x200B;", ""),
    );
    let re = &*re_cache::RAW_URL;
    let mut n = 0usize;
    for caps in re.captures_iter(&cleaned) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        if let Some(raw) = caps.get(1) {
            let candidate = raw
                .as_str()
                .trim_end_matches([',', ';', '.', ')', ']', '}']);
            if candidate.starts_with("http://")
                || candidate.starts_with("https://")
                || candidate.starts_with("//")
            {
                push_link(candidate, "raw-url", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// Keyword gate on an already-ASCII-lowercased view (no extra fold).
#[inline]

pub(super) fn extract_percent_encoded_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let re = &*re_cache::PCT_HTTP;
    let decoded_doc = decode_common_html_entities(html);
    for hay in [html, decoded_doc.as_str()] {
        for m in re.find_iter(hay) {
            let raw = m.as_str();
            let decoded = percent_decode_light(raw);
            if decoded.starts_with("http://") || decoded.starts_with("https://") {
                push_link(&decoded, "percent-encoded", false, base, site_domain, links);
            }
        }
    }
}

/// Recover URLs from `data:text/html` payloads (common iframe/srcdoc blackhat carrier).
pub(super) fn extract_data_html_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let re = &*re_cache::DATA_HTML;
    for caps in re.captures_iter(html) {
        let Some(payload) = caps.get(1) else {
            continue;
        };
        let full = caps.get(0).map(|m| m.as_str()).unwrap_or_default();
        let body = if crate::resource::with_ascii_lowercase(full, |low| low.contains(";base64,")) {
            try_decode_base64_to_utf8(payload.as_str().trim()).unwrap_or_default()
        } else {
            percent_decode_light(payload.as_str())
        };
        if body.is_empty() {
            continue;
        }
        let decoded_entities = decode_common_html_entities(&body);
        // Pull absolute URLs and re-run lightweight extractors on the payload HTML.
        for nested in super::extract_links(&decoded_entities, base.as_str()) {
            let mut n = nested;
            n.source_tag = "data-html".to_string();
            n.visible = false;
            links.push(n);
        }
        let absolute_re = &*re_cache::ABS_URL_CAPTURE;
        for cap in absolute_re.captures_iter(&decoded_entities) {
            if let Some(raw) = cap.get(1) {
                let candidate = raw
                    .as_str()
                    .trim_end_matches([',', ';', '.', ')', ']', '}'])
                    .to_string();
                push_link(&candidate, "data-html", false, base, site_domain, links);
            }
        }
        let _ = site_domain;
    }
}

/// Extract URLs from `<noscript>` fallback blocks (often used by injectors for crawlers).
pub(super) fn extract_noscript_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let re = &*re_cache::NOSCRIPT;
    for caps in re.captures_iter(html) {
        let Some(body) = caps.get(1) else {
            continue;
        };
        let decoded = decode_common_html_entities(body.as_str());
        for nested in super::extract_links(&decoded, base.as_str()) {
            // Avoid infinite recursion loops by only re-tagging non-noscript sources.
            let mut n = nested;
            if n.source_tag != "noscript" {
                n.source_tag = "noscript".to_string();
            }
            n.visible = false;
            links.push(n);
        }
        let absolute_re = &*re_cache::ABS_URL_CAPTURE;
        for cap in absolute_re.captures_iter(&decoded) {
            if let Some(raw) = cap.get(1) {
                let candidate = raw
                    .as_str()
                    .trim_end_matches([',', ';', '.', ')', ']', '}'])
                    .to_string();
                push_link(&candidate, "noscript", false, base, site_domain, links);
            }
        }
        let _ = site_domain;
    }
}

/// Extract URLs from HTML5 `<template>` bodies (SEO spam / deferred injectors not in live DOM).
pub(super) fn extract_html_template_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let re = &*re_cache::HTML_TEMPLATE;
    let mut blocks = 0usize;
    for caps in re.captures_iter(html) {
        // Bound nested full extracts under dump-page pressure (enterprise RSS).
        if blocks >= 16 {
            break;
        }
        let Some(body) = caps.get(1) else {
            continue;
        };
        blocks += 1;
        let decoded = decode_common_html_entities(body.as_str());
        for nested in super::extract_links(&decoded, base.as_str()) {
            let mut n = nested;
            if n.source_tag != "html-template" {
                n.source_tag = "html-template".to_string();
            }
            n.visible = false;
            links.push(n);
        }
        let absolute_re = &*re_cache::ABS_URL_CAPTURE;
        let mut abs_n = 0usize;
        for cap in absolute_re.captures_iter(&decoded) {
            if abs_n >= crate::resource::MAX_PEEL_MATCHES {
                break;
            }
            if let Some(raw) = cap.get(1) {
                let candidate = raw
                    .as_str()
                    .trim_end_matches([',', ';', '.', ')', ']', '}'])
                    .to_string();
                push_link(&candidate, "html-template", false, base, site_domain, links);
                abs_n += 1;
            }
        }
        let _ = site_domain;
    }
}

pub(super) fn extract_json_embedded_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let script_re = &*re_cache::JSON_SCRIPT;
    let url_re = &*re_cache::BLOB_ABS_URL;
    let path_re = &*re_cache::JSON_PATH;
    for caps in script_re.captures_iter(html) {
        let Some(body) = caps.get(1) else {
            continue;
        };
        let decoded = decode_common_html_entities(body.as_str());
        let expanded = expand_obfuscated_javascript(&decoded);
        let search = if expanded.is_empty() {
            decoded
        } else {
            format!("{decoded}\n{expanded}")
        };
        peel_json_blob_urls(&search, url_re, path_re, base, site_domain, links);
        peel_json_url_fields(&search, base, site_domain, links);
    }
    // Bare application/json API bodies (no <script type=json>) — app update endpoints.
    if looks_like_json_document(html) {
        let decoded = decode_common_html_entities(html);
        peel_json_blob_urls(&decoded, url_re, path_re, base, site_domain, links);
        peel_json_url_fields(&decoded, base, site_domain, links);
    } else {
        // Still harvest high-signal download keys anywhere in HTML/JS dumps (budgeted).
        peel_json_url_fields(html, base, site_domain, links);
    }
}

fn looks_like_json_document(body: &str) -> bool {
    let t = body.trim_start();
    t.starts_with('{') || t.starts_with('[')
}

fn peel_json_blob_urls(
    search: &str,
    url_re: &regex::Regex,
    path_re: &regex::Regex,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let mut n = 0usize;
    for u in url_re.captures_iter(search) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        if let Some(raw) = u.get(1) {
            let candidate = raw
                .as_str()
                .trim_end_matches([',', ';', '.', ')', ']', '}'])
                .to_string();
            push_link(&candidate, "json-embedded", false, base, site_domain, links);
            n += 1;
        }
    }
    for p in path_re.captures_iter(search) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        if let Some(raw) = p.get(1) {
            push_link(
                raw.as_str(),
                "json-embedded",
                false,
                base,
                site_domain,
                links,
            );
            n += 1;
        }
    }
}

/// Key-aware JSON fields: f_file / downloadUrl / update_url / apk … (IR app-update APIs).
fn peel_json_url_fields(
    search: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    // Cheap gate: only scan when download-ish keys present (enterprise RSS).
    let hit = crate::resource::with_ascii_lowercase(search, |lower| {
        lower.contains("f_file")
            || lower.contains("download")
            || lower.contains("update_url")
            || lower.contains("updateurl")
            || lower.contains("package")
            || lower.contains("apk")
            || lower.contains("ipa")
            || lower.contains("wgt")
            || lower.contains("install")
            || lower.contains("\"url\"")
            || lower.contains("'url'")
            || lower.contains("\"href\"")
            || lower.contains("\"src\"")
    });
    if !hit {
        return;
    }
    let re = &*re_cache::JSON_URL_FIELD;
    let mut n = 0usize;
    for caps in re.captures_iter(search) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(val) = caps.get(2) else { continue };
        let candidate = val
            .as_str()
            .trim()
            .trim_end_matches([',', ';', '.', ')', ']', '}']);
        if candidate.is_empty() {
            continue;
        }
        // Relative paths and absolute URLs both useful for IR.
        push_link(candidate, "json-field", false, base, site_domain, links);
        n += 1;
    }
}

/// ES module import maps: remote absolute URLs in imports/scopes (static SPA package hijack surface).
pub(super) fn extract_import_map_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    if !crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("importmap") || low.contains("import-map")
    }) {
        return;
    }
    let script_re = &*re_cache::IMPORT_MAP_SCRIPT;
    let url_re = &*re_cache::BLOB_ABS_URL;
    let mut n = 0usize;
    for caps in script_re.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        let Some(body) = caps.get(1) else { continue };
        let decoded = decode_common_html_entities(body.as_str());
        for u in url_re.captures_iter(&decoded) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                break;
            }
            if let Some(raw) = u.get(1) {
                let candidate = raw
                    .as_str()
                    .trim_end_matches([',', ';', '.', ')', ']', '}'])
                    .to_string();
                if candidate.starts_with("http://") || candidate.starts_with("https://") {
                    push_link(&candidate, "importmap", false, base, site_domain, links);
                    n += 1;
                }
            }
        }
    }
}
/// Recover webpack/Vite/Next/SystemJS remote chunk & publicPath URLs used by compromised SPAs.
pub(super) fn extract_spa_webpack_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let decoded = decode_common_html_entities(html);
    let expanded = expand_obfuscated_javascript(&decoded);
    let search = if expanded.is_empty() {
        decoded
    } else {
        format!("{decoded}\n{expanded}")
    };

    let mut push_count = 0usize;
    for re in [
        &*re_cache::SPA_PUBLIC_PATH,
        &*re_cache::SPA_NEXT_ASSET,
        &*re_cache::SPA_SYSTEM_IMPORT,
        &*re_cache::SPA_CHUNK_SRC,
        &*re_cache::SPA_JSONP_URL,
        &*re_cache::SPA_VITE_MAP_URL,
    ] {
        for caps in re.captures_iter(&search) {
            if push_count >= 48 {
                return;
            }
            if let Some(raw) = caps.get(1) {
                let candidate = raw
                    .as_str()
                    .trim_end_matches([',', ';', '.', ')', ']', '}'])
                    .to_string();
                if candidate.len() < 10 {
                    continue;
                }
                push_link(&candidate, "js-chunk", false, base, site_domain, links);
                push_count += 1;
            }
        }
    }

    // SPA client router / History API absolute sinks
    for re in re_cache::SPA_ROUTER.iter() {
        for caps in re.captures_iter(&search) {
            if push_count >= 64 {
                return;
            }
            if let Some(raw) = caps.get(1) {
                let candidate = raw
                    .as_str()
                    .trim_end_matches([',', ';', '.', ')', ']', '}'])
                    .to_string();
                if candidate.len() < 10 {
                    continue;
                }
                push_link(&candidate, "spa-router", false, base, site_domain, links);
                push_count += 1;
            }
        }
    }

    // Service worker / importScripts / Worker absolute sinks
    for re in re_cache::SW_WORKER.iter() {
        for caps in re.captures_iter(&search) {
            if push_count >= 80 {
                return;
            }
            if let Some(raw) = caps.get(1) {
                let candidate = raw
                    .as_str()
                    .trim_end_matches([',', ';', '.', ')', ']', '}'])
                    .to_string();
                if candidate.len() < 10 {
                    continue;
                }
                push_link(&candidate, "sw-worker", false, base, site_domain, links);
                push_count += 1;
            }
        }
    }
}

/// Recover SVG / xlink:href / image href blacklink carriers.
pub(super) fn extract_svg_xlink_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let re = &*re_cache::SVG_HREF;
    let svg_re = &*re_cache::SVG_BLOCK;
    let mut scanned_any = false;
    for svg in svg_re.find_iter(html) {
        scanned_any = true;
        for caps in re.captures_iter(svg.as_str()) {
            if let Some(raw) = caps.get(1) {
                push_link(raw.as_str(), "svg-xlink", false, base, site_domain, links);
            }
        }
    }
    if !scanned_any {
        for caps in re.captures_iter(html) {
            if let Some(raw) = caps.get(1) {
                // Only keep absolute/external-looking targets to reduce noise from normal anchors
                // when no <svg> is present.
                let v = raw.as_str();
                if v.starts_with("http://") || v.starts_with("https://") || v.starts_with("//") {
                    push_link(v, "svg-xlink", false, base, site_domain, links);
                }
            }
        }
    }
}

#[cfg(test)]
mod json_field_tests {
    use crate::crawler::parser::extract_links;

    #[test]
    fn json_field_peels_f_file_app_update() {
        let body = r#"{"status":0,"data":{"f_type":"wgt","f_file":"http://m.evil-update.bad.example/app/fl/package.wgt","f_body":"<div>x</div>"}}"#;
        let links = extract_links(
            body,
            "https://ap.evil-update.bad.example/api/Service/update",
        );
        let urls: Vec<_> = links
            .iter()
            .filter_map(|l| l.resolved_url.as_deref())
            .collect();
        assert!(
            urls.iter().any(|u| u.contains("package.wgt")),
            "expected wgt from json-field, got {urls:?}"
        );
        assert!(
            links.iter().any(|l| l.source_tag == "json-field"
                || l.source_tag == "raw-url"
                || l.source_tag == "json-embedded"),
            "tags: {:?}",
            links
                .iter()
                .map(|l| l.source_tag.as_str())
                .collect::<Vec<_>>()
        );
    }
}
