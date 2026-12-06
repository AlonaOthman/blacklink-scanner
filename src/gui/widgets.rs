//! Shared GUI chrome: pills, KPI tiles, page header, empty state, nav item, status row.
//!
//! Keep widgets allocation-light; log ring and repaint policy live in `crate::resource` / app_status.

use chrono::{DateTime, Local, Utc};
use eframe::egui;

use super::theme::{colors, StatusLevel};
use crate::model::Severity;

pub fn format_local_time(value: DateTime<Utc>, with_seconds: bool) -> String {
    let local = value.with_timezone(&Local);
    if with_seconds {
        local.format("%Y-%m-%d %H:%M:%S %:z").to_string()
    } else {
        local.format("%Y-%m-%d %H:%M %:z").to_string()
    }
}

pub fn default_state_db_path() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join("scan-state.db")))
        .unwrap_or_else(|| std::path::PathBuf::from("scan-state.db"))
        .to_string_lossy()
        .to_string()
}

pub fn compact_scan_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() <= 64 {
        return trimmed.to_string();
    }
    truncate_middle(trimmed, 64)
}

pub fn truncate_middle(value: &str, max_chars: usize) -> String {
    let chars: Vec<char> = value.chars().collect();
    if chars.len() <= max_chars {
        return value.to_string();
    }
    if max_chars <= 3 {
        return chars.into_iter().take(max_chars).collect();
    }
    let keep = max_chars - 1;
    let head = keep / 2;
    let tail = keep - head;
    let mut out: String = chars.iter().take(head).collect();
    out.push('…');
    out.extend(chars.iter().skip(chars.len() - tail));
    out
}

pub fn severity_color(severity: &Severity) -> egui::Color32 {
    match severity {
        Severity::Critical => colors::SEV_CRITICAL,
        Severity::High => colors::SEV_HIGH,
        Severity::Medium => colors::SEV_MEDIUM,
        Severity::Low => colors::SEV_LOW,
    }
}

/// Page section header with optional muted subtitle (progressive disclosure chrome).
pub fn page_header(ui: &mut egui::Ui, title: &str, subtitle: Option<&str>) {
    ui.horizontal(|ui| {
        ui.heading(title);
        if let Some(sub) = subtitle {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(sub).small().color(colors::TEXT_MUTED));
        }
    });
    ui.separator();
}

/// Empty-state card for analyst workflow guidance (no findings / no cases).
#[allow(dead_code)] // enterprise UX platform API (#81)
pub fn empty_state(
    ui: &mut egui::Ui,
    title: &str,
    body_lines: &[&str],
    primary_label: Option<&str>,
) -> bool {
    let mut primary_clicked = false;
    ui.vertical_centered(|ui| {
        ui.add_space(16.0);
        egui::Frame::group(ui.style())
            .fill(colors::BG_ELEVATED)
            .stroke(egui::Stroke::new(1.0_f32, colors::BORDER))
            .rounding(egui::Rounding::same(8.0_f32))
            .inner_margin(egui::Margin::symmetric(18.0_f32, 14.0_f32))
            .show(ui, |ui| {
                ui.set_max_width(560.0);
                ui.label(egui::RichText::new(title).size(18.0).color(colors::TEXT));
                // v3 #210/#270/#277: empty-state primary CTA first; body under optional notes.
                if let Some(label) = primary_label {
                    ui.add_space(10.0);
                    let mut btn = ui.button(egui::RichText::new(label).strong().size(15.0));
                    // v3 #530: path/recipe on primary hover (hand-feel; body stays one muted line).
                    if !body_lines.is_empty() {
                        btn = btn.on_hover_text(body_lines[0]);
                    }
                    if btn.clicked() {
                        primary_clicked = true;
                    }
                }
                if !body_lines.is_empty() {
                    ui.add_space(6.0);
                    // v3 #305/#530: one muted helper line after CTA (no multi-line wall).
                    ui.label(
                        egui::RichText::new(body_lines[0])
                            .small()
                            .color(colors::TEXT_MUTED),
                    );
                }
            });
    });
    primary_clicked
}

/// Colored severity / status pill for dense SOC lists.
pub fn status_pill(ui: &mut egui::Ui, text: &str, color: egui::Color32) -> egui::Response {
    status_pill_with_hover(ui, text, color, None)
}

/// Status pill with optional hover explanation (pipeline budget, KPIs).
pub fn status_pill_with_hover(
    ui: &mut egui::Ui,
    text: &str,
    color: egui::Color32,
    hover: Option<&str>,
) -> egui::Response {
    let fill = egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 40);
    let response = egui::Frame::none()
        .fill(fill)
        .stroke(egui::Stroke::new(1.0_f32, color))
        .rounding(egui::Rounding::same(4.0_f32))
        .inner_margin(egui::Margin::symmetric(6.0_f32, 2.0_f32))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).small().color(color).strong());
        })
        .response;
    if let Some(tip) = hover {
        response.on_hover_text(tip)
    } else {
        response
    }
}

/// KPI metric tile used on Dashboard / status summaries.
#[allow(dead_code)] // enterprise UX platform API (#81)
/// Fixed KPI tile width for Dashboard / status summaries (design canvas).
pub const KPI_TILE_WIDTH: f32 = 148.0;

pub fn kpi_tile(ui: &mut egui::Ui, label: &str, value: &str, accent: egui::Color32) {
    egui::Frame::group(ui.style())
        .fill(colors::BG_ELEVATED)
        .stroke(egui::Stroke::new(1.0_f32, colors::BORDER))
        .rounding(egui::Rounding::same(6.0_f32))
        .inner_margin(egui::Margin::symmetric(12.0_f32, 8.0_f32))
        .show(ui, |ui| {
            ui.set_width(KPI_TILE_WIDTH);
            ui.set_min_width(KPI_TILE_WIDTH);
            ui.label(egui::RichText::new(label).small().color(colors::TEXT_MUTED));
            ui.label(egui::RichText::new(value).size(20.0).color(accent).strong());
        });
}

/// Status bar message row: level badge + truncated text + optional spinner.
pub fn status_message_row(
    ui: &mut egui::Ui,
    level: StatusLevel,
    message: &str,
    level_label: &str,
    busy: bool,
) -> egui::Response {
    status_pill(ui, level_label, level.color());
    if busy {
        ui.add(egui::Spinner::new().size(12.0));
    }
    let max_chars = 64usize;
    let display = if message.chars().count() > max_chars {
        truncate_middle(message, max_chars)
    } else {
        message.to_string()
    };
    let response = ui.colored_label(level.color(), display);
    // v3 #532: truncated messages keep full text on hover.
    if message.chars().count() > max_chars {
        response.on_hover_text(message)
    } else {
        response
    }
}

/// Nav item with optional keyboard digit hint for muscle-memory analysts.
pub fn nav_item(
    ui: &mut egui::Ui,
    selected: bool,
    label: &str,
    shortcut: Option<&str>,
    hover: Option<&str>,
) -> egui::Response {
    let text = if let Some(key) = shortcut {
        format!("{label}  {key}")
    } else {
        label.to_string()
    };
    let rich = if selected {
        egui::RichText::new(text).strong().color(colors::TEXT)
    } else {
        egui::RichText::new(text).color(colors::TEXT_MUTED)
    };
    let mut response = ui.selectable_label(selected, rich);
    // Selected: left accent bar for focus visibility (keyboard 1–7 nav / a11y).
    if selected {
        let rect = response.rect;
        ui.painter().rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(rect.left(), rect.top() + 2.0),
                egui::vec2(3.0, (rect.height() - 4.0).max(8.0)),
            ),
            1.0,
            colors::ACCENT,
        );
    }
    // v3 #901: language-aware hover from caller (no EN-only Keyboard Shortcut bleed).
    if let Some(tip) = hover {
        response = response.on_hover_text(tip);
    }
    response
}

/// Muted helper caption under a control (settings / forms).
pub fn helper_text(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).small().color(colors::TEXT_MUTED));
}

/// Section card frame for progressive disclosure blocks.
pub fn section_card<R>(
    ui: &mut egui::Ui,
    title: &str,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let mut result = None;
    egui::Frame::group(ui.style())
        .fill(colors::BG_ELEVATED)
        .stroke(egui::Stroke::new(1.0_f32, colors::BORDER))
        .rounding(egui::Rounding::same(6.0_f32))
        .inner_margin(egui::Margin::symmetric(12.0_f32, 10.0_f32))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(title).strong());
            ui.add_space(4.0);
            result = Some(add_contents(ui));
        });
    result.expect("section_card always sets result")
}

/// Fixed shell geometry for the IR workspace (#169 UX).
/// Layout structure is constant; the window minimum size matches the design so
/// chrome never reflows/wraps and every control remains fully visible.
pub const DESIGN_WIDTH: f32 = 1180.0;
pub const DESIGN_HEIGHT: f32 = 760.0;
/// Left navigation column width (normal density).
pub const NAV_WIDTH: f32 = 176.0;
/// Left navigation column width (compact density).
pub const NAV_WIDTH_COMPACT: f32 = 148.0;
/// Right log panel width (normal density).
pub const LOG_WIDTH: f32 = 300.0;
/// Right log panel width (compact density).
pub const LOG_WIDTH_COMPACT: f32 = 260.0;
/// Bottom status strip height.
pub const STATUS_HEIGHT: f32 = 30.0;
pub const STATUS_HEIGHT_COMPACT: f32 = 26.0;
/// Modal dialog design size (scroll inside for long lists; no chrome reflow).
pub const DIALOG_WIDTH: f32 = 780.0;
pub const DIALOG_HEIGHT: f32 = 520.0;

#[inline]
pub fn nav_width(compact: bool) -> f32 {
    if compact {
        NAV_WIDTH_COMPACT
    } else {
        NAV_WIDTH
    }
}

#[inline]
pub fn log_width(compact: bool) -> f32 {
    if compact {
        LOG_WIDTH_COMPACT
    } else {
        LOG_WIDTH
    }
}

#[inline]
pub fn status_height(compact: bool) -> f32 {
    if compact {
        STATUS_HEIGHT_COMPACT
    } else {
        STATUS_HEIGHT
    }
}

/// One fixed toolbar row: single-line, never wraps (#169/#170 UX).
/// Designed multi-row toolbars call this multiple times in a fixed sequence.
pub fn fixed_toolbar_row(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        add_contents(ui);
    });
}

/// Fixed-width KPI tile (dashboard). Width does not depend on window resize.
/// Findings queue column width (fixed two-pane).
pub const FINDINGS_QUEUE_WIDTH: f32 = 360.0;

/// Uniform scale-up when the window is larger than the design canvas.
/// Keeps layout structure fixed (no reflow/wrap); only DPI-like zoom (#170 UX).
/// Never scales below 1.0 — shrinking is blocked by DESIGN min window size.
pub fn design_zoom_factor(ctx: &egui::Context) -> f32 {
    // Use *physical* pixels so zoom does not feed back into the scale math.
    // points * current_ppp = physical; native_ppp is system DPI without our zoom.
    let (phys_w, phys_h) = ctx.input(|i| {
        let rect = i.screen_rect();
        let ppp = i.pixels_per_point().max(0.01);
        (rect.width() * ppp, rect.height() * ppp)
    });
    let native = ctx.native_pixels_per_point().unwrap_or(1.0).max(0.01);
    if phys_w <= 1.0 || phys_h <= 1.0 {
        return 1.0;
    }
    // Design canvas physical size at zoom_factor=1.0
    let design_phys_w = DESIGN_WIDTH * native;
    let design_phys_h = DESIGN_HEIGHT * native;
    let sx = phys_w / design_phys_w;
    let sy = phys_h / design_phys_h;
    // Only scale up; min window already prevents shrinking below design.
    // Cap avoids absurd zoom on extreme multi-monitor spans.
    sx.min(sy).clamp(1.0, 1.75)
}

/// Apply fixed-layout design zoom (call once per frame before painting chrome).
pub fn apply_design_zoom(ctx: &egui::Context) {
    let z = design_zoom_factor(ctx);
    if (ctx.zoom_factor() - z).abs() > 0.01 {
        ctx.set_zoom_factor(z);
    }
}
