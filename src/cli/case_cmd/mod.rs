//! CLI `case` subcommands: history, inventory, compare, triage.
mod helpers;
mod lifecycle;
mod query;

use super::{CaseArgs, CaseCommand, Lang};
use crate::case_store::CaseStore;

pub fn run_case_command(args: CaseArgs, lang: Lang) -> anyhow::Result<()> {
    let store = CaseStore::open_default()?;
    match args.command {
        CaseCommand::Triage {
            id,
            fingerprint,
            status,
            note,
        } => lifecycle::triage(&store, lang, id, fingerprint, status, note),
        CaseCommand::BulkTriage {
            id,
            status,
            note,
            only_status,
            contains,
            hidden_only,
            injection_only,
            source_tag,
            min_severity,
            from_file,
            fingerprints,
        } => lifecycle::bulk_triage(
            &store,
            lang,
            id,
            status,
            note,
            only_status,
            contains,
            hidden_only,
            injection_only,
            source_tag,
            min_severity,
            from_file,
            fingerprints,
        ),
        CaseCommand::Status => lifecycle::status(&store, lang),
        CaseCommand::List { limit, monitor_only } => lifecycle::list(&store, lang, limit, monitor_only),
        CaseCommand::Findings {
            id,
            format,
            only_status,
            contains,
            hidden_only,
            injection_only,
            source_tag,
            min_severity,
            limit,
            timeline,
            timeline_limit,
        } => query::findings(
            &store,
            lang,
            id,
            format,
            only_status,
            contains,
            hidden_only,
            injection_only,
            source_tag,
            min_severity,
            limit,
            timeline,
            timeline_limit,
        ),
        CaseCommand::Evidence {
            id,
            fingerprint,
            contains,
            format,
            limit,
            hidden_only,
            injection_only,
            source_tag,
        } => query::evidence(
            &store,
            lang,
            id,
            fingerprint,
            contains,
            format,
            limit,
            hidden_only,
            injection_only,
            source_tag,
        ),
        CaseCommand::Iocs {
            id,
            format,
            only_status,
            contains,
            hidden_only,
            injection_only,
            source_tag,
            min_severity,
            output,
        } => query::iocs(
            &store,
            lang,
            id,
            format,
            only_status,
            contains,
            hidden_only,
            injection_only,
            source_tag,
            min_severity,
            output,
        ),
        CaseCommand::Show { id } => query::show(&store, lang, id),
        CaseCommand::Inventory {
            id,
            format,
            limit,
            suspicious_only,
        } => lifecycle::inventory(&store, lang, id, format, limit, suspicious_only),
        CaseCommand::Note { id, note } => lifecycle::note(&store, lang, id, note),
        CaseCommand::Export { id, output } => lifecycle::export(&store, lang, id, output),
        CaseCommand::ExportPack { id, output } => {
            lifecycle::export_pack(&store, lang, id, output)
        }
        CaseCommand::ImportPack { path } => lifecycle::import_pack(&store, lang, path),
        CaseCommand::Delete { id } => lifecycle::delete(&store, lang, id),
        CaseCommand::Compare {
            left,
            right,
            format,
        } => lifecycle::compare(&store, lang, left, right, format),
    }
}
