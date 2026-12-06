//! HTTP fetch helpers for crawler (retries + same-site JS bundle peel).
//! Split from spider.rs for maintainability / file-size policy (#97).
//! Resource caps: `crate::resource` (enterprise footprint).

use anyhow::Result;
use reqwest::Client;
use std::collections::BTreeSet;
use tokio::time::{sleep, timeout};

use super::content::{looks_like_javascript_content, should_fetch_javascript_bundle};
use super::parser;
use crate::config::CrawlerConfig;
use crate::model::ExtractedLink;
use crate::resource::{MAX_JS_BUNDLES_PER_PAGE, MAX_JS_BUNDLE_BYTES};

pub(super) async fn send_with_retries_with(
    client: &Client,
    config: &CrawlerConfig,
    url: &str,
) -> Result<reqwest::Response> {
    let attempts = config.retries.saturating_add(1).max(1);
    let mut last_error = None;
    for attempt in 1..=attempts {
        match client.get(url).send().await {
            Ok(response) => return Ok(response),
            Err(e) => {
                last_error = Some(e);
                if attempt < attempts {
                    sleep(std::time::Duration::from_millis(250 * attempt as u64)).await;
                }
            }
        }
    }

    Err(last_error
        .map(anyhow::Error::from)
        .unwrap_or_else(|| anyhow::anyhow!("request failed")))
}

pub(super) async fn fetch_javascript_bundle_links(
    client: &Client,
    config: &CrawlerConfig,
    page_url: &str,
    links: &[ExtractedLink],
) -> Vec<ExtractedLink> {
    // Enterprise RSS: shallow jobs (quick / max_pages<=5) skip remote JS bundles.
    // Portal homepages often ship multi-hundred-KB chunks; re-running full extract on
    // each bundle dominated live-scan CPU and caused multi-minute hangs.
    if config.max_pages <= 5 {
        return Vec::new();
    }
    let scripts = links
        .iter()
        .filter(|link| link.source_tag == "script")
        .filter_map(|link| link.resolved_url.as_deref())
        .filter(|url| should_fetch_javascript_bundle(url, page_url))
        .map(str::to_string)
        .collect::<BTreeSet<_>>();

    let mut extracted = Vec::new();
    for script_url in scripts.into_iter().take(MAX_JS_BUNDLES_PER_PAGE) {
        let Some(mut js) = fetch_javascript_bundle_text(client, config, &script_url).await else {
            continue;
        };
        for mut link in parser::extract_links_from_javascript(&js, &script_url) {
            link.source_file = script_url.clone();
            extracted.push(link);
        }
        if !config.extract_packs.is_empty() {
            let mut pack_links = Vec::new();
            if let Err(e) = parser::apply_extract_packs(
                &js,
                &script_url,
                &config.extract_packs,
                &mut pack_links,
            ) {
                tracing::warn!("extract-pack on js {}: {}", script_url, e);
            } else {
                for mut link in pack_links {
                    link.source_file = script_url.clone();
                    extracted.push(link);
                }
            }
        }
        // Enterprise RSS: drop bundle body immediately after extract.
        js.clear();
        crate::resource::reclaim_string(&mut js);
    }

    extracted
}

pub(super) async fn fetch_javascript_bundle_text(
    client: &Client,
    config: &CrawlerConfig,
    script_url: &str,
) -> Option<String> {
    let response = timeout(
        std::time::Duration::from_secs(config.timeout.max(1)),
        client
            .get(script_url)
            .header(
                "accept",
                "application/javascript, text/javascript, */*;q=0.5",
            )
            .send(),
    )
    .await
    .ok()?
    .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let final_url = response.url().to_string();
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !looks_like_javascript_content(&content_type, &final_url) {
        return None;
    }
    if response
        .content_length()
        .is_some_and(|len| len > MAX_JS_BUNDLE_BYTES as u64)
    {
        return None;
    }
    let bytes = response.bytes().await.ok()?;
    if bytes.len() > MAX_JS_BUNDLE_BYTES {
        return None;
    }
    Some(String::from_utf8_lossy(&bytes).into_owned())
}
