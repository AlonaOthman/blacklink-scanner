//! Continuous monitoring CLI handlers.
//! Split from mod.rs for maintainability / file-size policy (#99).

use super::{Lang, MonitorArgs, MonitorCommand};

pub fn run_monitor_command(args: MonitorArgs, lang: Lang) -> anyhow::Result<()> {
    use crate::monitor::{
        run_due, run_loop, run_once, MonitorJobStatus, MonitorStore, MONITOR_SCHEMA,
    };

    let store = MonitorStore::open_default()?;
    match args.command {
        MonitorCommand::Status => {
            println!(
                "{}: {}",
                lang.t("监控库", "Monitor DB Label"),
                store.path().display()
            );
            println!("{}: {}", lang.t("任务数", "Jobs"), store.count()?);
            println!("{}: {}", lang.t("schema", "schema"), MONITOR_SCHEMA);
            println!(
                "CLI: monitor list | monitor add URL --interval 60 --i-am-authorized | monitor run"
            );
        }
        MonitorCommand::List { limit, format } => {
            let jobs = store.list(limit)?;
            if format.eq_ignore_ascii_case("json") {
                println!("{}", serde_json::to_string_pretty(&jobs)?);
            } else {
                println!(
                    "{}: {} | {}",
                    lang.t("监控任务", "Monitor Jobs Count"),
                    jobs.len(),
                    store.path().display()
                );
                for (i, j) in jobs.iter().enumerate() {
                    println!(
                        "[{}] {} | {} | {} | every {}m | next={} | last_case={} | runs={} | auth={}",
                        i + 1,
                        j.id,
                        j.status.as_str(),
                        j.target,
                        j.interval_minutes,
                        j.next_run_at.format("%Y-%m-%dT%H:%M:%SZ"),
                        j.last_case_id.as_deref().unwrap_or("-"),
                        j.run_count,
                        j.i_am_authorized
                    );
                    if !j.note.is_empty() {
                        println!("    note={}", j.note);
                    }
                    if let Some(err) = &j.last_error {
                        println!("    error={}", err);
                    }
                }
            }
        }
        MonitorCommand::Add {
            target,
            profile,
            interval,
            i_am_authorized,
            note,
            run_now,
        } => {
            if !i_am_authorized {
                println!(
                    "\x1b[1;33m[WARN]\x1b[0m {}",
                    lang.t(
                        "未声明授权状态（--i-am-authorized）。任务会创建，但执行时会记为错误并跳过扫描。",
                        "Authorization Not Set Status (--i-am-authorized). Job is stored but runs will error without scanning."
                    )
                );
            }
            let job = store.add(
                &target,
                &profile,
                interval,
                i_am_authorized,
                note.as_deref(),
                run_now,
            )?;
            println!(
                "\x1b[1;32m[OK]\x1b[0m {} {} | {} | every {}m | next={}",
                lang.t("已添加", "Added"),
                job.id,
                job.target,
                job.interval_minutes,
                job.next_run_at.format("%Y-%m-%dT%H:%M:%SZ")
            );
        }
        MonitorCommand::Show { id, format } => {
            let Some(job) = store.get(&id)? else {
                anyhow::bail!("{}: {}", lang.t("未找到任务状态", "Job Not Found Status"), id);
            };
            if format.eq_ignore_ascii_case("json") {
                println!("{}", serde_json::to_string_pretty(&job)?);
            } else {
                println!("id={}", job.id);
                println!("target={}", job.target);
                println!("profile={}", job.profile);
                println!("status={}", job.status.as_str());
                println!("interval_minutes={}", job.interval_minutes);
                println!("i_am_authorized={}", job.i_am_authorized);
                println!("next_run_at={}", job.next_run_at.to_rfc3339());
                println!(
                    "last_run_at={}",
                    job.last_run_at
                        .map(|t| t.to_rfc3339())
                        .unwrap_or_else(|| "-".into())
                );
                println!(
                    "last_case_id={}",
                    job.last_case_id.as_deref().unwrap_or("-")
                );
                println!("run_count={}", job.run_count);
                if !job.note.is_empty() {
                    println!("note={}", job.note);
                }
                if let Some(err) = &job.last_error {
                    println!("last_error={}", err);
                }
            }
        }
        MonitorCommand::Pause { id } => {
            let job = store.set_status(&id, MonitorJobStatus::Paused)?;
            println!(
                "\x1b[1;32m[OK]\x1b[0m {} {} -> {}",
                lang.t("已暂停", "Paused"),
                job.id,
                job.status.as_str()
            );
        }
        MonitorCommand::Resume { id } => {
            let job = store.set_status(&id, MonitorJobStatus::Active)?;
            println!(
                "\x1b[1;32m[OK]\x1b[0m {} {} -> {}",
                lang.t("已恢复", "Resumed"),
                job.id,
                job.status.as_str()
            );
        }
        MonitorCommand::Delete { id } => {
            if store.delete(&id)? {
                println!(
                    "\x1b[1;32m[OK]\x1b[0m {} {}",
                    lang.t("已删除", "Deleted"),
                    id
                );
            } else {
                anyhow::bail!("{}: {}", lang.t("未找到任务状态", "Job Not Found Status"), id);
            }
        }
        MonitorCommand::SetInterval { id, minutes } => {
            let job = store.set_interval(&id, minutes)?;
            println!(
                "\x1b[1;32m[OK]\x1b[0m {} {} interval={}m next={}",
                lang.t("已更新", "Updated"),
                job.id,
                job.interval_minutes,
                job.next_run_at.format("%Y-%m-%dT%H:%M:%SZ")
            );
        }
        MonitorCommand::Once { id } => {
            println!(
                "\x1b[1;36m[INFO]\x1b[0m {} {}",
                lang.t("执行任务状态", "Running Job Status"),
                id
            );
            let res = run_once(&store, &id)?;
            print_monitor_result(&res, lang);
        }
        MonitorCommand::Tick { limit, format } => {
            let summary = run_due(&store, limit)?;
            if format.eq_ignore_ascii_case("json") {
                println!("{}", serde_json::to_string_pretty(&summary)?);
            } else {
                println!(
                    "{}: due={} ran={} failed={}",
                    lang.t("监控 tick状态", "Monitor Tick Status"),
                    summary.due_jobs,
                    summary.ran,
                    summary.failed
                );
                for res in &summary.results {
                    print_monitor_result(res, lang);
                }
            }
        }
        MonitorCommand::Run {
            poll_secs,
            max_ticks,
        } => {
            println!(
                "\x1b[1;36m[INFO]\x1b[0m {} poll={}s max_ticks={:?} db={}",
                lang.t("监控循环启动状态", "Monitor Loop Started Status"),
                poll_secs,
                max_ticks,
                store.path().display()
            );
            println!("{}", lang.t("按 Ctrl+C 停止提示。", "Press Ctrl+C To Stop Hint."));
            let ticks = run_loop(
                &store,
                poll_secs,
                max_ticks,
                None,
                Some(&|summary| {
                    println!(
                        "[{}] due={} ran={} failed={}",
                        chrono::Local::now().format("%H:%M:%S"),
                        summary.due_jobs,
                        summary.ran,
                        summary.failed
                    );
                    for res in &summary.results {
                        if let Some(err) = &res.error {
                            println!("  ! {} err={}", res.job_id, err);
                        } else {
                            println!(
                                "  ok {} case={} new=+{} removed=-{} open={}",
                                res.job_id,
                                res.case_id.as_deref().unwrap_or("-"),
                                res.new_findings,
                                res.removed_findings,
                                res.open_findings
                            );
                        }
                    }
                }),
            )?;
            println!(
                "\x1b[1;32m[OK]\x1b[0m {} ticks={}",
                lang.t("监控循环结束状态", "Monitor Loop Finished Status"),
                ticks
            );
        }
    }
    Ok(())
}

fn print_monitor_result(res: &crate::monitor::MonitorRunResult, lang: Lang) {
    if let Some(err) = &res.error {
        println!("  ! {} {} | {}", res.job_id, lang.t("失败", "FAILED"), err);
        return;
    }
    println!(
        "  ok {} | case={} prev={} | findings={} open={} | diff +{} -{} ~{} | {:.1}s",
        res.job_id,
        res.case_id.as_deref().unwrap_or("-"),
        res.previous_case_id.as_deref().unwrap_or("-"),
        res.total_findings,
        res.open_findings,
        res.new_findings,
        res.removed_findings,
        res.changed_status,
        res.duration_secs
    );
}
