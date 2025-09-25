use egui::{style::Visuals, Color32, RichText};

// 主题色彩定义 (完全保留您的设计)
pub const PRIMARY_GREEN: Color32 = Color32::from_rgb(34, 139, 34);
pub const LIGHT_GREEN: Color32 = Color32::from_rgb(144, 238, 144);
pub const DARK_GREEN: Color32 = Color32::from_rgb(0, 100, 0);
pub const WHITE: Color32 = Color32::WHITE;
pub const LIGHT_GRAY: Color32 = Color32::from_rgb(245, 245, 245);
pub const MEDIUM_GRAY: Color32 = Color32::from_rgb(200, 200, 200);
pub const DARK_GRAY: Color32 = Color32::from_rgb(100, 100, 100);
pub const RED: Color32 = Color32::from_rgb(220, 20, 60);
pub const BLUE: Color32 = Color32::from_rgb(30, 144, 255);

// 成功和错误色彩
pub const SUCCESS_COLOR: Color32 = PRIMARY_GREEN;
pub const ERROR_COLOR: Color32 = RED;
pub const WARNING_COLOR: Color32 = Color32::from_rgb(255, 165, 0);
pub const INFO_COLOR: Color32 = BLUE;

// 背景色彩
pub const BACKGROUND_COLOR: Color32 = WHITE;
pub const PANEL_BACKGROUND: Color32 = LIGHT_GRAY;
pub const BUTTON_BACKGROUND: Color32 = PRIMARY_GREEN;
pub const BUTTON_HOVER: Color32 = DARK_GREEN;

/// 应用统一的UI样式
pub fn apply_custom_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    let visuals = &mut style.visuals;

    // 使用浅色主题作为基础
    *visuals = Visuals::light();

    // --- 【API修复】设置全局文本颜色 ---
    // 旧API `visuals.text_color = ...` 已被移除
    // 新API使用 `override_text_color`
    visuals.override_text_color = Some(Color32::BLACK);

    // 设置按钮样式
    let widget_visuals = &mut visuals.widgets;
    widget_visuals.inactive.bg_fill = BUTTON_BACKGROUND;
    widget_visuals.inactive.fg_stroke.color = Color32::BLACK;
    widget_visuals.hovered.bg_fill = BUTTON_HOVER;
    widget_visuals.hovered.fg_stroke.color = Color32::BLACK;
    widget_visuals.active.bg_fill = DARK_GREEN;
    widget_visuals.active.fg_stroke.color = Color32::BLACK;

    // 设置面板样式
    visuals.panel_fill = PANEL_BACKGROUND;
    visuals.window_fill = BACKGROUND_COLOR;

    // 设置进度条等选中项的样式
    visuals.selection.bg_fill = PRIMARY_GREEN;

    // 设置圆角
    widget_visuals.inactive.rounding = egui::Rounding::same(6.0);
    widget_visuals.hovered.rounding = egui::Rounding::same(6.0);
    widget_visuals.active.rounding = egui::Rounding::same(6.0);

    ctx.set_style(style);
}

// --- 文本样式函数 (完全保留您的设计) ---
pub fn success_text(text: &str) -> RichText {
    RichText::new(text).color(SUCCESS_COLOR).strong()
}

pub fn error_text(text: &str) -> RichText {
    RichText::new(text).color(ERROR_COLOR).strong()
}

pub fn warning_text(text: &str) -> RichText {
    RichText::new(text).color(WARNING_COLOR).strong()
}

pub fn info_text(text: &str) -> RichText {
    RichText::new(text).color(INFO_COLOR)
}

pub fn heading_text(text: &str) -> RichText {
    RichText::new(text).size(20.0).color(PRIMARY_GREEN).strong()
}

pub fn subheading_text(text: &str) -> RichText {
    RichText::new(text).size(16.0).strong()
}

pub fn emphasis_text(text: &str) -> RichText {
    RichText::new(text).strong()
}
