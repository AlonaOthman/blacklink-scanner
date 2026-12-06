//! BlackLink Scanner binary entry (thin shell over the library).
//! Product logic lives in `blacklink_scanner` modules (CLI/GUI/API parity).
//! Resource policy: `blacklink_scanner::resource` (GUI F1 / CLI help: ~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8).

use blacklink_scanner::cli::{self, CliArgs, Mode};
use clap::Parser;

fn main() -> anyhow::Result<()> {
    let raw_args: Vec<String> = std::env::args().collect();
    if cli::is_help_request(&raw_args) {
        let lang = cli::detect_lang_from_args(&raw_args);
        cli::print_localized_help(&raw_args, lang);
        return Ok(());
    }

    let args = CliArgs::parse();
    let lang = args.lang;

    if should_startup_auto_update(&args.mode, args.no_auto_update) {
        cli::startup_auto_update(lang)?;
    }

    match args.mode {
        Some(mode) => match mode {
            Mode::Scan(cmd) => {
                init_logging();
                cli::run_scan(cmd, lang)
            }
            Mode::Batch(cmd) => {
                init_logging();
                cli::run_batch(cmd, lang)
            }
            Mode::Data(cmd) => {
                init_logging();
                cli::run_data_command(cmd, lang)
            }
            Mode::Profile(cmd) => cli::run_profile_command(cmd, lang),
            Mode::Case(cmd) => {
                init_logging();
                cli::run_case_command(cmd, lang)
            }
            Mode::Features => {
                cli::print_features(lang);
                Ok(())
            }
            Mode::Extract(cmd) => {
                init_logging();
                cli::run_extract(cmd, lang)
            }
            Mode::Api(cmd) => {
                init_logging();
                cli::run_api_command(cmd, lang)
            }
            Mode::Monitor(cmd) => {
                init_logging();
                cli::run_monitor_command(cmd, lang)
            }
            Mode::Gui => {
                hide_console();
                blacklink_scanner::gui::run()
            }
        },
        None => {
            if is_terminal() {
                cli::print_localized_help(&raw_args, lang);
                Ok(())
            } else {
                hide_console();
                blacklink_scanner::gui::run()
            }
        }
    }
}

fn should_startup_auto_update(mode: &Option<Mode>, no_auto_update: bool) -> bool {
    // Only scan/batch auto-bootstrap intel so offline data export/import/verify stay local-first.
    if no_auto_update || blacklink_scanner::resource::auto_update_blocked_by_env() {
        return false;
    }
    match mode {
        Some(Mode::Scan(_)) | Some(Mode::Batch(_)) => true,
        _ => false,
    }
}

fn init_logging() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();
}

fn is_terminal() -> bool {
    #[cfg(target_os = "windows")]
    {
        std::env::var("PROMPT").is_ok()
            || std::env::var("TERM").is_ok()
            || std::env::var("MSYSTEM").is_ok()
    }

    #[cfg(target_os = "linux")]
    {
        std::env::var("TERM").is_ok()
            || std::env::var("SHELL").is_ok()
            || std::env::var("DISPLAY").is_ok()
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        false
    }
}

fn hide_console() {
    #[cfg(target_os = "windows")]
    {
        unsafe {
            windows_sys::Win32::System::Console::FreeConsole();
        }
    }
}
