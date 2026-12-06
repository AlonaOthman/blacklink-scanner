//! Enterprise IR desktop palette (dark SOC console).
//!
//! Goals: high-density readability, clear severity semantics, calm neutrals.
//! Density modes pair with resource-aware repaint policy in `crate::resource`.

use eframe::egui;

/// Enterprise IR desktop palette (dark SOC console).
/// Goals: high-density readability, clear severity semantics, calm neutrals.
pub mod colors {
    use eframe::egui::Color32;

    pub const BG_WINDOW: Color32 = Color32::from_rgb(16, 20, 26);
    pub const BG_PANEL: Color32 = Color32::from_rgb(20, 25, 32);
    pub const BG_EXTREME: Color32 = Color32::from_rgb(11, 14, 19);
    pub const BG_ELEVATED: Color32 = Color32::from_rgb(28, 34, 43);
    pub const BG_HOVER: Color32 = Color32::from_rgb(38, 48, 60);
    pub const BG_ACTIVE: Color32 = Color32::from_rgb(24, 72, 120);

    pub const BORDER: Color32 = Color32::from_rgb(48, 58, 72);
    pub const BORDER_STRONG: Color32 = Color32::from_rgb(70, 86, 108);

    pub const TEXT: Color32 = Color32::from_rgb(226, 232, 240);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);
    pub const TEXT_FAINT: Color32 = Color32::from_rgb(100, 116, 139);

    pub const ACCENT: Color32 = Color32::from_rgb(56, 139, 253);
    #[allow(dead_code)] // reserved for elevated selection chrome
    pub const ACCENT_SOFT: Color32 = Color32::from_rgb(30, 64, 110);

    pub const SUCCESS: Color32 = Color32::from_rgb(63, 185, 80);
    pub const WARNING: Color32 = Color32::from_rgb(210, 153, 34);
    pub const ERROR: Color32 = Color32::from_rgb(248, 81, 73);
    pub const INFO: Color32 = Color32::from_rgb(88, 166, 255);
    pub const BUSY: Color32 = Color32::from_rgb(163, 113, 247);

    pub const SEV_CRITICAL: Color32 = Color32::from_rgb(255, 77, 79);
    pub const SEV_HIGH: Color32 = Color32::from_rgb(255, 122, 69);
    pub const SEV_MEDIUM: Color32 = Color32::from_rgb(250, 173, 20);
    pub const SEV_LOW: Color32 = Color32::from_rgb(22, 119, 255);
}

/// Semantic status level for status bar / toasts (enterprise analyst feedback).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusLevel {
    #[default]
    Info,
    Success,
    Warning,
    Error,
    Busy,
}

impl StatusLevel {
    pub fn color(self) -> egui::Color32 {
        match self {
            StatusLevel::Info => colors::INFO,
            StatusLevel::Success => colors::SUCCESS,
            StatusLevel::Warning => colors::WARNING,
            StatusLevel::Error => colors::ERROR,
            StatusLevel::Busy => colors::BUSY,
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            StatusLevel::Info => "信息",
            StatusLevel::Success => "成功",
            StatusLevel::Warning => "警告",
            StatusLevel::Error => "错误",
            StatusLevel::Busy => "进行中",
        }
    }

    pub fn label_en(self) -> &'static str {
        match self {
            StatusLevel::Info => "Info",
            StatusLevel::Success => "Success",
            StatusLevel::Warning => "Warning",
            StatusLevel::Error => "Error",
            StatusLevel::Busy => "Working",
        }
    }
}

pub fn apply_security_theme(ctx: &egui::Context) {
    ctx.style_mut(|style| {
        style.wrap_mode = Some(egui::TextWrapMode::Extend);
    });

    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = colors::BG_WINDOW;
    visuals.panel_fill = colors::BG_PANEL;
    visuals.extreme_bg_color = colors::BG_EXTREME;
    visuals.faint_bg_color = colors::BG_ELEVATED;
    visuals.code_bg_color = colors::BG_EXTREME;
    visuals.override_text_color = Some(colors::TEXT);
    visuals.hyperlink_color = colors::ACCENT;
    visuals.warn_fg_color = colors::WARNING;
    visuals.error_fg_color = colors::ERROR;
    visuals.selection.bg_fill = colors::BG_ACTIVE;
    // High-contrast selection / keyboard focus affordance (SOC a11y).
    visuals.selection.stroke = egui::Stroke::new(2.0_f32, colors::ACCENT);

    visuals.widgets.noninteractive.bg_fill = colors::BG_PANEL;
    visuals.widgets.noninteractive.weak_bg_fill = colors::BG_ELEVATED;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, colors::BORDER);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, colors::TEXT_MUTED);

    visuals.widgets.inactive.bg_fill = colors::BG_ELEVATED;
    visuals.widgets.inactive.weak_bg_fill = colors::BG_ELEVATED;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, colors::BORDER);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, colors::TEXT);

    visuals.widgets.hovered.bg_fill = colors::BG_HOVER;
    visuals.widgets.hovered.weak_bg_fill = colors::BG_HOVER;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, colors::BORDER_STRONG);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, colors::TEXT);

    visuals.widgets.active.bg_fill = colors::BG_ACTIVE;
    visuals.widgets.active.weak_bg_fill = colors::BG_ACTIVE;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(2.0_f32, colors::ACCENT);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, colors::TEXT);

    visuals.widgets.open.bg_fill = colors::BG_ELEVATED;
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, colors::ACCENT);

    visuals.window_stroke = egui::Stroke::new(1.0_f32, colors::BORDER);
    visuals.window_rounding = egui::Rounding::same(8.0_f32);
    visuals.menu_rounding = egui::Rounding::same(6.0_f32);
    visuals.widgets.noninteractive.rounding = egui::Rounding::same(4.0_f32);
    visuals.widgets.inactive.rounding = egui::Rounding::same(4.0_f32);
    visuals.widgets.hovered.rounding = egui::Rounding::same(4.0_f32);
    visuals.widgets.active.rounding = egui::Rounding::same(4.0_f32);
    visuals.widgets.open.rounding = egui::Rounding::same(4.0_f32);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.indent = 18.0;
    style.spacing.window_margin = egui::Margin::same(10.0_f32);
    style.interaction.tooltip_delay = 0.35;
    style.visuals = ctx.style().visuals.clone();
    ctx.set_style(style);
}

pub fn setup_custom_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    // Prefer common CJK-capable system fonts on Windows/Linux when available.
    let candidates = [
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\msyhbd.ttc",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\simsun.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("cjk".to_owned(), egui::FontData::from_owned(bytes).into());
            if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                family.insert(0, "cjk".to_owned());
            }
            if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                family.push("cjk".to_owned());
            }
            break;
        }
    }
    ctx.set_fonts(fonts);
}

/// Density modes for SOC large-screen vs laptop IR workstations.
pub fn apply_density(ctx: &egui::Context, compact: bool) {
    let mut style = (*ctx.style()).clone();
    if compact {
        style.spacing.item_spacing = egui::vec2(4.0, 3.0);
        style.spacing.button_padding = egui::vec2(6.0, 3.0);
        style.spacing.indent = 12.0;
        style.spacing.window_margin = egui::Margin::same(6.0_f32);
        style.text_styles.insert(
            egui::TextStyle::Body,
            egui::FontId::new(13.0, egui::FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::new(13.0, egui::FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Small,
            egui::FontId::new(11.0, egui::FontFamily::Proportional),
        );
    } else {
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.indent = 18.0;
        style.spacing.window_margin = egui::Margin::same(10.0_f32);
        style.text_styles.insert(
            egui::TextStyle::Body,
            egui::FontId::new(14.0, egui::FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::new(14.0, egui::FontFamily::Proportional),
        );
        style.text_styles.insert(
            egui::TextStyle::Small,
            egui::FontId::new(12.0, egui::FontFamily::Proportional),
        );
    }
    ctx.set_style(style);
}
