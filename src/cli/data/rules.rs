//! Custom rules, allowlist, and enterprise source CLI commands.
use crate::allowlist::{self, Allowlist};
use crate::detector::blacklist::BlacklistStore;
use crate::enterprise_source;

use super::super::{AllowCommand, CustomCommand, EnterpriseCommand, Lang};

pub(super) fn run_custom_command(command: CustomCommand, lang: Lang) -> anyhow::Result<()> {
    let mut store = BlacklistStore::load_local().unwrap_or_default();
    match command {
        CustomCommand::Add(args) => {
            let inserted = store.upsert_custom_entry(
                args.domain.clone(),
                args.threat_type,
                args.severity,
                args.description,
                args.confidence,
            );
            store.save_local()?;
            println!(
                "\x1b[1;32m[OK]\x1b[0m {}: {}",
                if inserted {
                    lang.t(
                        "\u{4eba}\u{5de5}\u{89c4}\u{5219}\u{5df2}\u{6dfb}\u{52a0}",
                        "Custom rule added",
                    )
                } else {
                    lang.t(
                        "\u{4eba}\u{5de5}\u{89c4}\u{5219}\u{5df2}\u{66f4}\u{65b0}",
                        "Custom rule updated",
                    )
                },
                BlacklistStore::data_file().display()
            );
            println!("  Indicator: {}", args.domain);
            println!("  Schema: {}", BlacklistStore::package_schema());
        }
        CustomCommand::Remove { domain } => {
            if store.remove_custom_entry(&domain) {
                store.save_local()?;
                println!(
                    "\x1b[1;32m[OK]\x1b[0m {}: {}",
                    lang.t(
                        "\u{4eba}\u{5de5}\u{89c4}\u{5219}\u{5df2}\u{5220}\u{9664}状态",
                        "Custom Rule Removed Status"
                    ),
                    domain
                );
            } else {
                println!(
                    "\x1b[1;33m[WARN]\x1b[0m {}: {}",
                    lang.t(
                        "\u{672a}\u{627e}\u{5230}\u{4eba}\u{5de5}\u{89c4}\u{5219}状态",
                        "Custom Rule Not Found Status"
                    ),
                    domain
                );
            }
        }
        CustomCommand::List => {
            let custom_entries = store.custom_entries();
            println!(
                "{}: {}",
                lang.t("\u{89c4}\u{5219}\u{5e93}\u{6587}\u{4ef6}", "Package"),
                BlacklistStore::data_file().display()
            );
            if custom_entries.is_empty() {
                println!("  (none)");
            } else {
                for entry in custom_entries {
                    println!(
                        "  - {} [{} / {} / {} / confidence {:.2}] {}",
                        entry.domain,
                        entry.indicator_type,
                        entry.threat_type,
                        entry.severity,
                        entry.confidence,
                        entry.description
                    );
                }
            }
        }
    }
    Ok(())
}

pub(super) fn run_allow_command(command: AllowCommand, lang: Lang) -> anyhow::Result<()> {
    match command {
        AllowCommand::Add(args) => {
            let path = args.file.unwrap_or_else(allowlist::default_allowlist_path);
            let mut allowlist = Allowlist::load(&path)?;
            let expires_at = args
                .expires
                .as_deref()
                .map(chrono::DateTime::parse_from_rfc3339)
                .transpose()?
                .map(|dt| dt.with_timezone(&chrono::Utc));
            allowlist.add_or_update_with(
                &args.indicator,
                &args.mode,
                &args.reason,
                &args.owner,
                expires_at,
            );
            allowlist.save(&path)?;
            println!(
                "\x1b[1;32m[OK]\x1b[0m {}: {}",
                lang.t(
                    "\u{767d}\u{540d}\u{5355}\u{6761}\u{76ee}\u{5df2}\u{4fdd}\u{5b58}状态",
                    "Allowlist Entry Saved Status"
                ),
                path
            );
            println!("  Indicator: {}", args.indicator);
            println!("  Mode: {}", args.mode);
            if !args.owner.is_empty() {
                println!("  Owner: {}", args.owner);
            }
            println!("  Reason: {}", args.reason);
        }
        AllowCommand::Remove { indicator, file } => {
            let path = file.unwrap_or_else(allowlist::default_allowlist_path);
            let mut allowlist = Allowlist::load(&path)?;
            if allowlist.remove(&indicator) {
                allowlist.save(&path)?;
                println!(
                    "\x1b[1;32m[OK]\x1b[0m {}: {}",
                    lang.t(
                        "\u{767d}\u{540d}\u{5355}\u{6761}\u{76ee}\u{5df2}\u{5220}\u{9664}状态",
                        "Allowlist Entry Removed Status"
                    ),
                    indicator
                );
            } else {
                println!(
                    "\x1b[1;33m[WARN]\x1b[0m {}: {}",
                    lang.t(
                        "\u{672a}\u{627e}\u{5230}\u{767d}\u{540d}\u{5355}\u{6761}\u{76ee}状态",
                        "Allowlist Entry Not Found Status"
                    ),
                    indicator
                );
            }
        }
        AllowCommand::List { file } => {
            let path = file.unwrap_or_else(allowlist::default_allowlist_path);
            let allowlist = Allowlist::load(&path)?;
            println!(
                "{}: {}",
                lang.t("\u{767d}\u{540d}\u{5355}\u{6587}\u{4ef6}", "Allowlist"),
                path
            );
            if allowlist.entries().is_empty() {
                println!("  (none)");
            } else {
                for entry in allowlist.entries() {
                    println!(
                        "  - {} [{} / {}] {}{}{}",
                        entry.value,
                        entry.indicator_type,
                        entry.mode,
                        entry.reason,
                        if entry.owner.is_empty() {
                            ""
                        } else {
                            " / owner: "
                        },
                        entry.owner
                    );
                }
            }
        }
    }

    Ok(())
}

pub(super) fn run_enterprise_command(command: EnterpriseCommand, lang: Lang) -> anyhow::Result<()> {
    match command {
        EnterpriseCommand::Update { config } => {
            let rt = tokio::runtime::Runtime::new()?;
            let fetched = rt.block_on(enterprise_source::fetch_enterprise_entries(&config))?;
            let mut store = BlacklistStore::load_local().unwrap_or_default();
            let mut total = 0usize;
            for (source_name, entries) in fetched {
                let count = store.replace_enterprise_source_entries(&source_name, entries);
                total += count;
                println!(
                    "\x1b[1;32m[OK]\x1b[0m {}: {} ({})",
                    lang.t(
                        "\u{4f01}\u{4e1a}\u{6e90}\u{5df2}\u{5bfc}\u{5165}状态",
                        "Enterprise Source Imported Status"
                    ),
                    source_name,
                    count
                );
            }
            store.save_local()?;
            println!(
                "\x1b[1;32m[OK]\x1b[0m {}: {}",
                lang.t(
                    "\u{4f01}\u{4e1a}\u{60c5}\u{62a5}\u{603b}\u{6761}\u{76ee}",
                    "Enterprise Intelligence Entries Count"
                ),
                total
            );
        }
    }
    Ok(())
}
