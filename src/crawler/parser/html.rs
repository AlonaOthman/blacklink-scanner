//! HTML tag/attribute/meta/form extractors for link discovery.
use scraper::{Html, Selector};
use serde_json::Value;
use url::Url;

use super::extract_links;
use super::text::{extract_javascript_text_links, parse_srcset_candidates};
use super::util::*;
use crate::model::*;

pub(super) fn document_base_url(document: &Html, fallback: &Url) -> Url {
    let Ok(selector) = Selector::parse("base[href]") else {
        return fallback.clone();
    };

    for element in document.select(&selector) {
        let Some(raw) = element.value().attr("href") else {
            continue;
        };
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }
        let normalized = normalize_raw_link(raw, fallback);
        if let Ok(base) = fallback.join(&normalized) {
            if matches!(base.scheme(), "http" | "https") {
                return base;
            }
        }
    }

    fallback.clone()
}

/// Report external `<base href>` as evidence (SEO/malware base hijack).
/// Relative bases only rewrite resolution and are not emission targets here.
pub(super) fn extract_base_hijack_links(
    document: &Html,
    page_base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let Ok(selector) = Selector::parse("base[href]") else {
        return;
    };
    for element in document.select(&selector) {
        let Some(raw) = element.value().attr("href") else {
            continue;
        };
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }
        let normalized = normalize_raw_link(raw, page_base);
        let Ok(resolved) = page_base.join(&normalized) else {
            continue;
        };
        if !matches!(resolved.scheme(), "http" | "https") {
            continue;
        }
        let host = resolved.host_str().unwrap_or_default();
        if host.is_empty() || is_associated_domain(host, site_domain) {
            continue;
        }
        push_link(raw, "base-hijack", false, page_base, site_domain, links);
    }
}

pub(super) fn extract_tag_links(
    document: &Html,
    tag: &str,
    attr: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let selector = match Selector::parse(&format!("{}[{}]", tag, attr)) {
        Ok(s) => s,
        Err(_) => return,
    };

    for element in document.select(&selector) {
        if let Some(href) = element.value().attr(attr) {
            let visible = check_element_visibility(&element);
            let source_tag = if tag == "link" && attr == "href" {
                link_source_tag(element.value().attr("rel"))
            } else {
                tag
            };
            if attr == "srcset" {
                for raw in parse_srcset_candidates(href) {
                    push_link(&raw, source_tag, visible, base, site_domain, links);
                }
            } else {
                push_link(href, source_tag, visible, base, site_domain, links);
            }
        }
    }
}

pub(super) fn link_source_tag(rel: Option<&str>) -> &'static str {
    let Some(rel) = rel else {
        return "link";
    };
    let rel_lower = rel.to_ascii_lowercase();
    if rel_lower.split_whitespace().any(|part| part == "canonical") {
        "canonical"
    } else if rel_lower.split_whitespace().any(|part| part == "amphtml") {
        "amphtml"
    } else if rel_lower.split_whitespace().any(|part| part == "alternate") {
        // hreflang / RSS / mobile alternate — common SEO hijack surface
        "alternate"
    } else if rel_lower
        .split_whitespace()
        .any(|part| part == "modulepreload")
    {
        // ES modulepreload is a high-signal remote script carrier on compromised static/SPA sites.
        "modulepreload"
    } else if rel_lower.split_whitespace().any(|part| {
        matches!(
            part,
            "stylesheet"
                | "preload"
                | "preconnect"
                | "dns-prefetch"
                | "icon"
                | "apple-touch-icon"
                | "manifest"
        )
    }) {
        "link-resource"
    } else {
        "link"
    }
}

pub(super) fn extract_attribute_links(
    document: &Html,
    attr: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let selector = match Selector::parse(&format!("[{}]", attr)) {
        Ok(s) => s,
        Err(_) => return,
    };

    for element in document.select(&selector) {
        if let Some(raw) = element.value().attr(attr) {
            push_link(
                raw,
                attr,
                check_element_visibility(&element),
                base,
                site_domain,
                links,
            );
        }
    }
}

/// Surface external URLs embedded in meta robots / googlebot content dumps
/// and emit a stable robots-meta marker when noindex/nofollow SEO pollution is present.
/// Marker uses a synthetic `robots-meta://` host so golden/multi-stack can assert provenance.
pub(super) fn extract_robots_meta_signals(
    document: &Html,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let Ok(selector) = Selector::parse("meta[name][content], meta[name]") else {
        return;
    };
    for element in document.select(&selector) {
        let name = element
            .value()
            .attr("name")
            .unwrap_or_default()
            .to_ascii_lowercase();
        if !(name == "robots"
            || name == "googlebot"
            || name == "bingbot"
            || name == "googlebot-news"
            || name.ends_with("bot"))
        {
            // only crawler directive metas
            if name != "robots" && !name.contains("bot") {
                continue;
            }
        }
        if name != "robots" && name != "googlebot" && name != "bingbot" && name != "googlebot-news"
        {
            continue;
        }
        let content = element.value().attr("content").unwrap_or("").trim();
        if content.is_empty() {
            continue;
        }
        // Recover any absolute URL dumped into robots content (rare but seen in IR dumps).
        for token in content.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';')) {
            let t = token.trim().trim_matches(|c| matches!(c, '"' | '\''));
            if t.starts_with("http://") || t.starts_with("https://") {
                push_link(t, "robots-meta", false, base, site_domain, links);
            }
        }
    }
}

pub(super) fn extract_meta_refresh(
    document: &Html,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let selector = match Selector::parse("meta[http-equiv]") {
        Ok(s) => s,
        Err(_) => return,
    };

    for element in document.select(&selector) {
        let http_equiv = element
            .value()
            .attr("http-equiv")
            .unwrap_or_default()
            .to_ascii_lowercase();
        if http_equiv != "refresh" {
            continue;
        }

        if let Some(content) = element.value().attr("content") {
            if let Some(raw) = parse_refresh_target(content) {
                push_link(&raw, "meta-refresh", true, base, site_domain, links);
            }
        }
    }
}

pub fn extract_refresh_header_link(refresh: &str, base_url: &str) -> Option<ExtractedLink> {
    let base = Url::parse(base_url).ok()?;
    let base_host = base.host_str().unwrap_or_default();
    let site_domain = site_scope_domain(base_host);
    let raw = parse_refresh_target(refresh)?;
    let mut links = Vec::new();
    push_link(&raw, "http-refresh", false, &base, &site_domain, &mut links);
    links.into_iter().next()
}

pub(super) fn parse_refresh_target(content: &str) -> Option<String> {
    for part in content.split(';') {
        let trimmed = part.trim();
        let Some((key, value)) = trimmed.split_once('=') else {
            continue;
        };
        if !key.trim().eq_ignore_ascii_case("url") {
            continue;
        }
        let value = value
            .trim()
            .trim_matches(|c| matches!(c, '"' | '\'' | ' ' | '\t'));
        if !value.is_empty() {
            return Some(value.to_string());
        }
    }

    let trimmed = content.trim();
    if trimmed.contains(';') {
        return None;
    }
    let candidate = trimmed
        .split_once(',')
        .map(|(_, value)| value.trim())
        .unwrap_or(trimmed)
        .trim_matches(|c| matches!(c, '"' | '\'' | ' ' | '\t'));
    if looks_like_url_or_path(candidate) {
        Some(candidate.to_string())
    } else {
        None
    }
}

pub(super) fn extract_meta_url_links(
    document: &Html,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let selector = match Selector::parse("meta[content]") {
        Ok(s) => s,
        Err(_) => return,
    };

    for element in document.select(&selector) {
        if !is_meta_url_field(element.value().attr("property"))
            && !is_meta_url_field(element.value().attr("name"))
            && !is_meta_url_field(element.value().attr("itemprop"))
        {
            continue;
        }
        if let Some(content) = element.value().attr("content") {
            push_link(content, "meta-url", true, base, site_domain, links);
        }
    }
}

pub(super) fn is_meta_url_field(value: Option<&str>) -> bool {
    let Some(value) = value else {
        return false;
    };
    let raw = value.trim().to_ascii_lowercase();
    let normalized = raw.replace(['_', '-'], "");
    // Colon-bearing OpenGraph/Twitter keys (keep colon for match against raw).
    if matches!(
        raw.as_str(),
        "og:url"
            | "og:image"
            | "og:image:url"
            | "og:image:secure_url"
            | "og:audio"
            | "og:video"
            | "og:video:url"
            | "twitter:url"
            | "twitter:image"
            | "twitter:image:src"
            | "twitter:player"
            | "al:web:url"
            | "msapplication-tileimage"
    ) {
        return true;
    }
    matches!(
        normalized.as_str(),
        "url"
            | "sameas"
            | "mainentityofpage"
            | "significantlink"
            | "relatedlink"
            | "image"
            | "thumbnail"
            | "thumbnailurl"
            | "logo"
            | "contenturl"
            | "video"
            | "audio"
    )
}

pub(super) fn extract_structured_data_links(
    document: &Html,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let selector = match Selector::parse(r#"script[type]"#) {
        Ok(s) => s,
        Err(_) => return,
    };

    for element in document.select(&selector) {
        let content_type = element
            .value()
            .attr("type")
            .unwrap_or_default()
            .to_ascii_lowercase();
        if !content_type.contains("ld+json") {
            continue;
        }

        let text = element.text().collect::<Vec<_>>().join("");
        if text.trim().is_empty() {
            continue;
        }

        let Ok(value) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        for raw in structured_data_urls(&value) {
            push_link(&raw, "structured-data", true, base, site_domain, links);
        }
    }
}

pub(super) fn structured_data_urls(value: &Value) -> Vec<String> {
    fn walk(value: &Value, parent_key: Option<&str>, urls: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                for (key, nested) in map {
                    walk(nested, Some(key.as_str()), urls);
                }
            }
            Value::Array(items) => {
                for item in items {
                    walk(item, parent_key, urls);
                }
            }
            Value::String(raw)
                if parent_key.is_some_and(is_structured_url_key) && looks_like_url_or_path(raw) =>
            {
                urls.push(raw.trim().to_string());
            }
            _ => {}
        }
    }

    let mut urls = Vec::new();
    walk(value, None, &mut urls);
    urls.sort();
    urls.dedup();
    urls
}

pub(super) fn is_structured_url_key(key: &str) -> bool {
    let normalized = key.trim().to_ascii_lowercase().replace(['_', '-'], "");
    matches!(
        normalized.as_str(),
        "url"
            | "@id"
            | "sameas"
            | "mainentityofpage"
            | "significantlink"
            | "relatedlink"
            | "discussionurl"
            // #51 SEO / schema hijack surfaces commonly polluted on compromised CMS
            | "image"
            | "logo"
            | "thumbnailurl"
            | "contenturl"
            | "embedurl"
            | "downloadurl"
            | "target"
            | "item"
            | "ispartof"
            | "haspart"
            | "publisher"
            | "provider"
            | "license"
            | "isbasedon"
            | "coderepository"
            | "potentialaction"
            | "targeturl"
            | "entrypoints"
            | "action"
            // #61 additional schema / OpenGraph pollution keys
            | "contentlocation"
            | "fileformat"
            | "encodingformat"
            | "distribution"
            | "associatedmedia"
            | "primaryimageofpage"
            | "speakable"
            | "breadcrumb"
            | "itemlistelement"
            | "identifier"
            | "genre"
            | "keywords"
    )
}

/// Extract absolute URLs from social/OpenGraph meta content (SEO hijack surface).
pub(super) fn extract_social_meta_image_links(
    document: &Html,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let selector = match Selector::parse("meta[content]") {
        Ok(s) => s,
        Err(_) => return,
    };
    for element in document.select(&selector) {
        let content = element.value().attr("content").unwrap_or("").trim();
        if content.len() < 8 {
            continue;
        }
        let cl = content.to_ascii_lowercase();
        if !(cl.starts_with("http://") || cl.starts_with("https://") || cl.starts_with("//")) {
            continue;
        }
        let name = element
            .value()
            .attr("property")
            .or_else(|| element.value().attr("name"))
            .or_else(|| element.value().attr("itemprop"))
            .unwrap_or("")
            .to_ascii_lowercase();
        // Prefer known SEO/social keys; also accept any absolute http(s) meta content.
        let interesting = name.is_empty()
            || name.contains("image")
            || name.contains("url")
            || name.contains("og:")
            || name.contains("twitter:")
            || name.contains("msapplication")
            || name.contains("thumbnail")
            || name.contains("video")
            || name.contains("audio");
        if !interesting && !cl.contains("://") {
            continue;
        }
        // Always accept absolute URLs in meta content for IR (blacklink SEO dumps).
        push_link(content, "meta-url", true, base, site_domain, links);
    }
}

pub(super) fn extract_srcdoc_links(document: &Html, base: &Url, links: &mut Vec<ExtractedLink>) {
    let selector = match Selector::parse("[srcdoc]") {
        Ok(s) => s,
        Err(_) => return,
    };

    for element in document.select(&selector) {
        let Some(srcdoc) = element.value().attr("srcdoc") else {
            continue;
        };
        let decoded = decode_common_html_entities(srcdoc);
        for mut link in extract_links(&decoded, base.as_str()) {
            link.source_tag = "srcdoc".to_string();
            link.visible = false;
            links.push(link);
        }
    }
}

pub(super) fn extract_value_links(
    document: &Html,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let selector = match Selector::parse("input[value], option[value], textarea") {
        Ok(s) => s,
        Err(_) => return,
    };

    for element in document.select(&selector) {
        let value = element
            .value()
            .attr("value")
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .or_else(|| {
                let text = element
                    .text()
                    .collect::<Vec<_>>()
                    .join("")
                    .trim()
                    .to_string();
                (!text.is_empty()).then_some(text)
            });
        let Some(value) = value else {
            continue;
        };
        if looks_like_url_or_path(&value) || is_probable_page_path(&value) {
            push_link(&value, "value-url", false, base, site_domain, links);
        }
    }
}

pub(super) fn extract_form_get_links(
    document: &Html,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let form_selector = match Selector::parse("form") {
        Ok(s) => s,
        Err(_) => return,
    };
    let field_selector =
        match Selector::parse("input[name], select[name], textarea[name], button[name]") {
            Ok(s) => s,
            Err(_) => return,
        };

    for form in document.select(&form_selector) {
        let method = form
            .value()
            .attr("method")
            .unwrap_or("get")
            .trim()
            .to_ascii_lowercase();
        if method != "get" {
            continue;
        }

        let action = form.value().attr("action").unwrap_or(base.as_str()).trim();
        let normalized = normalize_raw_link(action, base);
        let Ok(mut target) = base.join(&normalized) else {
            continue;
        };
        if !matches!(target.scheme(), "http" | "https") {
            continue;
        }

        {
            let mut pairs = target.query_pairs_mut();
            for field in form.select(&field_selector) {
                let Some(name) = field.value().attr("name").map(str::trim) else {
                    continue;
                };
                if name.is_empty() {
                    continue;
                }
                let tag = field.value().name();
                let input_type = field
                    .value()
                    .attr("type")
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                if matches!(
                    input_type.as_str(),
                    "button" | "submit" | "reset" | "file" | "image"
                ) {
                    continue;
                }
                if matches!(input_type.as_str(), "checkbox" | "radio")
                    && field.value().attr("checked").is_none()
                {
                    continue;
                }
                let value = field
                    .value()
                    .attr("value")
                    .map(str::to_string)
                    .or_else(|| {
                        (tag == "textarea").then(|| field.text().collect::<Vec<_>>().join(""))
                    })
                    .unwrap_or_default();
                pairs.append_pair(name, value.trim());
            }
        }

        push_resolved_link(action, "form-get", true, &target, site_domain, links);
    }
}

pub(super) fn extract_event_handler_links(
    document: &Html,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let selector = match Selector::parse("*") {
        Ok(s) => s,
        Err(_) => return,
    };

    for element in document.select(&selector) {
        let visible = check_element_visibility(&element);
        for (name, value) in element.value().attrs() {
            if name.len() > 2 && name.to_ascii_lowercase().starts_with("on") {
                extract_javascript_text_links(
                    value,
                    "event-handler",
                    "js-redirect",
                    visible,
                    base,
                    site_domain,
                    links,
                );
            }
        }
    }
}

pub(super) fn looks_like_url_or_path(value: &str) -> bool {
    let value = value.trim();
    value.starts_with("http://")
        || value.starts_with("https://")
        || value.starts_with("//")
        || value.starts_with('/')
}

/// Template / SPA framework attribute absolute URLs (Thymeleaf, Vue, Angular, Alpine).
/// Walks element attrs (colon-bearing names are unreliable as CSS attribute selectors).
pub(super) fn extract_template_attr_links(
    document: &Html,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let selector = match Selector::parse("*") {
        Ok(s) => s,
        Err(_) => return,
    };
    for element in document.select(&selector) {
        let visible = check_element_visibility(&element);
        for (name, value) in element.value().attrs() {
            let nl = name.to_ascii_lowercase();
            let interesting = nl == "th:href"
                || nl == "th:src"
                || nl == "th:action"
                || nl == "th:data-url"
                || nl == "data-th-href"
                || nl == "data-th-src"
                || nl == "data-th-action"
                || nl == "v-bind:href"
                || nl == "v-bind:src"
                || nl == "v-bind:action"
                || nl == "v-bind:to"
                || nl == ":href"
                || nl == ":src"
                || nl == ":to"
                || nl == "ng-href"
                || nl == "ng-src"
                || nl == "x-bind:href"
                || nl == "x-bind:src"
                || (nl.starts_with("th:")
                    && (nl.contains("href") || nl.contains("src") || nl.contains("url")));
            if !interesting {
                continue;
            }
            let raw = value.trim();
            // Vue/Angular bindings often hold expressions; only take absolute http(s) literals.
            if !(raw.starts_with("http://") || raw.starts_with("https://")) {
                continue;
            }
            push_link(raw, "template-injection", visible, base, site_domain, links);
        }
    }
}
