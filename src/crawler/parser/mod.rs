//! Link extraction pipeline (facade).
//!
//! Split for maintainability:
//! - `html`: DOM tag/attribute/meta/form extractors
//! - `text`: JS/CSS/raw extractors
//! - `util`: normalize/dedup/domain/shared push helpers

mod extract_pack;
mod html;
mod text;
mod text_server;
mod util;

use scraper::{Html, Selector};
use url::Url;

use crate::model::*;
pub use extract_pack::{
    apply_extract_packs, resolve_extract_pack_path, CompiledExtractPack, EXTRACT_PACK_SCHEMA,
    RECOMMENDED_DEMO_PACK, RECOMMENDED_MULTI_STACK_PACK,
};
use html::*;
use text::*;
use util::*;

thread_local! {
    static EXTRACT_DEPTH: std::cell::Cell<u8> = std::cell::Cell::new(0);
}

pub fn extract_links(html: &str, base_url: &str) -> Vec<ExtractedLink> {
    let depth = EXTRACT_DEPTH.with(|d| d.get());
    if depth >= 3 {
        return Vec::new();
    }
    EXTRACT_DEPTH.with(|d| d.set(depth + 1));
    let result = extract_links_inner(html, base_url);
    EXTRACT_DEPTH.with(|d| d.set(depth));
    result
}

fn extract_links_inner(html: &str, base_url: &str) -> Vec<ExtractedLink> {
    crate::resource::reset_peel_budget_stats();
    let mut links = Vec::new();
    let base = match Url::parse(base_url) {
        Ok(u) => u,
        Err(_) => return links,
    };

    // Enterprise RSS: hard-clip oversize dumps before DOM parse + peels.
    let html = {
        let max = crate::resource::MAX_EXTRACT_INPUT_BYTES;
        if html.len() <= max {
            html
        } else {
            let mut e = max;
            while e > 0 && !html.is_char_boundary(e) {
                e -= 1;
            }
            &html[..e]
        }
    };

    let base_host = base.host_str().unwrap_or_default();
    let site_domain = site_scope_domain(base_host);
    let document = Html::parse_document(html);
    let effective_base = document_base_url(&document, &base);
    extract_base_hijack_links(&document, &base, &site_domain, &mut links);

    for (tag, attr) in [
        ("a", "href"),
        ("area", "href"),
        ("script", "src"),
        ("iframe", "src"),
        ("frame", "src"),
        ("link", "href"),
        ("img", "src"),
        ("img", "srcset"),
        ("source", "src"),
        ("source", "srcset"),
        ("video", "src"),
        ("video", "poster"),
        ("audio", "src"),
        ("object", "data"),
        ("embed", "src"),
        ("track", "src"),
        ("form", "action"),
        ("input", "formaction"),
        ("button", "formaction"),
        ("blockquote", "cite"),
        ("q", "cite"),
        ("ins", "cite"),
        ("del", "cite"),
        ("a", "ping"),
        ("area", "ping"),
        ("body", "background"),
        ("table", "background"),
        ("td", "background"),
        ("th", "background"),
        // AMP component URL surfaces (SEO malware / injected AMP fragments) — #82
        ("amp-img", "src"),
        ("amp-iframe", "src"),
        ("amp-video", "src"),
        ("amp-audio", "src"),
        ("amp-anim", "src"),
        ("amp-install-serviceworker", "src"),
    ] {
        extract_tag_links(
            &document,
            tag,
            attr,
            &effective_base,
            &site_domain,
            &mut links,
        );
    }

    for attr in [
        "data-url",
        "data-href",
        "data-link",
        "data-src",
        "data-target",
        "data-redirect",
        "data-url-template",
        "data-original",
        "data-lazy-src",
        "data-bg",
        "data-bg-src",
        "data-background",
        "data-background-image",
        "data-srcset",
        "data-original-src",
        "data-lazy",
        "data-url-full",
        "data-lazy-url",
        "data-image",
        "data-src-retina",
        "data-desktop-src",
        "data-mobile-src",
        "data-large",
        "data-full",
        "data-thumb",
        "data-poster",
        "ping",
        "poster",
        "cite",
        "formaction",
        "srcdoc",
    ] {
        extract_attribute_links(&document, attr, &effective_base, &site_domain, &mut links);
    }

    extract_meta_refresh(&document, &effective_base, &site_domain, &mut links);
    extract_robots_meta_signals(&document, &effective_base, &site_domain, &mut links);
    extract_meta_url_links(&document, &effective_base, &site_domain, &mut links);
    html::extract_social_meta_image_links(&document, &effective_base, &site_domain, &mut links);
    extract_structured_data_links(&document, &effective_base, &site_domain, &mut links);
    extract_srcdoc_links(&document, &effective_base, &mut links);
    extract_value_links(&document, &effective_base, &site_domain, &mut links);
    extract_form_get_links(&document, &effective_base, &site_domain, &mut links);
    extract_event_handler_links(&document, &effective_base, &site_domain, &mut links);
    html::extract_template_attr_links(&document, &effective_base, &site_domain, &mut links);
    extract_js_urls(html, &effective_base, &site_domain, &mut links);
    extract_json_embedded_urls(html, &effective_base, &site_domain, &mut links);
    extract_import_map_urls(html, &effective_base, &site_domain, &mut links);
    extract_css_urls(html, &effective_base, &site_domain, &mut links);
    extract_comment_page_paths(html, &effective_base, &site_domain, &mut links);
    // Also run server/CMS inject peels on full page body (IR dumps often sit outside HTML comments).
    text_server::extract_server_side_injection_urls(
        html,
        &effective_base,
        &site_domain,
        &mut links,
    );
    extract_quoted_page_paths(html, &effective_base, &site_domain, &mut links);
    extract_raw_urls(html, &effective_base, &site_domain, &mut links);
    extract_escaped_urls(html, &effective_base, &site_domain, &mut links);
    extract_percent_encoded_urls(html, &effective_base, &site_domain, &mut links);
    extract_data_html_urls(html, &effective_base, &site_domain, &mut links);
    extract_noscript_urls(html, &effective_base, &site_domain, &mut links);
    extract_html_template_urls(html, &effective_base, &site_domain, &mut links);
    extract_svg_xlink_urls(html, &effective_base, &site_domain, &mut links);
    extract_spa_webpack_urls(html, &effective_base, &site_domain, &mut links);

    links.sort_by(|a, b| {
        a.resolved_url
            .cmp(&b.resolved_url)
            .then(source_priority(&a.source_tag).cmp(&source_priority(&b.source_tag)))
            .then(a.source_tag.cmp(&b.source_tag))
    });
    links.dedup_by(|a, b| a.resolved_url == b.resolved_url);
    // Enterprise RSS: hard cap + reclaim excess capacity after large temporary growth.
    crate::resource::finalize_extracted_links(&mut links);
    crate::resource::reclaim_ascii_lowercase_scratch();
    links
}

pub fn extract_canonical_url(html: &str, base_url: &str) -> Option<String> {
    let base = Url::parse(base_url).ok()?;
    let document = Html::parse_document(html);
    let effective_base = document_base_url(&document, &base);
    let selector = Selector::parse(r#"link[rel][href]"#).ok()?;
    for element in document.select(&selector) {
        let rel = element.value().attr("rel").unwrap_or_default();
        if rel
            .split_whitespace()
            .any(|part| part.eq_ignore_ascii_case("canonical"))
        {
            let href = element.value().attr("href")?.trim();
            let normalized = normalize_raw_link(href, &effective_base);
            let mut canonical = effective_base.join(&normalized).ok()?;
            canonicalize_basic_url(&mut canonical);
            let canonical = canonical.to_string();
            return normalize_crawl_url(&canonical).or(Some(canonical));
        }
    }
    None
}

pub use html::extract_refresh_header_link;
pub use text::extract_links_from_javascript;
pub use util::{
    crawl_dedup_key, is_associated_domain, is_crawlable_page_url, normalize_crawl_url,
    site_scope_domain,
};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_stack;
