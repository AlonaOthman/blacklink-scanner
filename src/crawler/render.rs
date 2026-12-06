//! Headless render helpers + RAII temp profile cleanup.
//! Secure-SDLC: TempProfileDir always removed on Drop (panic/timeout/success).
//! Split from spider.rs for maintainability / file-size policy (#96).

use reqwest::header::HeaderMap;
use reqwest::StatusCode;
use std::path::{Path, PathBuf};
use tokio::process::Command;
use tokio::time::timeout;

use crate::config::CrawlerConfig;
use crate::model::ExtractedLink;
use crate::resource::MAX_HTML_BODY_BYTES;

use super::content::static_resolved_url_set;

/// RAII temp profile for headless Chrome/Edge — always removed on drop (panic/timeout/success).
pub(super) struct TempProfileDir(PathBuf);

impl TempProfileDir {
    fn create() -> Self {
        let stamp = chrono::Utc::now()
            .timestamp_nanos_opt()
            .unwrap_or_else(|| chrono::Utc::now().timestamp_micros());
        let dir = std::env::temp_dir().join(format!("blacklink-render-{}", stamp));
        let _ = std::fs::create_dir_all(&dir);
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempProfileDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(crate) fn retag_render_only_links(
    rendered_links: &mut [ExtractedLink],
    static_links: &[ExtractedLink],
) {
    let static_urls = static_resolved_url_set(static_links);
    for link in rendered_links.iter_mut() {
        let Some(resolved) = link.resolved_url.as_deref() else {
            continue;
        };
        if static_urls.contains(resolved) {
            continue;
        }
        // Keep specialized carriers if extractors already labeled them strongly.
        if matches!(
            link.source_tag.as_str(),
            "comment-injection"
                | "server-injection"
                | "js-obfuscated"
                | "cms-injection"
                | "importmap"
                | "modulepreload"
                | "html-template"
                | "template-injection"
                | "percent-encoded"
                | "data-html"
                | "json-embedded"
                | "js-bundle"
                | "http-refresh"
                | "external-redirect"
        ) {
            continue;
        }
        link.source_tag = "js-rendered".to_string();
    }
}

pub(super) async fn fetch_rendered_html_with(
    config: &CrawlerConfig,
    render_browser: Option<&PathBuf>,
    url: &str,
) -> Option<String> {
    let browser = render_browser?;
    // RAII: profile dir always cleaned even if child is killed / panic / timeout.
    let profile_dir = TempProfileDir::create();
    let virtual_time_budget = config.render_timeout.saturating_mul(1000).max(1000);

    let mut command = Command::new(browser);
    command
        .arg("--headless=new")
        .arg("--disable-gpu")
        .arg("--disable-extensions")
        .arg("--disable-background-networking")
        .arg("--disable-sync")
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg("--disable-dev-shm-usage")
        .arg(format!("--user-agent={}", config.user_agent))
        .arg(format!(
            "--user-data-dir={}",
            profile_dir.path().to_string_lossy()
        ))
        .arg(format!("--virtual-time-budget={}", virtual_time_budget))
        .arg("--dump-dom")
        .kill_on_drop(true)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());

    if let Some(proxy) = &config.proxy {
        command.arg(format!("--proxy-server={}", proxy));
    }

    command.arg(url);

    let child = match command.spawn() {
        Ok(child) => child,
        Err(e) => {
            tracing::debug!("Headless render spawn failed for {}: {}", url, e);
            return None;
        }
    };

    // On timeout the future (and Child) is dropped → kill_on_drop cleans the process.
    // TempProfileDir Drop always removes the user-data-dir.
    let result = timeout(
        std::time::Duration::from_secs(config.render_timeout.saturating_add(3)),
        child.wait_with_output(),
    )
    .await;

    let output = match result {
        Ok(Ok(output)) if output.status.success() => output,
        Ok(Ok(output)) => {
            tracing::debug!(
                "Headless render failed for {} with status {:?}",
                url,
                output.status.code()
            );
            return None;
        }
        Ok(Err(e)) => {
            tracing::debug!("Headless render command failed for {}: {}", url, e);
            return None;
        }
        Err(_) => {
            tracing::debug!(
                "Headless render timed out for {} — child killed via kill_on_drop, temp profile removed",
                url
            );
            return None;
        }
    };

    // Cap rendered DOM like static HTML to bound peak RSS.
    let mut html = String::from_utf8_lossy(&output.stdout).into_owned();
    if html.len() > MAX_HTML_BODY_BYTES {
        html.truncate(MAX_HTML_BODY_BYTES);
    }
    if html.trim().is_empty() || !html.to_ascii_lowercase().contains("<html") {
        return None;
    }

    Some(html)
}

pub(super) fn find_headless_browser() -> Option<PathBuf> {
    let candidates = browser_candidates();
    candidates.into_iter().find(|candidate| {
        if candidate.components().count() > 1 {
            candidate.exists()
        } else {
            command_exists(candidate)
        }
    })
}

pub(super) fn browser_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    #[cfg(target_os = "windows")]
    {
        if let Some(program_files) = std::env::var_os("ProgramFiles") {
            let base = PathBuf::from(program_files);
            candidates.push(base.join("Microsoft\\Edge\\Application\\msedge.exe"));
            candidates.push(base.join("Google\\Chrome\\Application\\chrome.exe"));
        }
        if let Some(program_files_x86) = std::env::var_os("ProgramFiles(x86)") {
            let base = PathBuf::from(program_files_x86);
            candidates.push(base.join("Microsoft\\Edge\\Application\\msedge.exe"));
            candidates.push(base.join("Google\\Chrome\\Application\\chrome.exe"));
        }
        candidates.push(PathBuf::from("msedge"));
        candidates.push(PathBuf::from("chrome"));
    }

    #[cfg(not(target_os = "windows"))]
    {
        candidates.push(PathBuf::from("google-chrome"));
        candidates.push(PathBuf::from("chromium"));
        candidates.push(PathBuf::from("chromium-browser"));
        candidates.push(PathBuf::from("microsoft-edge"));
    }

    candidates
}

pub(super) fn command_exists(command: &Path) -> bool {
    let Some(name) = command.to_str() else {
        return false;
    };

    std::process::Command::new(name)
        .arg("--version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

// temp_profile_dir replaced by TempProfileDir RAII

pub(super) fn protection_challenge_message(
    status: StatusCode,
    headers: &HeaderMap,
    body: Option<&str>,
) -> Option<String> {
    let server = header_value(headers, "server");
    let has_cloudflare_header = headers.contains_key("cf-ray")
        || headers.contains_key("cf-cache-status")
        || headers.contains_key("cf-mitigated")
        || server.contains("cloudflare");

    let body_lower = body
        .map(|text| text.to_ascii_lowercase())
        .unwrap_or_default();
    let body_looks_like_cf = body_lower.contains("cf-chl")
        || body_lower.contains("cdn-cgi/challenge-platform")
        || body_lower.contains("cloudflare ray id")
        || body_lower.contains("checking your browser")
        || body_lower.contains("just a moment");

    if has_cloudflare_header
        && (status == StatusCode::FORBIDDEN
            || status == StatusCode::TOO_MANY_REQUESTS
            || status == StatusCode::SERVICE_UNAVAILABLE
            || body_looks_like_cf)
    {
        return Some(format!(
            "Cloudflare/WAF protection challenge detected (HTTP {}). Authorized scans should use an allowlisted network, owner-provided access, or server-side logs; bypass is not attempted.",
            status
        ));
    }

    let body_looks_like_waf = body_lower.contains("access denied")
        || body_lower.contains("request blocked")
        || body_lower.contains("security check")
        || body_lower.contains("captcha");

    if (status == StatusCode::FORBIDDEN
        || status == StatusCode::TOO_MANY_REQUESTS
        || status == StatusCode::SERVICE_UNAVAILABLE)
        && body_looks_like_waf
    {
        return Some(format!(
            "WAF/anti-bot protection challenge detected (HTTP {}). Page content could not be crawled in this authorized scan context.",
            status
        ));
    }

    None
}

pub(super) fn header_value(headers: &HeaderMap, name: &str) -> String {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ExtractedLink, LinkType};

    #[test]
    fn retag_render_only_links_marks_new_urls() {
        let static_links = vec![ExtractedLink {
            href: "https://static.example/a".into(),
            resolved_url: Some("https://static.example/a".into()),
            link_type: LinkType::External,
            source_tag: "a".into(),
            visible: true,
            source_file: String::new(),
            line_hint: None,
        }];
        let mut rendered = vec![
            ExtractedLink {
                href: "https://static.example/a".into(),
                resolved_url: Some("https://static.example/a".into()),
                link_type: LinkType::External,
                source_tag: "a".into(),
                visible: true,
                source_file: String::new(),
                line_hint: None,
            },
            ExtractedLink {
                href: "https://render-only.bad.example/drop".into(),
                resolved_url: Some("https://render-only.bad.example/drop".into()),
                link_type: LinkType::External,
                source_tag: "a".into(),
                visible: true,
                source_file: String::new(),
                line_hint: None,
            },
            ExtractedLink {
                href: "https://obf.bad.example/x".into(),
                resolved_url: Some("https://obf.bad.example/x".into()),
                link_type: LinkType::External,
                source_tag: "js-obfuscated".into(),
                visible: false,
                source_file: String::new(),
                line_hint: None,
            },
        ];

        retag_render_only_links(&mut rendered, &static_links);

        assert_eq!(rendered[0].source_tag, "a");
        assert_eq!(rendered[1].source_tag, "js-rendered");
        assert_eq!(rendered[2].source_tag, "js-obfuscated");
    }

    #[test]
    fn retag_render_only_links_noop_when_static_covers_all() {
        let links = vec![ExtractedLink {
            href: "https://same.example/".into(),
            resolved_url: Some("https://same.example/".into()),
            link_type: LinkType::External,
            source_tag: "a".into(),
            visible: true,
            source_file: String::new(),
            line_hint: None,
        }];
        let mut rendered = links.clone();
        retag_render_only_links(&mut rendered, &links);
        assert_eq!(rendered[0].source_tag, "a");
    }
}
