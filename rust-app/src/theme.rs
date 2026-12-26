use egui::{Color32, Rounding, Stroke, Vec2, Visuals};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub surface_dim: Color32,
    pub card_bg: Color32,
    pub card_elevated: Color32,
    pub card_border: Color32,
    pub card_hover: Color32,
    pub card_bright: Color32,
    pub primary: Color32,
    pub primary_container: Color32,
    pub on_primary: Color32,
    pub text_main: Color32,
    pub text_muted: Color32,
    pub secondary_bg: Color32,
    pub secondary_border: Color32,
    pub error_red: Color32,
    pub error_bg: Color32,
    pub on_error: Color32,
    pub amber: Color32,
    pub amber_bg: Color32,
    pub amber_border: Color32,
    pub tertiary_purple: Color32,
    pub tertiary_purple_dark: Color32,
    pub purple_bg: Color32,
    pub active_cyan_bg: Color32,
    pub btn_default_bg: Color32,
    pub checkbox_border: Color32,
    pub entry_bg: Color32,
}

pub const DARK_PALETTE: Palette = Palette {
    bg: Color32::from_rgb(0x0b, 0x0e, 0x13),
    surface_dim: Color32::from_rgb(0x08, 0x0a, 0x0e),
    card_bg: Color32::from_rgb(0x13, 0x17, 0x1f),
    card_elevated: Color32::from_rgb(0x1a, 0x20, 0x2b),
    card_border: Color32::from_rgb(0x28, 0x33, 0x44),
    card_hover: Color32::from_rgb(0x21, 0x29, 0x36),
    card_bright: Color32::from_rgb(0x22, 0x2a, 0x38),
    primary: Color32::from_rgb(0xb8, 0xf2, 0xff),
    primary_container: Color32::from_rgb(0x00, 0xd9, 0xf5),
    on_primary: Color32::from_rgb(0x04, 0x1b, 0x22),
    text_main: Color32::from_rgb(0xea, 0xef, 0xf7),
    text_muted: Color32::from_rgb(0x8e, 0xa0, 0xb5),
    secondary_bg: Color32::from_rgb(0x28, 0x0d, 0x14),
    secondary_border: Color32::from_rgb(0xc8, 0x23, 0x48),
    error_red: Color32::from_rgb(0xff, 0x6b, 0x81),
    error_bg: Color32::from_rgb(0xa3, 0x16, 0x33),
    on_error: Color32::from_rgb(0xff, 0xf2, 0xf4),
    amber: Color32::from_rgb(0xff, 0xc2, 0x47),
    amber_bg: Color32::from_rgb(0x29, 0x1f, 0x0a),
    amber_border: Color32::from_rgb(0xc7, 0x8a, 0x18),
    tertiary_purple: Color32::from_rgb(0xdf, 0xa8, 0xff),
    tertiary_purple_dark: Color32::from_rgb(0x6e, 0x38, 0xa3),
    purple_bg: Color32::from_rgb(0x1b, 0x13, 0x27),
    active_cyan_bg: Color32::from_rgb(0x07, 0x2b, 0x36),
    btn_default_bg: Color32::from_rgb(0x1e, 0x25, 0x32),
    checkbox_border: Color32::from_rgb(0x52, 0x64, 0x7d),
    entry_bg: Color32::from_rgb(0x0b, 0x0e, 0x13),
};

pub const LIGHT_PALETTE: Palette = Palette {
    bg: Color32::from_rgb(0xf2, 0xf6, 0xfb),
    surface_dim: Color32::from_rgb(0xff, 0xff, 0xff),
    card_bg: Color32::from_rgb(0xff, 0xff, 0xff),
    card_elevated: Color32::from_rgb(0xf1, 0xf5, 0xf9),
    card_border: Color32::from_rgb(0xd4, 0xde, 0xea),
    card_hover: Color32::from_rgb(0xe8, 0xf0, 0xf8),
    card_bright: Color32::from_rgb(0x1e, 0x29, 0x3b),
    primary: Color32::from_rgb(0x02, 0x84, 0xc7),
    primary_container: Color32::from_rgb(0x02, 0x84, 0xc7),
    on_primary: Color32::from_rgb(0xff, 0xff, 0xff),
    text_main: Color32::from_rgb(0x0f, 0x17, 0x2a),
    text_muted: Color32::from_rgb(0x5c, 0x6d, 0x84),
    secondary_bg: Color32::from_rgb(0xfe, 0xf2, 0xf2),
    secondary_border: Color32::from_rgb(0xef, 0x44, 0x44),
    error_red: Color32::from_rgb(0xdc, 0x26, 0x26),
    error_bg: Color32::from_rgb(0xdc, 0x26, 0x26),
    on_error: Color32::from_rgb(0xff, 0xff, 0xff),
    amber: Color32::from_rgb(0xd9, 0x77, 0x06),
    amber_bg: Color32::from_rgb(0xff, 0xfb, 0xeb),
    amber_border: Color32::from_rgb(0xf5, 0x9e, 0x0b),
    tertiary_purple: Color32::from_rgb(0x7c, 0x3a, 0xed),
    tertiary_purple_dark: Color32::from_rgb(0xb8, 0xa3, 0xf8),
    purple_bg: Color32::from_rgb(0xf5, 0xf3, 0xff),
    active_cyan_bg: Color32::from_rgb(0xe0, 0xf2, 0xfe),
    btn_default_bg: Color32::from_rgb(0xe9, 0xef, 0xf5),
    checkbox_border: Color32::from_rgb(0x94, 0xa3, 0xb8),
    entry_bg: Color32::from_rgb(0xf8, 0xfa, 0xfc),
};

pub fn palette(is_dark: bool) -> Palette {
    if is_dark {
        DARK_PALETTE
    } else {
        LIGHT_PALETTE
    }
}

pub fn apply_visuals(ctx: &egui::Context, is_dark: bool) {
    let p = palette(is_dark);
    let mut visuals = if is_dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.override_text_color = Some(p.text_main);
    visuals.panel_fill = p.bg;
    visuals.window_fill = p.card_bg;
    visuals.extreme_bg_color = p.entry_bg;
    visuals.faint_bg_color = p.surface_dim;
    visuals.selection.bg_fill = p.primary_container;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.on_primary);

    visuals.widgets.noninteractive.bg_fill = p.card_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.card_border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_main);
    visuals.widgets.noninteractive.rounding = Rounding::same(8.0);

    // Stronger border on inactive widgets so checkboxes & inputs are crystal clear
    visuals.widgets.inactive.bg_fill = p.btn_default_bg;
    visuals.widgets.inactive.weak_bg_fill = p.btn_default_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.1_f32, p.checkbox_border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.2_f32, p.text_main);
    visuals.widgets.inactive.rounding = Rounding::same(7.0);

    visuals.widgets.hovered.bg_fill = p.card_hover;
    visuals.widgets.hovered.weak_bg_fill = p.card_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, p.primary_container);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.2_f32, p.primary);
    visuals.widgets.hovered.rounding = Rounding::same(7.0);

    visuals.widgets.active.bg_fill = p.active_cyan_bg;
    visuals.widgets.active.weak_bg_fill = p.active_cyan_bg;
    visuals.widgets.active.bg_stroke = Stroke::new(1.2_f32, p.primary_container);
    visuals.widgets.active.fg_stroke = Stroke::new(1.2_f32, p.primary_container);
    visuals.widgets.active.rounding = Rounding::same(7.0);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    style.spacing.interact_size.y = 26.0;
    ctx.set_style(style);
}
