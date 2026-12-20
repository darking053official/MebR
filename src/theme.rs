// src/theme.rs
use eframe::egui::{self, Color32, Rounding, Stroke, Style, Visuals};

pub mod colors {
    use eframe::egui::Color32;
    pub const PRIMARY: Color32    = Color32::from_rgb(0x2E, 0x7D, 0x32);
    pub const PRIMARY_LT: Color32 = Color32::from_rgb(0x4C, 0xAF, 0x50);
    pub const ACCENT: Color32     = Color32::from_rgb(0xFF, 0x6B, 0x35);
    pub const WARN: Color32       = Color32::from_rgb(0xFF, 0xC1, 0x07);
    pub const DANGER: Color32     = Color32::from_rgb(0xF4, 0x43, 0x36);
    pub const INFO: Color32       = Color32::from_rgb(0x21, 0x96, 0xF3);
    pub const TEXT: Color32       = Color32::from_rgb(0xE0, 0xE0, 0xE0);
    pub const TEXT_DIM: Color32   = Color32::from_rgb(0x9E, 0x9E, 0x9E);
    pub const SURFACE: Color32    = Color32::from_rgb(0x1E, 0x1E, 0x1E);
    pub const BORDER: Color32     = Color32::from_rgb(0x33, 0x33, 0x33);
}

pub fn apply(ctx: &egui::Context) {
    let mut style = Style::default();
    let mut visuals = Visuals::dark();

    let bg         = Color32::from_rgb(0x12, 0x12, 0x12);
    let surface    = Color32::from_rgb(0x1E, 0x1E, 0x1E);
    let surface2   = Color32::from_rgb(0x2A, 0x2A, 0x2A);
    let border     = Color32::from_rgb(0x33, 0x33, 0x33);
    let text       = Color32::from_rgb(0xE0, 0xE0, 0xE0);
    let text_dim   = Color32::from_rgb(0x9E, 0x9E, 0x9E);
    let primary    = Color32::from_rgb(0x2E, 0x7D, 0x32);
    let primary_lt = Color32::from_rgb(0x4C, 0xAF, 0x50);

    visuals.panel_fill = bg;
    visuals.window_fill = surface;
    visuals.extreme_bg_color = surface2;
    visuals.faint_bg_color = surface2;
    visuals.override_text_color = Some(text);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, border);
    visuals.widgets.inactive.bg_fill = surface2;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, text_dim);
    visuals.widgets.hovered.bg_fill = primary;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.bg_fill = primary_lt;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.selection.bg_fill = primary;
    visuals.selection.stroke = Stroke::new(1.0, primary_lt);

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(16.0, 8.0);

    style.visuals.widgets.inactive.rounding = Rounding::same(6.0);
    style.visuals.widgets.hovered.rounding = Rounding::same(6.0);
    style.visuals.widgets.active.rounding = Rounding::same(6.0);
    style.visuals.window_rounding = Rounding::same(12.0);

    ctx.set_style(style);
}
