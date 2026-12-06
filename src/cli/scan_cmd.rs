//! Scan / batch CLI execution (thin shell over ScanService).
//! Split from mod.rs for maintainability / file-size policy (#95).
//!
//! Secure-SDLC: same path as GUI scan; resource caps via `build_config_with_base`.

use crate::allowlist;
use crate::config::Config;
use crate::detector::blacklist::BlacklistStore;
use crate::model::Severity;
use crate::profile::{ProfileFile, ProfileKind};
use crate::report;
use crate::service::{ScanRequest, ScanService};

use super::{print_banner, BatchArgs, Lang, ScanArgs};

pub fn run_scan(args: ScanArgs, lang: Lang) -> anyhow::Result<()> {
    match run_scan_internal(args, lang) {
        Ok(code) => {
            if code != 0 {
                std::process::exit(code);
            }
            Ok(())
        }
        Err(e) => {
            eprintln!("\x1b[1;31m[ERROR]\x1b[0m {e}");
            std::process::exit(1);
        }
    }
}

fn run_scan_internal(args: ScanArgs, lang: Lang) -> anyhow::Result<i32> {
    if let Err(e) = url::Url::parse(&args.url) {
        eprintln!(
            "\x1b[1;31m[ERROR]\x1b[0m {} {} ({})",
            lang.t(
                "目标 URL/IP 格式不合法状态，请检查协议、主机名或 IP 写法：",
                "Invalid Target URL/IP Format Status. Check the scheme, host name, or IP literal:"
            ),
            args.url,
            e
        );
        return Ok(3);
    }

    let (profile, profile_cfg, profile_file_label) = if let Some(path) = args.profile_file.as_ref()
    {
        match ProfileFile::load(path) {
            Ok(file) => {
                let kind = file.base_kind();
                let cfg = file.build_config();
                let label = file.name.clone().or_else(|| Some(path.clone()));
                (kind, cfg, label)
            }
            Err(e) => {
                eprintln!(
                    "[1;31m[ERROR][0m {} {}: {}",
                    lang.t("无法加载配置档文件状态", "Failed To Load Profile File Status"),
                    path,
                    e
                );
                return Ok(3);
            }
        }
    } else {
        match ProfileKind::parse(&args.profile) {
            Some(p) => (p, p.build_config(), None),
            None => {
                eprintln!(
                    "[1;31m[ERROR][0m {} `{}` ({})",
                    lang.t("未知扫描配置档状态", "Unknown Scan Profile Status"),
                    args.profile,
                    lang.t(
                        "可用: quick | incident | deep | offline | --profile-file",
                        "available: quick | incident | deep | offline | --profile-file"
                    )
                );
                return Ok(3);
            }
        }
    };

    print_banner(lang);
    let config = build_config_with_base(&args, profile, profile_cfg);

    println!(
        "\x1b[1;36m[INFO]\x1b[0m {}: {}",
        lang.t("目标", "Target"),
        args.url
    );
    println!(
        "\x1b[1;36m[INFO]\x1b[0m {}: {} ({})",
        lang.t("配置档", "Profile"),
        profile.as_str(),
        if matches!(lang, Lang::Zh) {
            profile.label_zh()
        } else {
            profile.label_en()
        }
    );
    if let Some(label) = profile_file_label.as_ref() {
        println!(
            "[1;36m[INFO][0m {}: {}",
            lang.t("配置档文件", "Profile File Label"),
            label
        );
    }
    println!(
        "\x1b[1;36m[INFO]\x1b[0m {}: {}",
        lang.t("模式", "Mode"),
        if args.quick || matches!(profile, ProfileKind::Quick) {
            "quick"
        } else {
            "deep"
        }
    );
    println!(
        "\x1b[1;36m[INFO]\x1b[0m {}: {} | {}: {}s | {}: {}",
        lang.t("并发", "Workers"),
        config.crawler.concurrency,
        lang.t("超时", "Timeout"),
        config.crawler.timeout,
        lang.t("深度", "Depth"),
        config.crawler.max_depth
    );

    let store = BlacklistStore::load_local().unwrap_or_default();
    let status = store.status();
    println!(
        "\x1b[1;36m[INFO]\x1b[0m {}: {} {} | {} {} {}",
        lang.t("本地规则库", "Local Package Label"),
        status.total_entries,
        lang.t("条", "entries"),
        lang.t("已更新", "updated"),
        status.age_hours,
        lang.t("小时前", "hours ago")
    );
    if status.is_stale {
        println!(
            "\x1b[1;33m[WARN]\x1b[0m {}",
            lang.t(
                "本地 .bltip 规则库超过 7 天未更新状态，建议执行 data update。",
                "Local .bltip Package Older Than 7 Days Status. Consider `data update`."
            )
        );
    }
    println!();

    let request = ScanRequest {
        targets: vec![args.url.clone()],
        config,
        profile: Some(profile),
        baseline_compare: args.baseline.clone(),
        baseline_save: args.save_baseline.clone(),
        cancel_flag: None,
        authorization_acknowledged: args.i_am_authorized,
    };

    let report = ScanService::run_blocking(request)?;

    // Output formats (shared semantics with GUI export)
    match args.format.as_str() {
        "json" => {
            let json = report::json::generate(&report)?;
            if let Some(path) = &args.output {
                std::fs::write(path, &json)?;
                println!("\x1b[1;32m[OK]\x1b[0m JSON report saved: {}", path);
            } else {
                println!("{}", json);
            }
        }
        "sarif" => {
            let sarif = report::sarif::generate(&report)?;
            if let Some(path) = &args.output {
                std::fs::write(path, &sarif)?;
                println!("[1;32m[OK][0m SARIF report saved: {}", path);
            } else {
                println!("{}", sarif);
            }
        }
        "html" => {
            let html = report::html::generate(&report, matches!(lang, Lang::Zh))?;
            let filename = format!(
                "report_{}.html",
                chrono::Local::now().format("%Y%m%d_%H%M%S")
            );
            let path = args
                .output
                .as_ref()
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| report::default_export_path(&filename));
            std::fs::write(&path, &html)?;
            println!(
                "\x1b[1;32m[OK]\x1b[0m HTML report saved: {}",
                path.display()
            );
        }
        "terminal" => {
            report::terminal::print(&report, matches!(lang, Lang::Zh));
            if let Some(path) = &args.output {
                let json = report::json::generate(&report)?;
                std::fs::write(path, &json)?;
                println!("\x1b[1;32m[OK]\x1b[0m Report saved: {}", path);
            }
        }
        _ => {
            report::terminal::print(&report, matches!(lang, Lang::Zh));
            if let Some(path) = &args.output {
                let json = report::json::generate(&report)?;
                std::fs::write(path, &json)?;
                println!("\x1b[1;32m[OK]\x1b[0m Report saved: {}", path);
            }
        }
    }

    if args.format == "all" {
        let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let dir = report::default_export_dir("reports");
        std::fs::create_dir_all(&dir)?;

        let json_path = dir.join(format!("report_{}.json", ts));
        let html_path = dir.join(format!("report_{}.html", ts));
        let ir_path = dir.join(format!("incident_{}.md", ts));
        let sarif_path = dir.join(format!("report_{}.sarif", ts));

        std::fs::write(&json_path, report::json::generate(&report)?)?;
        std::fs::write(
            &html_path,
            report::html::generate(&report, matches!(lang, Lang::Zh))?,
        )?;
        std::fs::write(
            &ir_path,
            report::incident::generate_markdown(&report, matches!(lang, Lang::Zh))?,
        )?;
        std::fs::write(&sarif_path, report::sarif::generate(&report)?)?;

        println!();
        println!("[1;32m[OK][0m JSON report: {}", json_path.display());
        println!("[1;32m[OK][0m HTML report: {}", html_path.display());
        println!("[1;32m[OK][0m IR worksheet: {}", ir_path.display());
        println!("[1;32m[OK][0m SARIF report: {}", sarif_path.display());
    }

    if let Some(path) = &args.ir_output {
        let markdown = report::incident::generate_markdown(&report, matches!(lang, Lang::Zh))?;
        if let Some(parent) = std::path::Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::write(path, markdown)?;
        println!("\x1b[1;32m[OK]\x1b[0m IR Markdown: {}", path);
    }

    let code = exit_code_for_report(&report, args.fail_on_any_finding);
    if code == 2 {
        println!(
            "\x1b[1;33m[WARN]\x1b[0m {}",
            lang.t(
                "存在需关注的开放发现状态（退出码 2）。可用分诊状态/白名单收敛误报。",
                "Open Risk Findings Present Status (exit code 2). Use triage/allowlist to reduce false positives."
            )
        );
    }
    Ok(code)
}

fn exit_code_for_report(report: &crate::model::ScanReport, fail_on_any: bool) -> i32 {
    let open: Vec<_> = report
        .suspicious_domains
        .iter()
        .filter(|f| f.is_actionable())
        .collect();
    if open.is_empty() {
        return 0;
    }
    if fail_on_any {
        return 2;
    }
    let has_high = open
        .iter()
        .any(|f| matches!(f.severity, Severity::High | Severity::Critical));
    if has_high {
        2
    } else {
        0
    }
}

pub fn run_batch(args: BatchArgs, lang: Lang) -> anyhow::Result<()> {
    print_banner(lang);
    let content = std::fs::read_to_string(&args.file)?;
    let urls = batch_target_lines(&content);

    println!(
        "\x1b[1;36m[INFO]\x1b[0m {} {} {}",
        lang.t("\u{8bfb}\u{53d6}\u{76ee}\u{6807}\u{6570}", "Targets Read Count"),
        urls.len(),
        args.file
    );

    if let Some(output_dir) = &args.output {
        std::fs::create_dir_all(output_dir)?;
    }
    let mut targets_with_findings = 0usize;
    let mut targets_failed = 0usize;
    for (i, url) in urls.iter().enumerate() {
        println!(
            "\n\x1b[1;33m[{}/{}]\x1b[0m {}: {}",
            i + 1,
            urls.len(),
            lang.t("\u{626b}\u{63cf}", "Scanning"),
            url
        );

        let output = args.output.as_ref().map(|output_dir| {
            format!(
                "{}/report_{}_{}.json",
                output_dir,
                i + 1,
                url.replace("://", "_").replace('/', "_")
            )
        });

        let scan_args = ScanArgs {
            url: url.to_string(),
            profile: args.profile.clone(),
            profile_file: args.profile_file.clone(),
            fail_on_any_finding: args.fail_on_any_finding,
            i_am_authorized: args.i_am_authorized,
            depth: args.depth,
            max_pages: args.max_pages,
            concurrency: args.concurrency,
            timeout: args.timeout,
            retries: args.retries,
            delay_ms: args.delay_ms,
            query_policy: args.query_policy.clone(),
            no_dns: args.no_dns,
            no_external_verify: args.no_external_verify,
            allow_private_redirects: args.allow_private_redirects,
            external_timeout: args.external_timeout,
            max_external_checks: args.max_external_checks,
            ignore_robots: args.ignore_robots,
            ignore_static: args.ignore_static,
            extract_pack: args.extract_pack.clone(),
            no_heuristic: args.no_heuristic,
            heuristic_modules: args.heuristic_modules.clone(),
            disable_heuristic_modules: args.disable_heuristic_modules.clone(),
            heuristic_pack: args.heuristic_pack.clone(),
            heuristic_pack_signing_key: args.heuristic_pack_signing_key.clone(),
            require_heuristic_pack_signature: args.require_heuristic_pack_signature,
            output,
            format: args.format.clone(),
            ..Default::default()
        };

        match run_scan_internal(scan_args, lang) {
            Ok(0) => {}
            Ok(2) => targets_with_findings += 1,
            Ok(3) => targets_failed += 1,
            Ok(other) => {
                targets_failed += 1;
                eprintln!(
                    "[1;31m[ERROR][0m Unexpected exit code {} for {}",
                    other, url
                );
            }
            Err(e) => {
                targets_failed += 1;
                eprintln!("[1;31m[ERROR][0m Scan failed for {}: {}", url, e);
            }
        }
    }
    if targets_with_findings > 0 || targets_failed > 0 {
        println!(
            "
[1;33m[WARN][0m {}: {} | {}: {}",
            lang.t("有发现的目标", "Targets With Findings Count"),
            targets_with_findings,
            lang.t("扫描失败的目标", "Failed Targets Count"),
            targets_failed
        );
        std::process::exit(if targets_failed > 0 { 1 } else { 2 });
    }
    Ok(())
}

pub(super) fn batch_target_lines(content: &str) -> Vec<&str> {
    content
        .lines()
        .map(|line| line.trim().trim_start_matches('\u{feff}'))
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

fn build_config_with_base(args: &ScanArgs, profile: ProfileKind, mut config: Config) -> Config {
    // Profile/base defaults first, then explicit CLI flags override.
    // clap defaults still apply; treat --quick as profile shortcut unless deep flags used.
    if args.quick {
        ProfileKind::Quick.apply_to(&mut config);
    }
    // Explicit numeric/string flags always win so CLI remains precise.
    config.crawler.max_depth = if args.quick { 2 } else { args.depth };
    config.crawler.concurrency = args.concurrency;
    config.crawler.timeout = args.timeout;
    // clap default max_pages is huge; do not stomp Quick profile's shallow page budget
    // unless the operator explicitly passed a different --max-pages value.
    // Heuristic: if --quick and max_pages still equals Config/clap heavy default (50000),
    // keep the profile value applied above (Quick => 200).
    if !(args.quick && args.max_pages >= 50_000) {
        config.crawler.max_pages = args.max_pages;
    }
    config.crawler.retries = args.retries;
    config.crawler.request_delay_ms = args.delay_ms;
    config.crawler.state_db = args.state_db.clone();
    config.crawler.resume = args.resume;
    config.crawler.render_js = args.render_js || config.crawler.render_js;
    if args.render_js {
        config.crawler.render_js = true;
    }
    // If user did not pass render_js but profile wants it, keep profile value unless explicit false-only flag absent.
    // CLI has only --render-js enable switch; keep profile render_js when flag absent.
    if !args.render_js {
        // restore from profile base after numeric overrides already applied
        let profile_cfg = profile.build_config();
        if !args.quick {
            config.crawler.render_js = profile_cfg.crawler.render_js;
        }
    }
    config.crawler.render_timeout = args.render_timeout;
    if !args.extract_pack.is_empty() {
        config.crawler.extract_packs = args.extract_pack.clone();
    }
    config.crawler.respect_robots = !args.ignore_robots;
    config.crawler.query_policy = args.query_policy.clone();
    config.crawler.proxy = args.proxy.clone();
    config.detect.set_heuristic_master(!args.no_heuristic);
    if let Some(raw) = args.heuristic_modules.as_ref() {
        let (ok, bad) = crate::detector::heuristics::HeuristicModules::parse_module_list(raw);
        if !bad.is_empty() {
            eprintln!(
                "\x1b[1;33m[WARN]\x1b[0m Unknown heuristic module(s) ignored: {}",
                bad.join(", ")
            );
        }
        config.detect.set_heuristic_enabled_modules(ok);
    }
    if let Some(raw) = args.disable_heuristic_modules.as_ref() {
        let (ok, bad) = crate::detector::heuristics::HeuristicModules::parse_module_list(raw);
        if !bad.is_empty() {
            eprintln!(
                "\x1b[1;33m[WARN]\x1b[0m Unknown heuristic module(s) ignored: {}",
                bad.join(", ")
            );
        }
        config.detect.set_heuristic_disabled_modules(ok);
    }
    if !args.heuristic_pack.is_empty() {
        config.detect.heuristic_packs = args.heuristic_pack.clone();
    }
    if let Some(k) = args.heuristic_pack_signing_key.as_ref() {
        let k = k.trim();
        if !k.is_empty() {
            config.detect.heuristic_pack_signing_key = Some(k.to_string());
        }
    }
    config.detect.heuristic_pack_require_signature = args.require_heuristic_pack_signature;
    config.detect.enable_dns_resolution = !args.no_dns;
    config.detect.dns_timeout = args.dns_timeout;
    config.detect.max_dns_lookups = args.max_dns_lookups;
    config.detect.verify_external_redirects = !args.no_external_verify;
    config.detect.block_private_redirects = !args.allow_private_redirects;
    config.detect.enrich_tls_certs = !args.no_tls_enrich;
    config.detect.external_verify_timeout = args.external_timeout;
    config.detect.max_external_verifications = args.max_external_checks;
    config.detect.allowlist_file = args.allowlist.clone().or_else(|| {
        let path = allowlist::default_allowlist_path();
        std::path::Path::new(&path).exists().then_some(path)
    });
    config.detect.ignore_static = args.ignore_static;
    config.advanced.follow_redirects = !args.no_redirect;
    config
}
