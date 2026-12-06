//! Threat package lifecycle: update/status/export/import/verify/cleanup + startup auto-update.
use crate::detector::blacklist::{source_health_warning, BlacklistStore};

use super::super::Lang;
use super::helpers::{format_local_time, indicator_type_display_name, source_display_list, source_display_name};

pub(super) fn run_data_update(lang: Lang) -> anyhow::Result<()> {
    super::super::print_banner(lang);
    println!(
        "\x1b[1;36m[INFO]\x1b[0m {}\n",
        lang.t("\u{6b63}\u{5728}\u{66f4}\u{65b0}\u{5185}\u{7f6e}\u{5a01}\u{80c1}\u{60c5}\u{62a5}\u{6e90}状态...", "Updating Built-In Threat Sources Status...")
    );

    let rt = tokio::runtime::Runtime::new()?;
    let result = rt.block_on(async {
        let mut store = BlacklistStore::load_local().unwrap_or_default();
        store.update_from_remote().await
    })?;

    println!(
        "\x1b[1;32m[OK]\x1b[0m {}",
        lang.t("\u{66f4}\u{65b0}\u{5b8c}\u{6210}状态", "Update Complete Status")
    );
    println!(
        "  {}: {}",
        lang.t("\u{89e3}\u{6790}\u{6761}\u{76ee}", "Parsed Entries Count"),
        result.success
    );
    println!(
        "  {}: {}",
        lang.t(
            "\u{5df2}\u{66f4}\u{65b0}\u{6570}\u{636e}\u{6e90}",
            "Updated Sources Count"
        ),
        source_display_list(&result.sources_updated, lang)
    );
    if !result.errors.is_empty() {
        println!(
            "\n\x1b[1;33m[WARN]\x1b[0m {}",
            lang.t(
                "\u{90e8}\u{5206}\u{6570}\u{636e}\u{6e90}\u{66f4}\u{65b0}\u{5931}\u{8d25}\u{ff1a}状态",
                "Some Sources Failed Status:"
            )
        );
        for err in &result.errors {
            println!("  - {}", err);
        }
    }

    println!();
    run_data_status(lang)
}

pub fn startup_auto_update(lang: Lang) -> anyhow::Result<()> {
    // Enterprise: skip network refresh when local package is within TTL.
    if crate::resource::auto_update_blocked_by_env() {
        println!(
            "\x1b[1;36m[INFO]\x1b[0m {}",
            lang.t(
                "已跳过 .bltip 自动更新（BLACKLINK_NO_AUTO_UPDATE）",
                "Skipped .bltip auto-update (BLACKLINK_NO_AUTO_UPDATE)"
            )
        );
        println!();
        return Ok(());
    }
    let local = BlacklistStore::load_local().unwrap_or_default();
    let st = local.status();
    if crate::resource::threat_package_is_fresh(st.age_hours) && st.total_entries > 0 {
        println!(
            "\x1b[1;36m[INFO]\x1b[0m {} ({} {}, {} {})",
            lang.t(
                "本地 .bltip 仍在有效期内状态，跳过启动自动更新",
                "Local .bltip Still Within TTL Status; Skipping Startup Auto-Update"
            ),
            st.age_hours,
            lang.t("小时", "hours"),
            st.total_entries,
            lang.t("条", "entries")
        );
        println!();
        return Ok(());
    }

    println!(
        "\x1b[1;36m[INFO]\x1b[0m {}",
        lang.t(
            "\u{7a0b}\u{5e8f}\u{542f}\u{52a8}\u{540e}\u{6b63}\u{5728}\u{81ea}\u{52a8}\u{66f4}\u{65b0} .bltip \u{89c4}\u{5219}\u{5e93}状态...",
            "Auto-Updating .bltip Threat Package After Startup Status..."
        )
    );
    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => {
            println!(
                "\x1b[1;33m[WARN]\x1b[0m {}: {}",
                lang.t(
                    "\u{81ea}\u{52a8}\u{66f4}\u{65b0}\u{8fd0}\u{884c}\u{65f6}\u{521b}\u{5efa}\u{5931}\u{8d25}\u{72b6}\u{6001}\u{ff0c}\u{5c06}\u{7ee7}\u{7eed}\u{4f7f}\u{7528}\u{73b0}\u{6709}\u{89c4}\u{5219}",
                    "Failed To Create Auto-Update Runtime Status; Continuing With Existing Rules"
                ),
                e
            );
            return Ok(());
        }
    };
    match rt.block_on(async {
        let mut store = BlacklistStore::load_local().unwrap_or_default();
        store.update_from_remote().await
    }) {
        Ok(result) => {
            println!(
                "\x1b[1;32m[OK]\x1b[0m {} {} {}",
                lang.t(
                    "\u{81ea}\u{52a8}\u{89c4}\u{5219}\u{5e93}\u{66f4}\u{65b0}\u{5b8c}\u{6210}\u{72b6}\u{6001}\u{ff0c}\u{89e3}\u{6790}",
                    "Auto Threat Package Update Complete Status With"
                ),
                result.success,
                lang.t("\u{6761}", "parsed entries")
            );
            if !result.errors.is_empty() {
                println!(
                    "\x1b[1;33m[WARN]\x1b[0m {}",
                    lang.t(
                        "\u{90e8}\u{5206}\u{6570}\u{636e}\u{6e90}\u{81ea}\u{52a8}\u{66f4}\u{65b0}\u{5931}\u{8d25}\u{72b6}\u{6001}\u{ff0c}\u{5df2}\u{4fdd}\u{7559}\u{65e7}\u{6761}\u{76ee}\u{ff1a}",
                        "Some Sources Failed During Auto Update Status; Previous Entries Were Kept:"
                    )
                );
                for err in result.errors {
                    println!("  - {}", err);
                }
            }
        }
        Err(e) => {
            println!(
                "\x1b[1;33m[WARN]\x1b[0m {}: {}. {}",
                lang.t("\u{81ea}\u{52a8}\u{8054}\u{7f51}\u{66f4}\u{65b0}\u{5931}\u{8d25}状态", "Automatic Online Update Failed Status"),
                e,
                lang.t("\u{5c06}\u{7ee7}\u{7eed}\u{4f7f}\u{7528}\u{73b0}\u{6709}\u{672c}\u{5730}\u{89c4}\u{5219}\u{6216}\u{5185}\u{7f6e}\u{79cd}\u{5b50}\u{89c4}\u{5219}\u{3002}状态", "Continuing With Existing Local Rules Or Built-In Seed Rules Status.")
            );
        }
    }
    println!();
    Ok(())
}

pub(super) fn run_data_status(lang: Lang) -> anyhow::Result<()> {
    let store = BlacklistStore::load_local().unwrap_or_default();
    let status = store.status();

    println!(
        "{}",
        lang.t(
            "\u{89c4}\u{5219}\u{5e93}\u{72b6}\u{6001}",
            "Threat Package Status"
        )
    );
    println!("----------------------------------------");
    println!(
        "  {}:       {}",
        lang.t("\u{6761}\u{76ee}", "Entries"),
        status.total_entries
    );
    println!(
        "  {}:       {}",
        lang.t("\u{6570}\u{636e}\u{6e90}", "Sources"),
        status.sources
    );
    println!(
        "  {}:  {}",
        lang.t("\u{6700}\u{540e}\u{66f4}\u{65b0}", "Last Updated Label"),
        format_local_time(status.last_updated, true)
    );
    println!(
        "  {}:           {} {}",
        lang.t("\u{6570}\u{636e}\u{5e74}\u{9f84}", "Age"),
        status.age_hours,
        lang.t("\u{5c0f}\u{65f6}", "hours")
    );
    println!(
        "  {}:         {}",
        lang.t("\u{72b6}\u{6001}", "State"),
        if status.is_stale {
            lang.t(
                "\u{5df2}\u{8fc7}\u{671f}\u{ff0c}\u{5efa}\u{8bae}\u{66f4}\u{65b0}",
                "stale, update recommended",
            )
        } else {
            lang.t("\u{6b63}\u{5e38}", "healthy")
        }
    );
    println!(
        "  {}:  {}",
        lang.t("\u{89c4}\u{5219}\u{5e93}\u{6587}\u{4ef6}", "Package File Label"),
        status.data_file.display()
    );
    println!("  Schema:        {}", status.package_schema);
    println!(
        "  {}: {}",
        lang.t("完整性哈希", "Payload SHA256 Label"),
        status.payload_sha256.as_deref().unwrap_or("-")
    );
    println!(
        "  {}: {}",
        lang.t("签名", "Signature"),
        if status.signature_present {
            status.signature_alg.as_deref().unwrap_or("present")
        } else {
            lang.t("未签名", "unsigned")
        }
    );

    let type_counts = store.indicator_type_counts();
    if !type_counts.is_empty() {
        let summary = type_counts
            .iter()
            .map(|(kind, count)| format!("{} {}", indicator_type_display_name(kind, lang), count))
            .collect::<Vec<_>>()
            .join(", ");
        println!(
            "  {}:     {}",
            lang.t("\u{89c4}\u{5219}\u{7c7b}\u{578b}", "Indicator Types Label"),
            summary
        );
    }

    if !store.sources.is_empty() {
        println!("\n{}", lang.t("\u{6570}\u{636e}\u{6e90}", "Sources"));
        for source in &store.sources {
            let change = source
                .previous_entry_count
                .map(|previous| source.entry_count as isize - previous as isize)
                .map(|delta| format!(", delta {:+}", delta))
                .unwrap_or_default();
            let failures = if source.consecutive_failures > 0 {
                format!(", failures {}", source.consecutive_failures)
            } else {
                String::new()
            };
            println!(
                "  - {} ({} {}, updated {}{}{})",
                source_display_name(&source.name, lang),
                source.entry_count,
                lang.t("\u{6761}", "entries"),
                format_local_time(source.updated_at, false),
                change,
                failures
            );
            if let Some(error) = &source.last_error {
                println!("    last error: {}", error);
            }
            if let Some(warning) = source_health_warning(source) {
                println!(
                    "    {}: {}",
                    lang.t("\u{5065}\u{5eb7}\u{544a}\u{8b66}", "health warning"),
                    warning
                );
            }
        }
    }

    let warnings = store.source_health_warnings();
    if !warnings.is_empty() {
        println!(
            "\n\x1b[1;33m[WARN]\x1b[0m {}",
            lang.t(
                "\u{68c0}\u{6d4b}\u{5230}\u{6570}\u{636e}\u{6e90}\u{5065}\u{5eb7}\u{98ce}\u{9669}状态",
                "Source Health Risks Detected Status"
            )
        );
        for warning in warnings {
            println!("  - {}", warning);
        }
    }
    Ok(())
}

pub(super) fn run_data_export(output: &str, signing_key: Option<&str>, lang: Lang) -> anyhow::Result<()> {
    use crate::detector::package_sign::resolve_signing_key;

    let store = BlacklistStore::load_local()?;
    let key = resolve_signing_key(signing_key)?;
    store.export_to_file_with_options(output, key.as_deref())?;
    println!(
        "\x1b[1;32m[OK]\x1b[0m {}: {}",
        lang.t(".bltip 规则库已导出", ".bltip package exported"),
        output
    );
    println!("  {}: {}", lang.t("条目", "Entries"), store.entries.len());
    println!(
        "  {}: {}",
        lang.t("签名", "Signature"),
        if key.is_some() {
            lang.t("已附加 HMAC-SHA256状态", "HMAC-SHA256 Attached Status")
        } else {
            lang.t("未签名", "unsigned")
        }
    );
    println!("  blacklink-scanner data import {}", output);
    Ok(())
}

pub(super) fn run_data_import(
    file: &str,
    signing_key: Option<&str>,
    require_signature: bool,
    lang: Lang,
) -> anyhow::Result<()> {
    use crate::detector::package_sign::{resolve_signing_key, PackageVerifyOptions};

    let key = resolve_signing_key(signing_key)?;
    let options = PackageVerifyOptions {
        signing_key: key,
        require_signature,
    };
    let verified = BlacklistStore::import_from_file_with_options(file, &options)?;
    let imported_count = verified.store.entries.len();
    let mut local = BlacklistStore::load_local().unwrap_or_default();
    let before = local.entries.len();
    local.merge(verified.store);
    local.save_local()?;
    let after = local.entries.len();
    println!(
        "\x1b[1;32m[OK]\x1b[0m {}",
        lang.t(".bltip 规则库已导入", ".bltip package imported")
    );
    println!(
        "  {}: {}",
        lang.t("导入包条目", "Imported Package Entries Count"),
        imported_count
    );
    println!(
        "  {}: {}",
        lang.t("导入前本地条目", "Local Entries Before Count"),
        before
    );
    println!(
        "  {}: {}",
        lang.t("导入后本地条目", "Local Entries After Count"),
        after
    );
    println!(
        "  {}: {}",
        lang.t("完整性", "Integrity"),
        if verified.report.payload_hash_ok {
            "payload_sha256 OK"
        } else {
            "payload_sha256 FAIL"
        }
    );
    if verified.report.signature_present {
        let sig = match verified.report.signature_valid {
            Some(true) => lang.t("签名有效", "signature valid"),
            Some(false) => lang.t("签名无效", "signature invalid"),
            None => lang.t("签名未校验", "signature not checked"),
        };
        println!("  {}: {}", lang.t("签名", "Signature"), sig);
    }
    Ok(())
}

pub(super) fn run_data_verify(
    file: Option<&str>,
    signing_key: Option<&str>,
    require_signature: bool,
    lang: Lang,
) -> anyhow::Result<()> {
    use crate::detector::package_sign::{resolve_signing_key, PackageVerifyOptions};

    let path = match file {
        Some(p) => p.to_string(),
        None => BlacklistStore::data_file().to_string_lossy().to_string(),
    };
    let key = resolve_signing_key(signing_key)?;
    let options = PackageVerifyOptions {
        signing_key: key,
        require_signature,
    };
    let report = BlacklistStore::verify_package_file(&path, &options)?;
    let ok_label = if report.overall_ok {
        "\x1b[1;32m[OK]\x1b[0m"
    } else {
        "\x1b[1;31m[FAIL]\x1b[0m"
    };
    println!(
        "{} {}",
        ok_label,
        lang.t("威胁包校验结果", "Threat Package Verification Heading")
    );
    println!("----------------------------------------");
    println!("  {}: {}", lang.t("文件", "File"), report.path);
    println!("  package_id: {}", report.package_id);
    println!("  schema: {}", report.schema);
    println!(
        "  payload_sha256: {}",
        report.payload_sha256.as_deref().unwrap_or("-")
    );
    println!(
        "  {}: {}",
        lang.t("哈希", "Hash"),
        if report.payload_hash_ok { "OK" } else { "FAIL" }
    );
    println!(
        "  {}: {}",
        lang.t("签名存在状态", "Signature Present Status"),
        report.signature_present
    );
    if let Some(alg) = &report.signature_alg {
        println!("  signature_alg: {}", alg);
    }
    if let Some(v) = report.signature_valid {
        println!(
            "  {}: {}",
            lang.t("签名校验状态", "Signature Valid Status"),
            if v { "OK" } else { "FAIL" }
        );
    }
    for note in &report.notes {
        println!("  - {}", note);
    }
    if !report.overall_ok {
        anyhow::bail!(lang.t("威胁包校验失败", "threat package verification failed"));
    }
    Ok(())
}

pub(super) fn run_data_cleanup(lang: Lang) -> anyhow::Result<()> {
    let mut store = BlacklistStore::load_local()?;
    let removed = store.cleanup_expired();
    store.save_local()?;
    println!(
        "\x1b[1;32m[OK]\x1b[0m {}",
        lang.t("\u{6e05}\u{7406}\u{5b8c}\u{6210}状态", "Cleanup Complete Status")
    );
    println!(
        "  {}: {}",
        lang.t(
            "\u{79fb}\u{9664}\u{8fc7}\u{671f}\u{6761}\u{76ee}",
            "Removed Expired Entries Count"
        ),
        removed
    );
    println!(
        "  {}: {}",
        lang.t("\u{5269}\u{4f59}\u{6761}\u{76ee}", "Remaining Entries Count"),
        store.entries.len()
    );
    Ok(())
}
