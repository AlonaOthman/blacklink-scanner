//! CLI `data` subcommands: threat package ops, custom rules, allowlist, enterprise sources.
mod helpers;
mod heuristic_pack_cmd;
mod package;
mod rules;

use super::{DataArgs, DataCommand, Lang};

pub use package::startup_auto_update;

pub fn run_data_command(args: DataArgs, lang: Lang) -> anyhow::Result<()> {
    match args.command {
        DataCommand::Update => package::run_data_update(lang),
        DataCommand::Status => package::run_data_status(lang),
        DataCommand::Export {
            output,
            signing_key,
        } => package::run_data_export(&output, signing_key.as_deref(), lang),
        DataCommand::Import {
            file,
            signing_key,
            require_signature,
        } => package::run_data_import(&file, signing_key.as_deref(), require_signature, lang),
        DataCommand::Verify {
            file,
            signing_key,
            require_signature,
        } => package::run_data_verify(
            file.as_deref(),
            signing_key.as_deref(),
            require_signature,
            lang,
        ),
        DataCommand::Cleanup => package::run_data_cleanup(lang),
        DataCommand::Custom { command } => rules::run_custom_command(command, lang),
        DataCommand::Allow { command } => rules::run_allow_command(command, lang),
        DataCommand::Enterprise { command } => rules::run_enterprise_command(command, lang),
        DataCommand::HeuristicPack { command } => {
            heuristic_pack_cmd::run_heuristic_pack_command(command, lang)
        }
    }
}
