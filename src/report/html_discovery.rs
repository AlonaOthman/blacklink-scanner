//! HTML discovery metrics panel.
use crate::model::ScanReport;

use super::t;

pub(super) fn discovery_panel(report: &ScanReport, zh: bool) -> String {
    if let Some(disc) = &report.discovery {
            format!(
                r#"
            <div class="ir-panel discovery-panel">
                <h2>{title}</h2>
                <p>{body}</p>
            </div>
    "#,
                title = t(zh, "发现指标（爬取种子质量）", "Discovery metrics (seed quality)"),
                body = format!(
                    "{} score={} | {} robots={} | {} rules=A{}/D{} | {} sitemaps={} | {} locs={} | {} seeded={} | {} blocked={} | {} offsite={} | {} robots_sitemaps={} | {} render={}/{}",
                    t(zh, "种子质量", "Seed quality"),
                    disc.seed_quality_score(),
                    t(zh, "robots.txt", "robots.txt"),
                    if disc.robots_fetched {
                        t(zh, "已获取", "fetched")
                    } else {
                        t(zh, "未获取", "missing")
                    },
                    t(zh, "规则", "rules"),
                    disc.robots_allow_rules,
                    disc.robots_disallow_rules,
                    t(zh, "站点地图文档", "sitemap docs"),
                    disc.sitemaps_fetched,
                    t(zh, "loc 条目", "loc entries"),
                    disc.sitemap_locs_seen,
                    t(zh, "种子 URL", "seeded URLs"),
                    disc.sitemap_urls_enqueued,
                    t(zh, "robots 拦截", "robots blocked"),
                    disc.sitemap_urls_blocked_robots,
                    t(zh, "站外", "offsite"),
                    disc.sitemap_urls_offsite,
                    t(zh, "robots 引用", "robots refs"),
                    disc.robots_sitemap_refs,
                    t(zh, "JS 渲染成功/尝试", "JS render ok/attempted"),
                    disc.pages_render_succeeded,
                    disc.pages_render_attempted
                )
            )
        } else {
            String::new()
        }
}
