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
    pub entry_bg: Color32,
}

pub const DARK_PALETTE: Palette = Palette {
    bg: Color32::from_rgb(0x0d, 0x10, 0x15),
    surface_dim: Color32::from_rgb(0x09, 0x0b, 0x0f),
    card_bg: Color32::from_rgb(0x15, 0x19, 0x21),
    card_elevated: Color32::from_rgb(0x1c, 0x21, 0x2b),
    card_border: Color32::from_rgb(0x28, 0x33, 0x42),
    card_hover: Color32::from_rgb(0x23, 0x2a, 0x36),
    card_bright: Color32::from_rgb(0x2b, 0x32, 0x3f),
    primary: Color32::from_rgb(0xb8, 0xf2, 0xff),
    primary_container: Color32::from_rgb(0x00, 0xd9, 0xf5),
    on_primary: Color32::from_rgb(0x04, 0x1b, 0x22),
    text_main: Color32::from_rgb(0xe8, 0xed, 0xf5),
    text_muted: Color32::from_rgb(0x8e, 0xa0, 0xb5),
    secondary_bg: Color32::from_rgb(0x27, 0x0d, 0x14),
    secondary_border: Color32::from_rgb(0xc8, 0x23, 0x48),
    error_red: Color32::from_rgb(0xff, 0x6b, 0x81),
    error_bg: Color32::from_rgb(0x9e, 0x15, 0x30),
    on_error: Color32::from_rgb(0xff, 0xf0, 0xf2),
    amber: Color32::from_rgb(0xff, 0xc2, 0x47),
    amber_bg: Color32::from_rgb(0x2b, 0x21, 0x0b),
    amber_border: Color32::from_rgb(0xc7, 0x8a, 0x18),
    tertiary_purple: Color32::from_rgb(0xdf, 0xa8, 0xff),
    tertiary_purple_dark: Color32::from_rgb(0x6b, 0x2d, 0x99),
    purple_bg: Color32::from_rgb(0x1e, 0x14, 0x2b),
    active_cyan_bg: Color32::from_rgb(0x07, 0x2a, 0x35),
    btn_default_bg: Color32::from_rgb(0x1e, 0x25, 0x30),
    entry_bg: Color32::from_rgb(0x0b, 0x0e, 0x13),
};

pub const LIGHT_PALETTE: Palette = Palette {
    bg: Color32::from_rgb(0xf4, 0xf7, 0xfb),
    surface_dim: Color32::from_rgb(0xff, 0xff, 0xff),
    card_bg: Color32::from_rgb(0xff, 0xff, 0xff),
    card_elevated: Color32::from_rgb(0xf1, 0xf5, 0xf9),
    card_border: Color32::from_rgb(0xd8, 0xe1, 0xec),
    card_hover: Color32::from_rgb(0xe8, 0xf0, 0xf8),
    card_bright: Color32::from_rgb(0x1e, 0x29, 0x3b),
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
    amber: Color32::from_rgb(0xd9, 0x77, 0x06),
    amber_bg: Color32::from_rgb(0xff, 0xfb, 0xeb),
    amber_border: Color32::from_rgb(0xf5, 0x9e, 0x0b),
    tertiary_purple: Color32::from_rgb(0x7c, 0x3a, 0xed),
    tertiary_purple_dark: Color32::from_rgb(0xc4, 0xb5, 0xfd),
    purple_bg: Color32::from_rgb(0xf5, 0xf3, 0xff),
    active_cyan_bg: Color32::from_rgb(0xe0, 0xf2, 0xfe),
    btn_default_bg: Color32::from_rgb(0xeb, 0xf0, 0xf5),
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

    visuals.widgets.inactive.bg_fill = p.btn_default_bg;
    visuals.widgets.inactive.weak_bg_fill = p.btn_default_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.card_border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_main);
    visuals.widgets.inactive.rounding = Rounding::same(8.0);

    visuals.widgets.hovered.bg_fill = p.card_hover;
    visuals.widgets.hovered.weak_bg_fill = p.card_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.primary_container);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.primary);
    visuals.widgets.hovered.rounding = Rounding::same(8.0);

    visuals.widgets.active.bg_fill = p.active_cyan_bg;
    visuals.widgets.active.weak_bg_fill = p.active_cyan_bg;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.primary_container);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.primary_container);
    visuals.widgets.active.rounding = Rounding::same(8.0);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    style.spacing.interact_size.y = 28.0;
    ctx.set_style(style);
}
