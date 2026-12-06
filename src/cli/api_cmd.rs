//! Local loopback API CLI handler.
//! Split from mod.rs for maintainability / file-size policy (#99).
//! Secure-SDLC: token optional; non-loopback requires explicit flag.

use super::{print_banner, ApiArgs, Lang};

pub fn run_api_command(args: ApiArgs, lang: Lang) -> anyhow::Result<()> {
    use crate::api::{resolve_api_token, serve, ApiServerConfig};

    print_banner(lang);
    let token = resolve_api_token(args.token.as_deref());
    if token.is_none() {
        println!(
            "\x1b[1;33m[WARN]\x1b[0m {}",
            lang.t(
                "未配置 API Token（--token / BLACKLINK_API_TOKEN）。仅建议在受信任本机 loopback 使用。",
                "No API token configured (--token / BLACKLINK_API_TOKEN). Prefer loopback-only trusted host."
            )
        );
    }
    let cfg = ApiServerConfig {
        bind: args.bind,
        token,
        allow_non_loopback: args.allow_non_loopback,
        default_profile: args.profile,
    };
    println!(
        "\x1b[1;36m[INFO]\x1b[0m {} http://{}",
        lang.t("启动本地 API状态", "Starting Local API Status"),
        cfg.bind
    );
    serve(cfg)
}
