//! HTML pack audit panel (Detection-as-Data export parity).
use crate::model::ScanReport;

use super::html_escape;
use super::t;

pub(super) fn pack_audit_panel(report: &ScanReport, zh: bool) -> String {
    if let Some(audit) = &report.policy_audit {
        let extract_n = audit.extract_packs.len();
        let heur_n = audit.heuristic_packs.len();
        if extract_n == 0 && heur_n == 0 {
            String::new()
        } else {
            let extract_list = if audit.extract_packs.is_empty() {
                format!("<li>{}</li>", t(zh, "无", "None"))
            } else {
                audit
                    .extract_packs
                    .iter()
                    .map(|p| format!("<li><code>{}</code></li>", html_escape(p)))
                    .collect::<Vec<_>>()
                    .join("")
            };
            let heur_list = if audit.heuristic_packs.is_empty() {
                format!("<li>{}</li>", t(zh, "无", "None"))
            } else {
                audit
                    .heuristic_packs
                    .iter()
                    .map(|p| format!("<li><code>{}</code></li>", html_escape(p)))
                    .collect::<Vec<_>>()
                    .join("")
            };
            let integ = audit
                .heuristic_pack_integrity
                .as_deref()
                .unwrap_or("-");
            format!(
                r#"
        <div class="ir-panel pack-audit-panel">
            <h2>{title}</h2>
            <p><strong>{counts_label}:</strong> extract={extract_n} · heuristic={heur_n} · hpack_require_signature={req_sig} · integrity=<code>{integ}</code></p>
            <div class="ir-grid">
                <div>
                    <h3>{extract_label}</h3>
                    <ul>{extract_list}</ul>
                </div>
                <div>
                    <h3>{heuristic_label}</h3>
                    <ul>{heur_list}</ul>
                </div>
            </div>
        </div>
"#,
                title = t(zh, "规则包审计 (Detection-as-Data)", "Pack audit (Detection-as-Data)"),
                counts_label = t(zh, "计数", "Counts"),
                extract_n = extract_n,
                heur_n = heur_n,
                req_sig = audit.heuristic_pack_require_signature,
                integ = html_escape(integ),
                extract_label = t(zh, "Extract-packs", "Extract-packs"),
                heuristic_label = t(zh, "Heuristic-packs", "Heuristic-packs"),
                extract_list = extract_list,
                heur_list = heur_list,
            )
        }
    } else {
        String::new()
    }
}
