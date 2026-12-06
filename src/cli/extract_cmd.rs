//! Offline extract CLI (parity with GUI offline fixture workflows).
//! Library extractors only — no network.

use std::path::Path;

use super::{ExtractArgs, Lang};
use crate::crawler::parser::{extract_links, extract_links_from_javascript};
use crate::model::LinkType;

pub fn run_extract(args: ExtractArgs, lang: Lang) -> anyhow::Result<()> {
    let path = Path::new(&args.path);
    if !path.exists() {
        anyhow::bail!(lang.t("文件不存在", "file not found",).to_string() + ": " + &args.path);
    }
    let mut content = std::fs::read_to_string(path)?;
    // Align offline extract with spider body cap (enterprise anti-runaway).
    if content.len() > crate::resource::MAX_EXTRACT_INPUT_BYTES {
        content.truncate(crate::resource::MAX_EXTRACT_INPUT_BYTES);
        // Avoid splitting a UTF-8 codepoint on the hard cut.
        while !content.is_char_boundary(content.len()) {
            content.pop();
        }
        eprintln!(
            "note: extract input truncated to {} bytes (resource policy)",
            crate::resource::MAX_EXTRACT_INPUT_BYTES
        );
    }
    let lower = args.path.to_ascii_lowercase();
    let mut links = if lower.ends_with(".js") || lower.ends_with(".mjs") {
        extract_links_from_javascript(&content, &args.base_url)
    } else {
        extract_links(&content, &args.base_url)
    };
    if !args.extract_pack.is_empty() {
        let applied = crate::crawler::parser::apply_extract_packs(
            &content,
            &args.base_url,
            &args.extract_pack,
            &mut links,
        )?;
        if !applied.is_empty() {
            eprintln!("extract-pack: {}", applied.join(" | "));
        }
    }
    if args.external_only {
        links.retain(|l| l.link_type == LinkType::External);
    }
    if let Some(tag) = args.source_tag.as_deref() {
        let q = tag.trim().to_ascii_lowercase();
        if !q.is_empty() {
            links.retain(|l| l.source_tag.to_ascii_lowercase().contains(&q));
        }
    }
    links.sort_by(|a, b| {
        a.resolved_url
            .cmp(&b.resolved_url)
            .then(a.source_tag.cmp(&b.source_tag))
    });
    links.dedup_by(|a, b| a.resolved_url == b.resolved_url && a.source_tag == b.source_tag);
    crate::resource::finalize_extracted_links(&mut links);
    // Drop large input capacity before formatting output (enterprise RSS).
    crate::resource::reclaim_string(&mut content);
    content.clear();

    if args.format.eq_ignore_ascii_case("json") {
        let rows: Vec<serde_json::Value> = links
            .iter()
            .map(|l| {
                serde_json::json!({
                    "href": l.href,
                    "resolved_url": l.resolved_url,
                    "link_type": format!("{:?}", l.link_type),
                    "source_tag": l.source_tag,
                    "visible": l.visible,
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&rows)?);
        return Ok(());
    }

    println!(
        "{}: {} | {}: {} | {}: {} | source_tag={:?} | extract_pack={}",
        lang.t("文件", "file"),
        args.path,
        lang.t("基数", "base"),
        args.base_url,
        lang.t("链接数", "links"),
        links.len(),
        args.source_tag,
        if args.extract_pack.is_empty() {
            "-".to_string()
        } else {
            args.extract_pack.join(",")
        }
    );
    for link in &links {
        let resolved = link.resolved_url.as_deref().unwrap_or("-");
        let vis = if link.visible {
            lang.t("可见", "visible")
        } else {
            lang.t("隐藏", "hidden")
        };
        println!(
            "[{}] [{}] {} | {} | {}",
            format!("{:?}", link.link_type),
            crate::labels::source_tag_name(&link.source_tag, matches!(lang, Lang::Zh)),
            vis,
            resolved,
            link.href
        );
    }
    Ok(())
}
