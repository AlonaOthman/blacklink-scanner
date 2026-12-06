//! CLI shell (clap) — thin IO over library modules.
//!
//! Help lives in `help_text` + `help_zh` with resource/latency notes aligned to GUI F1 / `crate::resource`.

use clap::{Parser, ValueEnum};

mod api_cmd;
mod args;
mod case_cmd;
mod data;
mod extract_cmd;
mod help_text;
mod monitor_cmd;
mod profile_cmd;
mod scan_cmd;

pub use args::*;

use help_text::{
    clean_zh_help, feature_help_text, help_allow_add, help_allow_list, help_allow_remove, help_api,
    help_batch, help_case, help_custom_add, help_custom_list, help_custom_remove, help_data,
    help_data_allow, help_data_cleanup, help_data_custom, help_data_enterprise, help_data_export,
    help_data_heuristic_pack, help_data_heuristic_pack_sign, help_data_heuristic_pack_verify,
    help_data_import, help_data_status, help_data_update, help_data_verify, help_extract,
    help_features, help_gui, help_monitor, help_path, help_profile, help_root, help_scan,
};

#[derive(Parser)]
#[command(
    name = "blacklink-scanner",
    about = "BlackLink Scanner - web security incident-response link scanner",
    version,
    long_about = "BlackLink Scanner crawls target sites, detects suspicious external links, and manages .bltip threat-intelligence packages for online update and offline handoff."
)]
pub struct CliArgs {
    /// Output language: zh / en.
    #[arg(long, value_enum, default_value = "zh", global = true)]
    pub lang: Lang,

    /// Skip startup .bltip auto-update for scan/batch (also: env BLACKLINK_NO_AUTO_UPDATE=1).
    #[arg(long, global = true, default_value_t = false)]
    pub no_auto_update: bool,

    #[command(subcommand)]
    pub mode: Option<Mode>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Lang {
    Zh,
    En,
}

impl Lang {
    pub(crate) fn t(self, zh: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::Zh => zh,
            Self::En => en,
        }
    }
}

pub fn detect_lang_from_args(args: &[String]) -> Lang {
    for (idx, arg) in args.iter().enumerate() {
        if arg == "--lang" {
            if let Some(value) = args.get(idx + 1) {
                if value.eq_ignore_ascii_case("en") {
                    return Lang::En;
                }
            }
        } else if let Some(value) = arg.strip_prefix("--lang=") {
            if value.eq_ignore_ascii_case("en") {
                return Lang::En;
            }
        }
    }
    Lang::Zh
}

pub fn is_help_request(args: &[String]) -> bool {
    args.iter()
        .skip(1)
        .any(|arg| arg == "--help" || arg == "-h" || arg == "help")
}

pub fn print_localized_help(args: &[String], lang: Lang) {
    let path = help_path(args);
    let text = if matches!(lang, Lang::Zh) {
        clean_zh_help(path.as_slice())
    } else {
        match path.as_slice() {
            [] => help_root(lang),
            ["features"] => help_features(lang),
            ["extract"] => help_extract(lang),
            ["scan"] => help_scan(lang),
            ["batch"] => help_batch(lang),
            ["gui"] => help_gui(lang),
            ["case"] => help_case(lang),
            ["case", _] => help_case(lang),
            ["monitor"] => help_monitor(lang),
            ["monitor", _] => help_monitor(lang),
            ["profile"] => help_profile(lang),
            ["profile", _] => help_profile(lang),
            ["data"] => help_data(lang),
            ["data", "update"] => help_data_update(lang),
            ["data", "status"] => help_data_status(lang),
            ["data", "export"] => help_data_export(lang),
            ["data", "import"] => help_data_import(lang),
            ["data", "verify"] => help_data_verify(lang),
            ["data", "cleanup"] => help_data_cleanup(lang),
            ["data", "custom"] => help_data_custom(lang),
            ["data", "custom", "add"] => help_custom_add(lang),
            ["data", "custom", "remove"] => help_custom_remove(lang),
            ["data", "custom", "list"] => help_custom_list(lang),
            ["data", "allow"] => help_data_allow(lang),
            ["data", "allow", "add"] => help_allow_add(lang),
            ["data", "allow", "remove"] => help_allow_remove(lang),
            ["data", "allow", "list"] => help_allow_list(lang),
            ["data", "enterprise"] => help_data_enterprise(lang),
            ["data", "heuristic-pack"] => help_data_heuristic_pack(lang),
            ["data", "heuristic-pack", "sign"] => help_data_heuristic_pack_sign(lang),
            ["data", "heuristic-pack", "verify"] => help_data_heuristic_pack_verify(lang),
            ["api"] => help_api(lang),
            _ => help_root(lang),
        }
    };
    println!("{}", text.trim_start());
}

pub fn print_features(lang: Lang) {
    println!("{}", feature_help_text(lang).trim_start());
}

pub(crate) fn print_banner(lang: Lang) {
    println!();
    println!("\x1b[1;36mBlackLink Scanner v1.0\x1b[0m");
    println!(
        "{}",
        lang.t(
            "\u{7f51}\u{7edc}\u{5b89}\u{5168}\u{5e94}\u{6025}\u{54cd}\u{5e94}\u{9ed1}\u{94fe}\u{68c0}\u{6d4b}\u{5de5}\u{5177}",
            "Web Security Incident-Response Link Scanner Heading"
        )
    );
    println!();
}

pub use api_cmd::run_api_command;
pub use case_cmd::run_case_command;
pub use data::{run_data_command, startup_auto_update};
pub use extract_cmd::run_extract;
pub use monitor_cmd::run_monitor_command;
pub use profile_cmd::run_profile_command;
pub use scan_cmd::{run_batch, run_scan};

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn localized_help_detects_clap_help_subcommand() {
        let values = args(&["blacklink-scanner", "help", "scan"]);
        assert!(is_help_request(&values));
        assert_eq!(help_path(&values), vec!["scan"]);
    }

    #[test]
    fn localized_help_ignores_global_lang_option() {
        let values = args(&[
            "blacklink-scanner",
            "--lang",
            "en",
            "help",
            "data",
            "import",
        ]);
        assert!(is_help_request(&values));
        assert_eq!(detect_lang_from_args(&values), Lang::En);
        assert_eq!(help_path(&values), vec!["data", "import"]);
    }

    #[test]
    fn batch_target_lines_strip_utf8_bom() {
        let content = "\u{feff}https://example.com/\n# comment\n\n https://www.php.net/index.php ";
        assert_eq!(
            scan_cmd::batch_target_lines(content),
            vec!["https://example.com/", "https://www.php.net/index.php"]
        );
    }
}
