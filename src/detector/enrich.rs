//! Finding enrichment, scoring context, and verification projection helpers.
use url::Url;

use super::MatchOutcome;
use super::RedirectTrace;
use crate::allowlist::AllowEntry;
use crate::model::*;

pub(super) fn enrich_detection(
    result: &mut DetectionResult,
    url: &str,
    source_tag: &str,
    link: &ExtractedLink,
) {
    let mut score: u8 = match result.severity {
        Severity::Critical => 92,
        Severity::High => 80,
        Severity::Medium => 62,
        Severity::Low => 38,
    };

    let mut explanations = Vec::new();
    explanations.push(format!("Matched rule: {}", result.matched_rule));
    explanations.push(format!("Evidence source: {}", source_tag));

    let matched_rule_lower = result.matched_rule.to_ascii_lowercase();
    if matched_rule_lower.contains("exact url") {
        score += 8;
        explanations.push("Exact URL matched threat intelligence.".to_string());
    } else if matched_rule_lower.contains("exact domain") {
        score += 6;
        explanations.push("Domain matched threat intelligence.".to_string());
    } else if matched_rule_lower.contains("dns resolved to non-public address") {
        score = score.saturating_sub(6);
        explanations.push(
            "DNS resolved to a non-public or reserved address; analyst validation is recommended."
                .to_string(),
        );
    } else if matched_rule_lower.contains("resolved ip") || matched_rule_lower.contains("exact ip")
    {
        score += 8;
        explanations.push("Resolved IP matched threat intelligence.".to_string());
    } else if matched_rule_lower.contains("cidr") {
        score += 5;
        explanations.push("Resolved IP fell inside a malicious or abusive CIDR range.".to_string());
    } else if matched_rule_lower.contains("suspicious") || matched_rule_lower.contains("keyword") {
        score = score.saturating_sub(8);
        explanations.push("Heuristic signal; analyst validation is recommended.".to_string());
    } else if matched_rule_lower.contains("heavy percent encoding")
        || matched_rule_lower.contains("encoded content")
    {
        score = score.saturating_sub(12);
        explanations.push(
            "Obfuscation heuristic; decoded content context was required before raising this finding."
                .to_string(),
        );
    }

    if source_tag == "external-redirect" {
        score += 7;
        explanations.push(
            "The malicious indicator was reached through an external redirect chain.".to_string(),
        );
    }
    if source_tag == "redirect-param" {
        score += 5;
        explanations
            .push("The malicious indicator was embedded in a redirect parameter.".to_string());
    }
    if !link.visible {
        score += hidden_source_score(source_tag);
        explanations
            .push("The link was extracted from non-visible or script/style context.".to_string());
    }
    if matches!(
        source_tag,
        "comment-page"
            | "comment-injection"
            | "server-injection"
            | "srcdoc"
            | "json-embedded"
            | "sw-worker"
            | "template-injection"
            | "cms-injection"
            | "html-template"
            | "noscript"
    ) {
        score += 8;
        explanations.push(
            "The indicator was found in an uncommon hidden container used for link concealment."
                .to_string(),
        );
    } else if matches!(
        source_tag,
        "event-handler" | "js-bundle" | "js-obfuscated" | "js-rendered"
    ) {
        score += if source_tag == "js-obfuscated" || source_tag == "js-rendered" {
            6
        } else {
            3
        };
        explanations.push(if source_tag == "js-obfuscated" {
            "The indicator was recovered from obfuscated client-side JavaScript.".to_string()
        } else if source_tag == "js-rendered" {
            "The indicator only appeared after headless DOM render (not in static HTML)."
                .to_string()
        } else {
            "The indicator was discovered through client-side JavaScript analysis.".to_string()
        });
    } else if source_tag == "form-get" {
        score += 2;
        explanations
            .push("The indicator appeared in a browser-composed GET form destination.".to_string());
    }
    if is_low_value_resource_context(source_tag) || is_probable_static_asset_url(url) {
        score = score.saturating_sub(10);
        explanations.push(
            "Resource-link context lowered confidence; static assets are noisy on real sites."
                .to_string(),
        );
    }
    if result
        .explanations
        .iter()
        .any(|item| item.to_ascii_lowercase().contains("graylist"))
    {
        score = score.saturating_sub(12);
        explanations.push(
            "Enterprise graylist lowered the confidence score but did not suppress the finding."
                .to_string(),
        );
    }

    result.confidence_score = score.min(100);
    merge_unique(&mut result.explanations, &explanations);
    merge_unique(
        &mut result.recommended_blocks,
        &recommended_blocks(url, &result.domain),
    );
}

pub(super) fn hidden_source_score(source_tag: &str) -> u8 {
    match source_tag {
        "comment-injection" | "server-injection" | "data-html" | "cms-injection"
        | "template-injection" | "html-template" | "sw-worker" | "noscript" => 10,
        "comment-page" | "srcdoc" | "js-obfuscated" | "js-rendered" | "percent-encoded"
        | "svg-xlink" => 8,
        "value-url" | "event-handler" | "js-bundle" => 5,
        _ => 4,
    }
}

pub(super) fn is_low_value_resource_context(source_tag: &str) -> bool {
    matches!(
        source_tag,
        "link-resource"
            | "img"
            | "source"
            | "video"
            | "audio"
            | "track"
            | "css"
            | "css-import"
            | "inline-style"
    )
}

pub(super) fn is_probable_static_asset_url(raw: &str) -> bool {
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
        "jpg"
            | "jpeg"
            | "png"
            | "gif"
            | "webp"
            | "svg"
            | "ico"
            | "css"
            | "js"
            | "mjs"
            | "map"
            | "woff"
            | "woff2"
            | "ttf"
            | "otf"
            | "eot"
            | "mp4"
            | "webm"
            | "mp3"
            | "wav"
            | "vtt"
            | "srt"
            | "pdf"
            | "zip"
            | "rar"
            | "7z"
            | "tar"
            | "gz"
    )
}

pub(super) fn recommended_blocks(url: &str, domain: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    if !domain.is_empty() {
        blocks.push(format!("domain:{}", domain));
    }

    if let Ok(parsed) = Url::parse(url) {
        if let Some(host) = parsed.host_str() {
            blocks.push(format!("host:{}", host.to_ascii_lowercase()));
        }
        blocks.push(format!("url:{}", parsed));
    }

    blocks.sort();
    blocks.dedup();
    blocks
}

pub(super) fn merge_unique(target: &mut Vec<String>, source: &[String]) {
    for item in source {
        if !target.contains(item) {
            target.push(item.clone());
        }
    }
}

pub(super) fn apply_graylist_context(result: &mut DetectionResult, entry: &AllowEntry) {
    result.explanations.push(format!(
        "Matched enterprise graylist entry: {} ({})",
        entry.value, entry.reason
    ));
    if result.confidence_score > 0 {
        result.confidence_score = result.confidence_score.saturating_sub(12);
    }
}

pub(super) fn verification_from_outcome(
    url: &str,
    outcome: &MatchOutcome,
) -> Option<LinkVerification> {
    if outcome.resolved_ips.is_empty()
        && outcome.network_owner.is_none()
        && outcome.cdn_provider.is_none()
    {
        return None;
    }

    Some(LinkVerification {
        final_url: Some(url.to_string()),
        resolved_ips: outcome
            .resolved_ips
            .iter()
            .map(ToString::to_string)
            .collect(),
        network_owner: outcome.network_owner.clone(),
        cdn_provider: outcome.cdn_provider.clone(),
        ..Default::default()
    })
}

pub(super) fn verification_from_trace(trace: &RedirectTrace) -> LinkVerification {
    LinkVerification {
        http_status: trace.status,
        final_url: Some(trace.final_url.clone()),
        redirect_chain: trace.chain.clone(),
        content_type: trace.content_type.clone(),
        title: trace.title.clone(),
        resolved_ips: trace.resolved_ips.iter().map(ToString::to_string).collect(),
        network_owner: trace.network_owner.clone(),
        cdn_provider: trace.cdn_provider.clone(),
        tls_subject: trace.tls_subject.clone(),
        tls_issuer: trace.tls_issuer.clone(),
        tls_not_before: trace.tls_not_before.clone(),
        tls_not_after: trace.tls_not_after.clone(),
        tls_is_expired: trace.tls_is_expired,
        tls_is_self_signed: trace.tls_is_self_signed,
        tls_san: trace.tls_san.clone(),
    }
}
