//! Page/content classification helpers for the crawler (HTML/JS/binary/URL-rich).
//! Split from spider.rs for maintainability / file-size policy (#96).

use url::Url;

use crate::model::ExtractedLink;
use std::collections::HashSet;

pub(super) fn should_fetch_javascript_bundle(script_url: &str, page_url: &str) -> bool {
    let Ok(script) = Url::parse(script_url) else {
        return false;
    };
    let Ok(page) = Url::parse(page_url) else {
        return false;
    };
    if !matches!(script.scheme(), "http" | "https") {
        return false;
    }
    if !looks_like_javascript_url(&script) {
        return false;
    }
    let Some(script_host) = script.host_str() else {
        return false;
    };
    let Some(page_host) = page.host_str() else {
        return false;
    };
    script_host.eq_ignore_ascii_case(page_host)
        || script_host.ends_with(&format!(
            ".{}",
            crate::crawler::parser::site_scope_domain(page_host)
        ))
}

pub(super) fn looks_like_javascript_content(content_type: &str, final_url: &str) -> bool {
    content_type.contains("javascript")
        || content_type.contains("ecmascript")
        || content_type.contains("text/plain")
        || content_type.contains("application/octet-stream")
        || Url::parse(final_url)
            .ok()
            .is_some_and(|url| looks_like_javascript_url(&url))
}

pub(super) fn looks_like_javascript_url(url: &Url) -> bool {
    let path = url.path().to_ascii_lowercase();
    path.ends_with(".js") || path.ends_with(".mjs") || path.ends_with(".js.php")
}

pub(super) fn is_html_like_page(
    content_type: Option<&str>,
    final_url: &str,
    body: Option<&str>,
) -> bool {
    if content_type.is_some_and(is_binary_content_type) {
        return false;
    }

    if content_type.is_some_and(is_html_content_type) {
        return true;
    }

    // Hybrid CMS / misconfigured hosts often serve injectable HTML or URL dumps as
    // text/plain, application/json, or PHP source with wrong Content-Type.
    if body.is_some_and(looks_like_html_body) {
        return true;
    }
    if body.is_some_and(looks_like_url_rich_payload) {
        return true;
    }
    if content_type.is_some_and(is_texty_content_type)
        && body.is_some_and(|b| !b.trim().is_empty())
        && (is_dynamic_page_url(final_url) || body.is_some_and(looks_like_url_rich_payload))
    {
        return true;
    }

    content_type.is_none() && is_dynamic_page_url(final_url)
}

pub(super) fn is_html_content_type(content_type: &str) -> bool {
    let content_type = content_type.to_ascii_lowercase();
    content_type.contains("text/html")
        || content_type.contains("application/xhtml")
        || content_type.contains("application/xhtml+xml")
}

pub(super) fn is_texty_content_type(content_type: &str) -> bool {
    let content_type = content_type.to_ascii_lowercase();
    content_type.contains("text/plain")
        || content_type.contains("text/csv")
        || content_type.contains("application/json")
        || content_type.contains("text/json")
        || content_type.contains("application/javascript")
        || content_type.contains("text/javascript")
        || content_type.contains("application/x-httpd-php")
        || content_type.contains("application/octet-stream")
}

pub(super) fn is_binary_content_type(content_type: &str) -> bool {
    let content_type = content_type.to_ascii_lowercase();
    content_type.contains("image/")
        || content_type.contains("audio/")
        || content_type.contains("video/")
        || content_type.contains("font/")
        || content_type.contains("application/pdf")
        || content_type.contains("application/zip")
        || content_type.contains("application/gzip")
        || content_type.contains("application/x-msdownload")
}

pub(super) fn looks_like_html_body(body: &str) -> bool {
    let trimmed = body.trim_start();
    if trimmed.is_empty() {
        return false;
    }
    let sample = trimmed
        .chars()
        .take(4096)
        .collect::<String>()
        .to_ascii_lowercase();
    sample.contains("<!doctype html")
        || sample.contains("<html")
        || sample.contains("<head")
        || sample.contains("<body")
        || sample.contains("<a ")
        || sample.contains("<script")
        || sample.contains("<iframe")
        || sample.contains("<form")
        || sample.contains("<meta")
        || sample.contains("<?php")
        || sample.contains("<%")
}

/// URL-rich plain/JSON/source dumps used by injectors when CT is wrong.
pub(super) fn looks_like_url_rich_payload(body: &str) -> bool {
    let trimmed = body.trim_start();
    if trimmed.is_empty() {
        return false;
    }
    let sample: String = trimmed.chars().take(8192).collect();
    let lower = sample.to_ascii_lowercase();
    // Reject obvious binary
    if sample.bytes().take(8).filter(|b| *b == 0).count() >= 2 {
        return false;
    }
    if sample.as_bytes().starts_with(b"\x89PNG") || sample.starts_with("GIF8") {
        return false;
    }
    lower.contains("http://")
        || lower.contains("https://")
        || lower.contains("href=")
        || lower.contains("src=")
        || lower.contains("base64_decode")
        || lower.contains("document.write")
        || lower.contains("string.fromcharcode")
        || lower.contains("https%3a%2f%2f")
}

pub(super) fn is_dynamic_page_url(raw: &str) -> bool {
    let Ok(url) = Url::parse(raw) else {
        return false;
    };
    let path = url.path().to_ascii_lowercase();
    let Some(segment) = path.rsplit('/').next() else {
        return false;
    };
    let Some(ext) = segment.rsplit('.').next() else {
        return false;
    };
    matches!(
        ext,
        "php" | "asp" | "aspx" | "jsp" | "jspx" | "do" | "action" | "shtml" | "cfm" | "cgi"
    )
}

/// Resolved URL keys present in a static extract set (empty resolved skipped).
pub(super) fn static_resolved_url_set(links: &[ExtractedLink]) -> HashSet<String> {
    links
        .iter()
        .filter_map(|link| link.resolved_url.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_sniffing_accepts_dynamic_pages_with_wrong_content_type() {
        let html = r#"<html><body><a href="https://external.example/">x</a></body></html>"#;

        assert!(is_html_like_page(
            Some("text/plain"),
            "https://example.com/index.php",
            Some(html)
        ));
        assert!(is_html_like_page(
            Some("application/octet-stream"),
            "https://example.com/app.aspx",
            Some(html)
        ));
        assert!(is_html_like_page(
            Some("application/x-httpd-php"),
            "https://example.com/page.php",
            Some("<!doctype html><a href='/next'>next</a>")
        ));
    }

    #[test]
    fn html_sniffing_accepts_json_and_text_plain_url_payloads() {
        assert!(is_html_like_page(
            Some("application/json"),
            "https://example.com/api.php",
            Some(r#"{"next":"https://json.api.bad.example/drop"}"#)
        ));
        assert!(is_html_like_page(
            Some("text/plain"),
            "https://example.com/leak.txt",
            Some("dump https://plain.bad.example/x eval(base64_decode(\"YQ==\"))")
        ));
        assert!(!is_html_like_page(
            Some("image/png"),
            "https://example.com/image.php",
            Some("\u{89}PNG")
        ));
        // Empty JSON without URLs should not be treated as extractable page body.
        assert!(!is_html_like_page(
            Some("application/json"),
            "https://example.com/api/status",
            Some(r#"{"ok":true}"#)
        ));
    }

    #[test]
    fn json_api_update_endpoint_is_extractable() {
        // Real-world shape: mobile/app update JSON (authorized pdrmtzx-class endpoints).
        let body = r#"{"status":0,"data":{"f_type":"wgt","f_file":"http://m.pdrmtzx.example/app/fl/x.wgt","f_body":"<div>updated</div>"}}"#;
        assert!(is_html_like_page(
            Some("application/json; charset=utf-8"),
            "https://ap.pdrmtzx.example/api/Service/update",
            Some(body)
        ));
        assert!(looks_like_url_rich_payload(body));
    }
}
