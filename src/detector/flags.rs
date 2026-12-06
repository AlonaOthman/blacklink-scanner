//! Gating helpers for hidden external links and private redirect targets.
use std::net::IpAddr;
use url::Url;

use crate::model::{ExtractedLink, LinkType};

use super::netinfo::non_public_dns_label;
use super::util::host_and_ip;

pub(super) fn should_flag_hidden_external_blacklink(link: &ExtractedLink, source_tag: &str) -> bool {
    if link.link_type != LinkType::External {
        return false;
    }
    if !link.visible {
        return true;
    }
    matches!(
        source_tag,
        "comment-page"
            | "comment-injection"
            | "server-injection"
            | "js-obfuscated"
            | "js-rendered"
            | "srcdoc"
            | "value-url"
            | "event-handler"
            | "js-bundle"
            | "javascript"
            | "css"
            | "css-import"
            | "inline-style"
            | "escaped-url"
            | "json-embedded"
            | "percent-encoded"
            | "data-html"
            | "noscript"
            | "svg-xlink"
            | "raw-url"
            | "cms-injection"
    )
}

pub(super) fn is_private_redirect_target(url: &Url) -> bool {
    let host = match url.host() {
        Some(url::Host::Ipv4(ip)) => {
            return non_public_dns_label(&IpAddr::V4(ip)).is_some();
        }
        Some(url::Host::Ipv6(ip)) => {
            return non_public_dns_label(&IpAddr::V6(ip)).is_some();
        }
        Some(url::Host::Domain(domain)) => domain.to_ascii_lowercase(),
        None => return false,
    };

    // Hostnames that clearly denote internal/local scopes without DNS.
    if host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host.ends_with(".intranet")
        || host.ends_with(".lan")
        || host.ends_with(".home")
        || host.ends_with(".corp")
    {
        return true;
    }

    // Decimal/obfuscated IPv4 literals used as hostnames.
    if let Some((_, Some(ip))) = host_and_ip(&url.to_string()) {
        return non_public_dns_label(&ip).is_some();
    }

    false
}
