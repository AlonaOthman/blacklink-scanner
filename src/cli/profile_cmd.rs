//! Profile list/show/validate CLI handlers.
//! Split from mod.rs for maintainability / file-size policy (#99).

use super::{Lang, ProfileArgs, ProfileCommand};
use crate::profile::{ProfileFile, ProfileKind};

pub fn run_profile_command(args: ProfileArgs, lang: Lang) -> anyhow::Result<()> {
    match args.command.unwrap_or(ProfileCommand::List) {
        ProfileCommand::List => {
            println!("{}", lang.t("可用扫描配置档：", "Available Scan Profiles Heading:"));
            for profile in ProfileKind::all() {
                if matches!(profile, ProfileKind::Custom) {
                    continue;
                }
                let label = if matches!(lang, Lang::Zh) {
                    profile.label_zh()
                } else {
                    profile.label_en()
                };
                let desc = if matches!(lang, Lang::Zh) {
                    profile.description_zh()
                } else {
                    profile.description_en()
                };
                println!("  {:<10} {} — {}", profile.as_str(), label, desc);
            }
            println!();
            println!(
                "{}",
                lang.t(
                    "用法: blacklink-scanner scan <URL> --profile incident | --profile-file path.toml",
                    "Usage: blacklink-scanner scan <URL> --profile incident | --profile-file path.toml"
                )
            );
        }
        ProfileCommand::Show { name } => {
            let Some(profile) = ProfileKind::parse(&name) else {
                anyhow::bail!(
                    "{}: {} ({})",
                    lang.t("未知配置档状态", "Unknown Profile Status"),
                    name,
                    lang.t(
                        "可用 quick|incident|deep|offline",
                        "available quick|incident|deep|offline"
                    )
                );
            };
            let cfg = profile.build_config();
            println!("{}: {}", lang.t("配置档", "Profile"), profile.as_str());
            println!(
                "{}: {}",
                lang.t("说明", "Description"),
                if matches!(lang, Lang::Zh) {
                    profile.description_zh()
                } else {
                    profile.description_en()
                }
            );
            println!(
                "depth={} concurrency={} max_pages={} timeout={} render_js={} dns={} external_verify={} robots={}",
                cfg.crawler.max_depth,
                cfg.crawler.concurrency,
                cfg.crawler.max_pages,
                cfg.crawler.timeout,
                cfg.crawler.render_js,
                cfg.detect.enable_dns_resolution,
                cfg.detect.verify_external_redirects,
                cfg.crawler.respect_robots
            );
        }
        ProfileCommand::Validate { path } => {
            let file = ProfileFile::load(&path)?;
            let kind = file.base_kind();
            let cfg = file.build_config();
            println!("{}: {}", lang.t("配置档文件", "Profile File Label"), path);
            if let Some(name) = &file.name {
                println!("{}: {}", lang.t("名称", "Name"), name);
            }
            println!(
                "{}: {}",
                lang.t("基础配置档", "Base Profile Label"),
                kind.as_str()
            );
            println!(
                "depth={} concurrency={} max_pages={} timeout={} render_js={} dns={} external_verify={} robots={}",
                cfg.crawler.max_depth,
                cfg.crawler.concurrency,
                cfg.crawler.max_pages,
                cfg.crawler.timeout,
                cfg.crawler.render_js,
                cfg.detect.enable_dns_resolution,
                cfg.detect.verify_external_redirects,
                cfg.crawler.respect_robots
            );
        }
    }
    Ok(())
}
