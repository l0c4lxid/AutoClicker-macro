use egui::{Color32, Rounding, Stroke, Visuals};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub surface_dim: Color32,
    pub card_bg: Color32,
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
    pub tertiary_purple: Color32,
    pub tertiary_purple_dark: Color32,
    pub active_cyan_bg: Color32,
    pub btn_default_bg: Color32,
    pub entry_bg: Color32,
}

pub const DARK_PALETTE: Palette = Palette {
    bg: Color32::from_rgb(0x11, 0x13, 0x17),
    surface_dim: Color32::from_rgb(0x0c, 0x0e, 0x12),
    card_bg: Color32::from_rgb(0x1e, 0x20, 0x24),
    card_border: Color32::from_rgb(0x3b, 0x49, 0x4c),
    card_hover: Color32::from_rgb(0x28, 0x2a, 0x2e),
    card_bright: Color32::from_rgb(0x37, 0x39, 0x3e),
    primary: Color32::from_rgb(0xc3, 0xf5, 0xff),
    primary_container: Color32::from_rgb(0x00, 0xe5, 0xff),
    on_primary: Color32::from_rgb(0x00, 0x1f, 0x24),
    text_main: Color32::from_rgb(0xe2, 0xe2, 0xe8),
    text_muted: Color32::from_rgb(0xba, 0xc9, 0xcc),
    secondary_bg: Color32::from_rgb(0x2a, 0x08, 0x0c),
    secondary_border: Color32::from_rgb(0xc7, 0x00, 0x3a),
    error_red: Color32::from_rgb(0xff, 0xb4, 0xab),
    error_bg: Color32::from_rgb(0x93, 0x00, 0x0a),
    on_error: Color32::from_rgb(0xff, 0xb4, 0xab),
    tertiary_purple: Color32::from_rgb(0xec, 0xb2, 0xff),
    tertiary_purple_dark: Color32::from_rgb(0x74, 0x00, 0x9f),
    active_cyan_bg: Color32::from_rgb(0x00, 0x2b, 0x33),
    btn_default_bg: Color32::from_rgb(0x33, 0x35, 0x39),
    entry_bg: Color32::from_rgb(0x0c, 0x0e, 0x12),
};

pub const LIGHT_PALETTE: Palette = Palette {
    bg: Color32::from_rgb(0xf8, 0xfa, 0xfc),
    surface_dim: Color32::from_rgb(0xff, 0xff, 0xff),
    card_bg: Color32::from_rgb(0xff, 0xff, 0xff),
    card_border: Color32::from_rgb(0xcb, 0xd5, 0xe1),
    card_hover: Color32::from_rgb(0xf1, 0xf5, 0xf9),
    card_bright: Color32::from_rgb(0x33, 0x41, 0x55),
    primary: Color32::from_rgb(0x02, 0x84, 0xc7),
    primary_container: Color32::from_rgb(0x02, 0x84, 0xc7),
    on_primary: Color32::from_rgb(0xff, 0xff, 0xff),
    text_main: Color32::from_rgb(0x0f, 0x17, 0x2a),
    text_muted: Color32::from_rgb(0x64, 0x74, 0x8b),
    secondary_bg: Color32::from_rgb(0xfe, 0xf2, 0xf2),
    secondary_border: Color32::from_rgb(0xfc, 0xa5, 0xa5),
    error_red: Color32::from_rgb(0xdc, 0x26, 0x26),
    error_bg: Color32::from_rgb(0xdc, 0x26, 0x26),
    on_error: Color32::from_rgb(0xff, 0xff, 0xff),
    tertiary_purple: Color32::from_rgb(0x7e, 0x22, 0xce),
    tertiary_purple_dark: Color32::from_rgb(0xc0, 0x84, 0xfc),
    active_cyan_bg: Color32::from_rgb(0xe0, 0xf2, 0xfe),
    btn_default_bg: Color32::from_rgb(0xe2, 0xe8, 0xf0),
    entry_bg: Color32::from_rgb(0xff, 0xff, 0xff),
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
    visuals.widgets.noninteractive.rounding = Rounding::same(6.0);

    visuals.widgets.inactive.bg_fill = p.btn_default_bg;
    visuals.widgets.inactive.weak_bg_fill = p.btn_default_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.card_border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_main);
    visuals.widgets.inactive.rounding = Rounding::same(6.0);

    visuals.widgets.hovered.bg_fill = p.card_hover;
    visuals.widgets.hovered.weak_bg_fill = p.card_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.primary_container);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.primary);
    visuals.widgets.hovered.rounding = Rounding::same(6.0);

    visuals.widgets.active.bg_fill = p.active_cyan_bg;
    visuals.widgets.active.weak_bg_fill = p.active_cyan_bg;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.primary_container);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.primary_container);
    visuals.widgets.active.rounding = Rounding::same(6.0);

    ctx.set_visuals(visuals);
}
