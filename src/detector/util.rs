//! Small shared helpers for detector URL/status parsing.
use reqwest::StatusCode;
use std::net::IpAddr;
use url::Url;

use super::matcher;

pub(super) fn host_and_ip(raw_url: &str) -> Option<(String, Option<IpAddr>)> {
    let url = Url::parse(raw_url).ok()?;
    let host = url.host_str()?.to_lowercase();
    let ip = host
        .parse::<IpAddr>()
        .ok()
        .or_else(|| matcher::parse_ip_literal(&host).map(|(ip, _)| IpAddr::V4(ip)));
    Some((host, ip))
}

pub(super) fn is_redirect_status(status: StatusCode) -> bool {
    matches!(
        status,
        StatusCode::MOVED_PERMANENTLY
            | StatusCode::FOUND
            | StatusCode::SEE_OTHER
            | StatusCode::TEMPORARY_REDIRECT
            | StatusCode::PERMANENT_REDIRECT
            | StatusCode::MULTIPLE_CHOICES
    )
}
