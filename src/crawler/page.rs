//! Page / robots / sitemap body fetch + extract pipeline.
//! Split from spider.rs for maintainability / file-size policy (#98).
//! Resource caps: `crate::resource` (enterprise footprint).
//! Secure-SDLC: render path uses RAII temp profile in `render` module.

use anyhow::Result;
use reqwest::Client;
use std::io::Read;
use std::path::PathBuf;
use url::Url;

use super::content::is_html_like_page;
use super::http::{fetch_javascript_bundle_links, send_with_retries_with};
use super::parser;
use super::render::{
    fetch_rendered_html_with, header_value, protection_challenge_message, retag_render_only_links,
};
use crate::config::CrawlerConfig;
use crate::model::CrawledPage;
use crate::resource::{MAX_HTML_BODY_BYTES, MAX_SITEMAP_BYTES};

pub(super) async fn fetch_robots_text(
    client: &Client,
    config: &CrawlerConfig,
    base_url: &Url,
) -> Option<String> {
    let robots_url = base_url.join("/robots.txt").ok()?;
    fetch_text(client, config, robots_url.as_str()).await.ok()
}

pub(super) async fn fetch_text(
    client: &Client,
    config: &CrawlerConfig,
    url: &str,
) -> Result<String> {
    let response = send_with_retries_with(client, config, url).await?;
    let status = response.status();
    let headers = response.headers().clone();
    if !status.is_success() {
        if let Some(message) = protection_challenge_message(status, &headers, None) {
            anyhow::bail!(message);
        }
        anyhow::bail!("HTTP {}", status);
    }
    let bytes = response.bytes().await?;
    let slice = if bytes.len() > MAX_HTML_BODY_BYTES {
        &bytes[..MAX_HTML_BODY_BYTES]
    } else {
        &bytes
    };
    let text = String::from_utf8_lossy(slice).into_owned();
    if let Some(message) = protection_challenge_message(status, &headers, Some(&text)) {
        anyhow::bail!(message);
    }
    Ok(text)
}

pub(super) async fn fetch_sitemap_text(
    client: &Client,
    config: &CrawlerConfig,
    url: &str,
) -> Result<String> {
    let response = send_with_retries_with(client, config, url).await?;
    let status = response.status();
    let headers = response.headers().clone();
    if !status.is_success() {
        if let Some(message) = protection_challenge_message(status, &headers, None) {
            anyhow::bail!(message);
        }
        anyhow::bail!("HTTP {}", status);
    }

    let content_type = header_value(&headers, "content-type");
    let mut bytes = response.bytes().await?;
    if bytes.len() > MAX_SITEMAP_BYTES {
        tracing::warn!(
            "sitemap truncated from {} to {} bytes: {}",
            bytes.len(),
            MAX_SITEMAP_BYTES,
            url
        );
        bytes = bytes.slice(..MAX_SITEMAP_BYTES);
    }
    let looks_gzip = url.to_ascii_lowercase().ends_with(".gz")
        || content_type.contains("gzip")
        || bytes.starts_with(&[0x1f, 0x8b]);

    let text = if looks_gzip {
        let mut decoder = flate2::read::GzDecoder::new(bytes.as_ref());
        let mut decoded = String::new();
        decoder.read_to_string(&mut decoded)?;
        decoded
    } else {
        String::from_utf8_lossy(&bytes).into_owned()
    };

    if let Some(message) = protection_challenge_message(status, &headers, Some(&text)) {
        anyhow::bail!(message);
    }
    Ok(text)
}

pub(super) async fn fetch_page_with(
    client: Client,
    config: CrawlerConfig,
    render_browser: Option<PathBuf>,
    url: &str,
) -> Result<CrawledPage> {
    let response = send_with_retries_with(&client, &config, url).await?;
    let status = response.status();
    let headers = response.headers().clone();
    let final_url = response.url().to_string();
    if !status.is_success() {
        if let Some(message) = protection_challenge_message(status, &headers, None) {
            anyhow::bail!(message);
        }
        anyhow::bail!("HTTP {}", status);
    }
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_ascii_lowercase());

    let body = match response.bytes().await {
        Ok(bytes) => {
            let slice = if bytes.len() > MAX_HTML_BODY_BYTES {
                tracing::debug!(
                    "HTML body truncated from {} to {} bytes for {}",
                    bytes.len(),
                    MAX_HTML_BODY_BYTES,
                    final_url
                );
                &bytes[..MAX_HTML_BODY_BYTES]
            } else {
                &bytes
            };
            Some(String::from_utf8_lossy(slice).into_owned())
        }
        Err(_) => None,
    };

    if !is_html_like_page(content_type.as_deref(), &final_url, body.as_deref()) {
        anyhow::bail!(
            "non-HTML content{}",
            content_type
                .as_deref()
                .map(|ct| format!(" ({})", ct))
                .unwrap_or_default()
        );
    }

    if let Some(ref html) = body {
        if let Some(message) = protection_challenge_message(status, &headers, Some(html)) {
            anyhow::bail!(message);
        }
    }

    let mut render_attempted = false;
    let mut render_succeeded = false;
    let mut used_rendered = false;

    // Enterprise RSS: never keep two full HTML clones unless render-js comparison needs both.
    let (static_body, rendered_body) =
        if config.render_js && body.is_some() && render_browser.is_some() {
            render_attempted = true;
            match fetch_rendered_html_with(&config, render_browser.as_ref(), url).await {
                Some(rendered) => {
                    render_succeeded = true;
                    used_rendered = true;
                    // Keep pre-render body for retag_render_only_links; rendered for extract.
                    (body, Some(rendered))
                }
                None => {
                    // Render failed: move static body once (no clone).
                    (None, body)
                }
            }
        } else {
            // No browser or render disabled: move body (no clone).
            (None, body)
        };

    let static_links = if used_rendered {
        static_body
            .as_deref()
            .map(|html| parser::extract_links(html, &final_url))
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let mut links = if let Some(ref html) = rendered_body {
        parser::extract_links(html, &final_url)
    } else {
        Vec::new()
    };

    if let Some(ref html) = rendered_body {
        if !config.extract_packs.is_empty() {
            if let Err(e) =
                parser::apply_extract_packs(html, &final_url, &config.extract_packs, &mut links)
            {
                tracing::warn!("extract-pack on page {}: {}", final_url, e);
            }
        }
    }

    if used_rendered {
        retag_render_only_links(&mut links, &static_links);
    }

    if let Some(refresh) = headers.get("refresh").and_then(|value| value.to_str().ok()) {
        if let Some(link) = parser::extract_refresh_header_link(refresh, &final_url) {
            if !links
                .iter()
                .any(|existing| existing.resolved_url == link.resolved_url)
            {
                links.push(link);
            }
        }
    }
    let js_bundle_links = fetch_javascript_bundle_links(&client, &config, &final_url, &links).await;
    for link in js_bundle_links {
        if !links
            .iter()
            .any(|existing| existing.resolved_url == link.resolved_url)
        {
            links.push(link);
        }
    }
    let canonical_url = rendered_body
        .as_deref()
        .and_then(|html| parser::extract_canonical_url(html, &final_url));

    Ok(CrawledPage {
        url: final_url,
        canonical_url,
        links,
        render_attempted,
        render_succeeded,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::Client;

    #[tokio::test]
    async fn fetch_page_extracts_http_refresh_header_link() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let body = "<html><body>refresh</body></html>";
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nRefresh: 0; URL=/jump.php?to=https%3A%2F%2Frefresh.bad.example%2F\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );

        tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buf = [0_u8; 1024];
            let _ = socket.read(&mut buf).await;
            socket.write_all(response.as_bytes()).await.unwrap();
        });

        let config = crate::config::Config::default().crawler;
        let page = fetch_page_with(Client::new(), config, None, &format!("http://{}/", addr))
            .await
            .unwrap();

        let expected = format!(
            "http://{}/jump.php?to=https%3A%2F%2Frefresh.bad.example%2F",
            addr
        );
        assert!(
            page.links.iter().any(|link| {
                link.source_tag == "http-refresh"
                    && link.resolved_url.as_deref() == Some(expected.as_str())
            }),
            "expected http-refresh link to {}, got: {:?}",
            expected,
            page.links
                .iter()
                .map(|l| (l.source_tag.as_str(), l.resolved_url.clone()))
                .collect::<Vec<_>>()
        );
    }

    #[tokio::test]
    async fn fetch_page_extracts_links_from_same_site_javascript_bundle() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                let mut buf = [0_u8; 2048];
                let n = socket.read(&mut buf).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]);
                let path = request
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or("/");
                let (content_type, body) = if path.starts_with("/assets/app.js") {
                    (
                        "application/javascript",
                        "const drop='https://bundle.bad.example/drop'; const page='../legacy/report.aspx?id=9';",
                    )
                } else {
                    (
                        "text/html",
                        "<html><body><script src=\"/assets/app.js\"></script></body></html>",
                    )
                };
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    content_type,
                    body.len(),
                    body
                );
                socket.write_all(response.as_bytes()).await.unwrap();
            }
        });

        let config = crate::config::Config::default().crawler;
        let page = fetch_page_with(
            Client::new(),
            config,
            None,
            &format!("http://{}/index.php", addr),
        )
        .await
        .unwrap();
        let urls = page
            .links
            .iter()
            .filter_map(|link| link.resolved_url.clone())
            .collect::<Vec<_>>();

        assert!(urls.contains(&"https://bundle.bad.example/drop".to_string()));
        assert!(urls.contains(&format!("http://{}/legacy/report.aspx?id=9", addr)));
        assert!(page.links.iter().any(|link| {
            link.source_tag == "js-bundle" && link.source_file.ends_with("/assets/app.js")
        }));
    }
}
