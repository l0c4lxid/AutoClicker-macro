use crate::config::AppConfig;
use crate::engine::{AutoClickerEngine, EngineState, RunSettings};
use crate::icons::{draw_icon, icon_button, Icon};
use crate::listeners::GlobalInputListeners;
use crate::sound::{play_sound, SoundEvent};
use crate::theme::{apply_visuals, palette, Palette};
use egui::{
    Align, Align2, Button, Color32, ColorImage, ComboBox, FontId, Frame, Layout, Margin,
    ProgressBar, Rect, RichText, Rounding, Sense, Stroke, TextureHandle, TextureOptions, UiBuilder,
    Vec2,
};
use std::sync::{Arc, Mutex};

const APP_ICON_PNG: &[u8] = include_bytes!("../../assets/icon.png");
const MAX_CONTENT_WIDTH: f32 = 1100.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Dashboard,
    AntiCheat,
    Presets,
    Settings,
}

pub struct StealthClickerApp {
    config: AppConfig,
    shared_config: Arc<Mutex<AppConfig>>,
    engine: AutoClickerEngine,
    listeners: GlobalInputListeners,
    last_error: Arc<Mutex<Option<String>>>,
    current_tab: Tab,
    last_applied_dark: Option<bool>,
    last_applied_title: String,
    logo_texture: Option<TextureHandle>,
}

impl StealthClickerApp {
    pub fn new(cc: &eframe::CreationContext<'_>, config: AppConfig) -> Self {
        let engine = AutoClickerEngine::new();
        engine.set_egui_ctx(cc.egui_ctx.clone());

        let shared_config = Arc::new(Mutex::new(config.clone()));
        let last_error = Arc::new(Mutex::new(None));
        let listeners = GlobalInputListeners::start(
            engine.clone(),
            Arc::clone(&shared_config),
            Arc::clone(&last_error),
        );

        let logo_texture = load_logo_texture(&cc.egui_ctx);
        apply_visuals(&cc.egui_ctx, config.is_dark_mode);
        let initial_title = config.window_title();

        Self {
            config,
            shared_config,
            engine,
            listeners,
            last_error,
            current_tab: Tab::Dashboard,
            last_applied_dark: None,
            last_applied_title: initial_title,
            logo_texture,
        }
    }

    fn sync_and_save_config(&mut self, ctx: &egui::Context) {
        if let Ok(mut guard) = self.shared_config.lock() {
            *guard = self.config.clone();
        }
        self.config.save();

        let new_title = self.config.window_title();
        if new_title != self.last_applied_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(new_title.clone()));
            self.last_applied_title = new_title;
        }
    }

    fn toggle_from_ui_button(&mut self) {
        if self.engine.is_active() {
            self.engine.stop();
            return;
        }

        match self.config.parsed_interval_ms() {
            Ok(interval_ms) => {
                if let Ok(mut err) = self.last_error.lock() {
                    *err = None;
                }
                let min_ui_delay =
                    if self.config.action_mode == "Mouse" && self.config.click_type == "Left" {
                        500
                    } else {
                        250
                    };
                let start_delay_ms = self.config.start_delay_ms.max(min_ui_delay);

                self.engine.toggle(RunSettings {
                    interval_ms,
                    start_delay_ms,
                    click_type: self.config.effective_click_type(),
                    human_mode: self.config.human_mode,
                    sendinput_mode: self.config.sendinput_mode,
                    sound_enabled: self.config.sound_enabled,
                    anime_voice: self.config.use_anime_voice(),
                    sound_volume: self.config.sound_volume,
                });
            }
            Err(msg) => {
                if let Ok(mut err) = self.last_error.lock() {
                    *err = Some(msg);
                }
            }
        }
    }

    fn card_frame(p: Palette) -> Frame {
        Frame::none()
            .fill(p.card_bg)
            .stroke(Stroke::new(1.0_f32, p.card_border))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::symmetric(16.0, 14.0))
    }

    fn render_sidebar(&mut self, ctx: &egui::Context, p: Palette) {
        let mut config_changed = false;
        let state = self.engine.state();

        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(236.0)
            .frame(
                Frame::none()
                    .fill(p.surface_dim)
                    .stroke(Stroke::new(1.0_f32, p.card_border))
                    .inner_margin(Margin::symmetric(14.0, 18.0)),
            )
            .show(ctx, |ui| {
                // Brand Header
                ui.horizontal(|ui| {
                    if let Some(tex) = &self.logo_texture {
                        ui.add(
                            egui::Image::new(tex)
                                .fit_to_exact_size(Vec2::new(38.0, 38.0))
                                .rounding(Rounding::same(8.0)),
                        );
                        ui.add_space(4.0);
                    }
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(
                            RichText::new("STEALTH")
                                .size(17.0)
                                .strong()
                                .color(p.primary_container),
                        );
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.label(
                                RichText::new("CLICKER PRO")
                                    .size(10.5)
                                    .strong()
                                    .color(p.text_muted),
                            );
                            Frame::none()
                                .fill(p.active_cyan_bg)
                                .stroke(Stroke::new(0.8_f32, p.primary_container.gamma_multiply(0.5)))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(Margin::symmetric(5.0, 1.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("v4.2")
                                            .size(9.5)
                                            .strong()
                                            .color(p.primary_container),
                                    );
                                });
                        });
                    });
                });

                ui.add_space(20.0);
                ui.label(
                    RichText::new("NAVIGATION")
                        .size(10.0)
                        .strong()
                        .color(p.text_muted),
                );
                ui.add_space(6.0);

                // Navigation Tabs with crisp vector icons
                let nav_items = [
                    (Tab::Dashboard, Icon::Dashboard, "Dashboard", "Live control & timing"),
                    (Tab::AntiCheat, Icon::Shield, "Anti-Cheat & Voice", "Stealth & Anime SFX"),
                    (Tab::Presets, Icon::Bolt, "Speed Presets", "One-click profiles"),
                    (Tab::Settings, Icon::Gear, "System Info", "Hotkeys & defaults"),
                ];

                for (tab, icon, title, subtitle) in nav_items {
                    let selected = self.current_tab == tab;
                    let fill = if selected {
                        p.active_cyan_bg
                    } else {
                        Color32::TRANSPARENT
                    };
                    let border = if selected {
                        Stroke::new(1.0_f32, p.primary_container)
                    } else {
                        Stroke::NONE
                    };
                    let icon_col = if selected {
                        p.primary_container
                    } else {
                        p.text_muted
                    };

                    let inner = Frame::none()
                        .fill(fill)
                        .stroke(border)
                        .rounding(Rounding::same(8.0))
                        .inner_margin(Margin::symmetric(11.0, 9.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                draw_icon(ui, icon, 17.0, icon_col);
                                ui.add_space(4.0);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    ui.label(
                                        RichText::new(title).size(13.0).strong().color(
                                            if selected {
                                                p.primary_container
                                            } else {
                                                p.text_main
                                            },
                                        ),
                                    );
                                    ui.label(
                                        RichText::new(subtitle).size(10.5).color(p.text_muted),
                                    );
                                });
                            });
                        });

                    let resp = inner.response.interact(Sense::click());
                    if resp.hovered() && !selected {
                        ui.painter().rect_stroke(
                            inner.response.rect,
                            Rounding::same(8.0),
                            Stroke::new(1.0_f32, p.card_border),
                        );
                    }
                    if resp.clicked() {
                        self.current_tab = tab;
                    }
                    if resp.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    ui.add_space(4.0);
                }

                // Push footer cleanly to bottom using top-down layout (no bottom_up inflation!)
                let footer_est_h = 184.0_f32;
                let spacer = (ui.available_height() - footer_est_h).max(16.0);
                ui.add_space(spacer);

                // Compact live status card (never overlaps even for long hotkey names!)
                let (dot_col, badge_bg, status_lbl) = match state {
                    EngineState::Running => (p.primary_container, p.active_cyan_bg, "ACTIVE"),
                    EngineState::Starting => (p.amber, p.amber_bg, "STARTING..."),
                    EngineState::Stopped => (p.error_red, p.card_bg, "STANDBY"),
                };
                Frame::none()
                    .fill(badge_bg)
                    .stroke(Stroke::new(1.0_f32, p.card_border))
                    .rounding(Rounding::same(8.0))
                    .inner_margin(Margin::symmetric(11.0, 9.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 5.0;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            paint_status_dot(ui, dot_col, state != EngineState::Stopped);
                            ui.label(
                                RichText::new(status_lbl)
                                    .size(11.5)
                                    .strong()
                                    .color(dot_col),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            draw_icon(ui, Icon::Key, 12.0, p.text_muted);
                            ui.label(RichText::new("Hotkey").size(10.5).color(p.text_muted));
                        });
                        Frame::none()
                            .fill(p.card_elevated)
                            .stroke(Stroke::new(0.8_f32, p.card_border))
                            .rounding(Rounding::same(5.0))
                            .inner_margin(Margin::symmetric(7.0, 3.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(&self.config.hotkey)
                                        .monospace()
                                        .size(10.5)
                                        .strong()
                                        .color(p.primary),
                                );
                            });
                    });

                ui.add_space(8.0);

                let (theme_icon, toggle_txt) = if self.config.is_dark_mode {
                    (Icon::Sun, "Switch to Light Mode")
                } else {
                    (Icon::Moon, "Switch to Dark Mode")
                };
                if icon_button(
                    ui,
                    theme_icon,
                    15.0,
                    toggle_txt,
                    12.0,
                    p.btn_default_bg,
                    Stroke::new(1.0_f32, p.card_border),
                    p.text_main,
                    Rounding::same(8.0),
                    Vec2::new(ui.available_width(), 34.0),
                )
                .clicked()
                {
                    self.config.is_dark_mode = !self.config.is_dark_mode;
                    config_changed = true;
                }

                ui.add_space(8.0);

                let os_label = if cfg!(windows) {
                    "Rust Native • Win32 API"
                } else if cfg!(target_os = "linux") {
                    "Rust Native • Linux"
                } else {
                    "Rust Native"
                };
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    draw_icon(ui, Icon::Cpu, 13.0, p.text_muted);
                    ui.label(RichText::new(os_label).size(10.5).color(p.text_muted));
                });
            });

        if config_changed {
            self.sync_and_save_config(ctx);
        }
    }

    fn render_dashboard(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let mut config_changed = false;
        let state = self.engine.state();
        let countdown = self.engine.countdown_progress();

        // Top Header with exact right-edge pinning (zero overlap!)
        let panic_pill_text = format!("PANIC BREAK: [ {} ]", self.config.emergency_key);
        split_row(
            ui,
            190.0,
            12.0,
            46.0,
            |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        RichText::new("Command Dashboard")
                            .size(21.0)
                            .strong()
                            .color(p.text_main),
                    );
                    ui.label(
                        RichText::new(
                            "Precision macro automation with human jitter & anime voice cues",
                        )
                        .size(12.0)
                        .color(p.text_muted),
                    );
                });
            },
            |ui| {
                let pill_galley_w = ui.fonts(|f| {
                    f.layout_no_wrap(
                        panic_pill_text.clone(),
                        FontId::proportional(10.5),
                        p.error_red,
                    )
                    .size()
                    .x
                });
                let pill_w = (pill_galley_w + 48.0).max(146.0);
                let (pill_rect, _) =
                    ui.allocate_exact_size(Vec2::new(pill_w, 28.0), Sense::hover());
                ui.painter().rect(
                    pill_rect,
                    Rounding::same(14.0),
                    p.secondary_bg,
                    Stroke::new(1.0_f32, p.secondary_border),
                );
                let mut pill_ui = ui.new_child(
                    UiBuilder::new()
                        .max_rect(pill_rect.shrink2(Vec2::new(10.0, 0.0)))
                        .layout(Layout::left_to_right(Align::Center)),
                );
                pill_ui.spacing_mut().item_spacing.x = 6.0;
                draw_icon(&mut pill_ui, Icon::Warning, 13.0, p.error_red);
                pill_ui.label(
                    RichText::new(&panic_pill_text)
                        .size(10.5)
                        .strong()
                        .color(p.error_red),
                );
            },
        );
        ui.add_space(12.0);

        // A. HERO STATUS & TELEMETRY CARD (bulletproof horizontal split!)
        let (hero_bg, hero_border, dot_color, title_text, subtitle_text) = match state {
            EngineState::Running => (
                p.active_cyan_bg,
                p.primary_container,
                p.primary_container,
                "ENGINE RUNNING".to_string(),
                format!(
                    "Firing {} every ~{} ms • Press [{}] or [ESC] to stop",
                    self.target_summary(),
                    self.config.interval_ms,
                    self.config.hotkey
                ),
            ),
            EngineState::Starting => {
                let rem = countdown.map(|(s, _)| s).unwrap_or(0.0);
                (
                    p.amber_bg,
                    p.amber_border,
                    p.amber,
                    format!("STARTING IN {:.1}s", rem),
                    "Move your cursor to the target window now — press ESC or Cancel to abort"
                        .to_string(),
                )
            }
            EngineState::Stopped => (
                p.card_bg,
                p.card_border,
                p.error_red,
                "ENGINE READY".to_string(),
                format!(
                    "Press [{}] anywhere or click Start ({:.1}s grace delay before clicking)",
                    self.config.hotkey,
                    self.config.start_delay_ms as f64 / 1000.0
                ),
            ),
        };

        let cps_str = self
            .config
            .parsed_interval_ms()
            .map(|ms| format!("{:.1}", 1000.0 / ms))
            .unwrap_or_else(|_| "--".to_string());
        let clicks_str = format_with_commas(self.engine.click_count());

        Frame::none()
            .fill(hero_bg)
            .stroke(Stroke::new(1.2_f32, hero_border))
            .rounding(Rounding::same(12.0))
            .inner_margin(Margin::symmetric(16.0, 14.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                let rate_w = 104.0_f32;
                let clicks_w = 112.0_f32;
                let reset_w = 34.0_f32;
                let tele_gap = 8.0_f32;
                let right_w = rate_w + clicks_w + reset_w + tele_gap * 2.0;

                split_row(
                    ui,
                    right_w,
                    16.0,
                    54.0,
                    |ui| {
                        let left_max = ui.available_width();
                        paint_status_dot(ui, dot_color, state != EngineState::Stopped);
                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.set_max_width((left_max - 28.0).max(120.0));
                            ui.spacing_mut().item_spacing.y = 3.0;
                            ui.label(
                                RichText::new(title_text)
                                    .size(16.5)
                                    .strong()
                                    .color(dot_color),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(subtitle_text).size(11.5).color(
                                        if state == EngineState::Stopped {
                                            p.text_muted
                                        } else {
                                            p.text_main
                                        },
                                    ),
                                )
                                .wrap(),
                            );
                        });
                    },
                    |ui| {
                        // Force left-to-right order inside pinned right container
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = tele_gap;
                            stat_tile(ui, rate_w, 50.0, "RATE", &cps_str, "CPS", p.primary, p);
                            stat_tile(
                                ui,
                                clicks_w,
                                50.0,
                                "CLICKS",
                                &clicks_str,
                                "",
                                p.primary_container,
                                p,
                            );
                            if icon_button(
                                ui,
                                Icon::Reset,
                                16.0,
                                "",
                                12.0,
                                p.btn_default_bg,
                                Stroke::new(1.0_f32, p.card_border),
                                p.text_muted,
                                Rounding::same(8.0),
                                Vec2::new(reset_w, 50.0),
                            )
                            .on_hover_text("Reset click counter")
                            .clicked()
                            {
                                self.engine.reset_counter();
                            }
                        });
                    },
                );

                // Live countdown bar during grace delay
                if let Some((_rem, progress)) = countdown {
                    ui.add_space(10.0);
                    ui.add(
                        ProgressBar::new(progress)
                            .desired_height(6.0)
                            .fill(p.amber)
                            .rounding(Rounding::same(3.0)),
                    );
                }
            });

        // Inline validation error if any
        if let Ok(err_guard) = self.last_error.lock() {
            if let Some(msg) = err_guard.as_ref() {
                ui.add_space(8.0);
                Frame::none()
                    .fill(p.error_bg)
                    .stroke(Stroke::new(1.0_f32, p.secondary_border))
                    .rounding(Rounding::same(8.0))
                    .inner_margin(Margin::symmetric(12.0, 7.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            draw_icon(ui, Icon::Warning, 14.0, p.on_error);
                            ui.label(RichText::new(msg).size(12.0).strong().color(p.on_error));
                        });
                    });
            }
        }
        ui.add_space(12.0);

        // B. BALANCED 2-COLUMN CONFIGURATION CARDS (exact equal width AND exact equal height!)
        let cols_gap = 12.0_f32;
        let total_w = ui.available_width();
        let col_w = ((total_w - cols_gap) * 0.5).max(240.0);
        let card_h = 264.0_f32;
        let (grid_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, card_h), Sense::hover());
        let left_card_rect = Rect::from_min_size(grid_rect.min, Vec2::new(col_w, card_h));
        let right_card_rect = Rect::from_min_size(
            egui::pos2(grid_rect.min.x + col_w + cols_gap, grid_rect.min.y),
            Vec2::new(col_w, card_h),
        );

        // Draw exact matched card backgrounds first so bottom borders lock to the exact pixel!
        for rect in [left_card_rect, right_card_rect] {
            ui.painter().rect(
                rect,
                Rounding::same(10.0),
                p.card_bg,
                Stroke::new(1.0_f32, p.card_border),
            );
        }

        let inner_pad = Vec2::new(16.0, 14.0);
        let inner_w = (col_w - inner_pad.x * 2.0).max(160.0);

        // LEFT CARD: Timing & Start Grace Delay
        let mut left_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(left_card_rect.shrink2(inner_pad))
                .layout(Layout::top_down(Align::LEFT)),
        );
        left_ui.set_width(inner_w);
        {
            let ui = &mut left_ui;
            section_heading(ui, Icon::Clock, "TIMING & START DELAY", p.primary_container);
            ui.add_space(8.0);

            ui.label(
                RichText::new("Click Interval (milliseconds)")
                    .size(11.5)
                    .color(p.text_muted),
            );
            ui.horizontal(|ui| {
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.config.interval_ms)
                        .desired_width(104.0)
                        .font(egui::TextStyle::Monospace)
                        .text_color(p.primary_container),
                );
                if resp.changed() {
                    config_changed = true;
                }
                ui.label(RichText::new("ms").size(12.0).strong().color(p.text_muted));
            });
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let chip_w = ((inner_w - 24.0) / 5.0).clamp(44.0, 72.0);
                for (label, val) in [
                    ("50ms", "50"),
                    ("100ms", "100"),
                    ("500ms", "500"),
                    ("1s", "1000"),
                    ("2s", "2000"),
                ] {
                    let active = self.config.interval_ms.trim() == val;
                    if ui
                        .add(pill_button_sized(label, active, p, Vec2::new(chip_w, 27.0)))
                        .clicked()
                    {
                        self.config.interval_ms = val.to_string();
                        config_changed = true;
                    }
                }
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            ui.label(
                RichText::new("UI Start Grace Delay (prevents self-click)")
                    .size(11.5)
                    .color(p.text_muted),
            );
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let delay_w = ((inner_w - 18.0) / 4.0).clamp(48.0, 86.0);
                for (label, ms) in [
                    ("0.5s", 500u64),
                    ("1.5s", 1500),
                    ("3.0s", 3000),
                    ("5.0s", 5000),
                ] {
                    let active = self.config.start_delay_ms == ms;
                    if ui
                        .add(pill_button_sized(label, active, p, Vec2::new(delay_w, 27.0)))
                        .clicked()
                    {
                        self.config.start_delay_ms = ms;
                        config_changed = true;
                    }
                }
            });
            ui.add_space(4.0);

            if ui
                .checkbox(
                    &mut self.config.hotkey_instant_start,
                    RichText::new("Fast start on Global Hotkey (180ms settle)")
                        .size(11.5)
                        .color(p.text_main),
                )
                .changed()
            {
                config_changed = true;
            }
        }

        // RIGHT CARD: Action Target & Hotkeys
        let mut right_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(right_card_rect.shrink2(inner_pad))
                .layout(Layout::top_down(Align::LEFT)),
        );
        right_ui.set_width(inner_w);
        {
            let ui = &mut right_ui;
            section_heading(
                ui,
                Icon::Target,
                "ACTION TARGET & HOTKEYS",
                p.primary_container,
            );
            ui.add_space(8.0);

            // Mode segmented buttons with vector icons
            ui.horizontal(|ui| {
                let is_mouse = self.config.action_mode == "Mouse";
                let mode_w = ((inner_w - 8.0) * 0.5).min(170.0);

                if icon_button(
                    ui,
                    Icon::Mouse,
                    14.0,
                    "Mouse Click",
                    12.0,
                    if is_mouse {
                        p.primary_container
                    } else {
                        p.btn_default_bg
                    },
                    Stroke::new(
                        1.0_f32,
                        if is_mouse {
                            p.primary_container
                        } else {
                            p.card_border
                        },
                    ),
                    if is_mouse { p.on_primary } else { p.text_main },
                    Rounding::same(7.0),
                    Vec2::new(mode_w, 30.0),
                )
                .clicked()
                {
                    self.config.action_mode = "Mouse".to_string();
                    config_changed = true;
                }

                if icon_button(
                    ui,
                    Icon::Keyboard,
                    15.0,
                    "Keyboard Key",
                    12.0,
                    if !is_mouse {
                        p.primary_container
                    } else {
                        p.btn_default_bg
                    },
                    Stroke::new(
                        1.0_f32,
                        if !is_mouse {
                            p.primary_container
                        } else {
                            p.card_border
                        },
                    ),
                    if !is_mouse { p.on_primary } else { p.text_main },
                    Rounding::same(7.0),
                    Vec2::new(mode_w, 30.0),
                )
                .clicked()
                {
                    self.config.action_mode = "Keyboard".to_string();
                    config_changed = true;
                }
            });
            ui.add_space(6.0);

            if self.config.action_mode == "Mouse" {
                ui.label(
                    RichText::new("Mouse Button")
                        .size(11.5)
                        .color(p.text_muted),
                );
                ui.horizontal(|ui| {
                    for btn_name in ["Left", "Right", "Middle"] {
                        let active = self.config.click_type == btn_name;
                        if ui.add(pill_button(btn_name, active, p)).clicked() {
                            self.config.click_type = btn_name.to_string();
                            config_changed = true;
                        }
                    }
                });
                ui.add_space(6.0);
            } else {
                ui.horizontal_wrapped(|ui| {
                    for kp in ["F", "Space", "Enter", "Tab", "E", "Q", "W", "A", "S", "D"] {
                        let active = self.config.custom_key.eq_ignore_ascii_case(kp);
                        if ui.add(compact_key_button(kp, active, p)).clicked() {
                            self.config.custom_key = kp.to_string();
                            config_changed = true;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Custom:").size(11.5).color(p.text_muted));
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut self.config.custom_key)
                                .desired_width(68.0)
                                .font(egui::TextStyle::Monospace)
                                .text_color(p.primary_container),
                        )
                        .changed()
                    {
                        config_changed = true;
                    }
                });
            }

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            let combo_w = (inner_w - 104.0).clamp(130.0, 210.0);
            egui::Grid::new("hotkey_grid")
                .num_columns(2)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("Trigger Key:")
                            .size(12.0)
                            .color(p.text_muted),
                    );
                    ComboBox::from_id_salt("trigger_hotkey_combo")
                        .selected_text(
                            RichText::new(&self.config.hotkey)
                                .strong()
                                .color(p.primary),
                        )
                        .width(combo_w)
                        .show_ui(ui, |ui| {
                            for opt in [
                                "F",
                                "Space",
                                "F6",
                                "F8",
                                "F9",
                                "F10",
                                "F11",
                                "Mouse Side (X1/X2)",
                                "Middle Mouse",
                            ] {
                                if ui
                                    .selectable_value(
                                        &mut self.config.hotkey,
                                        opt.to_string(),
                                        opt,
                                    )
                                    .changed()
                                {
                                    config_changed = true;
                                }
                            }
                        });
                    ui.end_row();

                    ui.label(
                        RichText::new("Panic Break:")
                            .size(12.0)
                            .color(p.error_red),
                    );
                    ComboBox::from_id_salt("emergency_key_combo")
                        .selected_text(
                            RichText::new(&self.config.emergency_key)
                                .strong()
                                .color(p.primary),
                        )
                        .width(combo_w)
                        .show_ui(ui, |ui| {
                            for opt in ["ESC", "F12", "Pause/Break"] {
                                if ui
                                    .selectable_value(
                                        &mut self.config.emergency_key,
                                        opt.to_string(),
                                        opt,
                                    )
                                    .changed()
                                {
                                    config_changed = true;
                                }
                            }
                        });
                    ui.end_row();
                });
        }
        ui.add_space(12.0);

        // C. STEALTH & ANIME VOICE STRIP (2 balanced rows with exact right-edge pinning!)
        Frame::none()
            .fill(p.purple_bg)
            .stroke(Stroke::new(1.0_f32, p.tertiary_purple_dark))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::symmetric(14.0, 10.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                split_row(
                    ui,
                    118.0,
                    12.0,
                    28.0,
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        draw_icon(ui, Icon::Shield, 14.0, p.tertiary_purple);
                        ui.label(
                            RichText::new("STEALTH & VOICE CUES")
                                .size(10.5)
                                .strong()
                                .color(p.tertiary_purple),
                        );
                    },
                    |ui| {
                        if icon_button(
                            ui,
                            Icon::Volume,
                            14.0,
                            "Test Voice",
                            11.5,
                            p.card_bg,
                            Stroke::new(1.0_f32, p.tertiary_purple_dark),
                            p.tertiary_purple,
                            Rounding::same(7.0),
                            Vec2::new(112.0, 26.0),
                        )
                        .clicked()
                        {
                            play_sound(
                                SoundEvent::Start,
                                true,
                                self.config.use_anime_voice(),
                                self.config.sound_volume,
                            );
                        }
                    },
                );

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;
                    if ui
                        .checkbox(
                            &mut self.config.human_mode,
                            RichText::new("Human Jitter (±8%)").size(12.0),
                        )
                        .changed()
                    {
                        config_changed = true;
                    }

                    let api_lbl = if cfg!(windows) {
                        "Win32 SendInput (Hardware Scancode)"
                    } else {
                        "Low-Level Input (ydotool / xdotool)"
                    };
                    if ui
                        .checkbox(
                            &mut self.config.sendinput_mode,
                            RichText::new(api_lbl).size(12.0),
                        )
                        .changed()
                    {
                        config_changed = true;
                    }

                    if ui
                        .checkbox(
                            &mut self.config.sound_enabled,
                            RichText::new(format!("Voice: {}", self.config.sound_pack)).size(12.0),
                        )
                        .changed()
                    {
                        config_changed = true;
                    }
                });
            });
        ui.add_space(14.0);

        // D. ERGONOMIC PRIMARY CTA BAR (72% Start/Stop + 28% Panic Stop) with vector icons!
        let total_w = ui.available_width();
        let gap = 12.0;
        let primary_w = (total_w - gap) * 0.72;
        let panic_w = (total_w - gap) * 0.28;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;

            let (btn_icon, btn_text, btn_fill, btn_fg, btn_stroke) = match state {
                EngineState::Stopped => (
                    Icon::Play,
                    format!("START AUTO CLICKER  ({})", self.config.hotkey),
                    p.primary_container,
                    p.on_primary,
                    Stroke::NONE,
                ),
                EngineState::Starting => {
                    let rem = countdown.map(|(s, _)| s).unwrap_or(0.0);
                    (
                        Icon::Clock,
                        format!("CANCEL COUNTDOWN  ({:.1}s)", rem),
                        p.amber,
                        Color32::from_rgb(0x1b, 0x13, 0x03),
                        Stroke::NONE,
                    )
                }
                EngineState::Running => (
                    Icon::Pause,
                    format!("STOP AUTO CLICKER  ({})", self.config.hotkey),
                    p.card_bright,
                    if self.config.is_dark_mode {
                        p.primary
                    } else {
                        Color32::WHITE
                    },
                    Stroke::new(1.5_f32, p.primary_container),
                ),
            };

            if icon_button(
                ui,
                btn_icon,
                16.0,
                &btn_text,
                14.0,
                btn_fill,
                btn_stroke,
                btn_fg,
                Rounding::same(10.0),
                Vec2::new(primary_w, 48.0),
            )
            .clicked()
            {
                self.toggle_from_ui_button();
            }

            if icon_button(
                ui,
                Icon::StopOctagon,
                16.0,
                &format!("PANIC  ({})", self.config.emergency_key),
                13.5,
                p.error_bg,
                Stroke::new(1.0_f32, p.secondary_border),
                p.on_error,
                Rounding::same(10.0),
                Vec2::new(panic_w, 48.0),
            )
            .clicked()
            {
                self.engine.emergency_stop();
            }
        });

        if config_changed {
            self.sync_and_save_config(ctx);
        }
    }

    fn render_anticheat(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let mut config_changed = false;

        ui.label(
            RichText::new("Anti-Cheat Stealth & Anime Voice")
                .size(21.0)
                .strong()
                .color(p.text_main),
        );
        ui.label(
            RichText::new(
                "Configure process disguise, human timing jitter, and Japanese anime girl sound cues",
            )
            .size(12.0)
            .color(p.text_muted),
        );
        ui.add_space(14.0);

        // Card 1: Anime Girl Voice Pack & Audio Controls
        Frame::none()
            .fill(p.card_bg)
            .stroke(Stroke::new(1.0_f32, p.tertiary_purple_dark))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::symmetric(16.0, 14.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                section_heading(
                    ui,
                    Icon::Volume,
                    "ANIME VOICE & AUDIO FEEDBACK",
                    p.tertiary_purple,
                );
                ui.add_space(10.0);

                if ui
                    .checkbox(
                        &mut self.config.sound_enabled,
                        RichText::new("Enable audio cue on Start / Stop / Emergency Break")
                            .size(13.0)
                            .strong(),
                    )
                    .changed()
                {
                    config_changed = true;
                }
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Sound Pack:").size(12.5).color(p.text_muted));
                    let is_anime = self.config.use_anime_voice();
                    if ui
                        .add(pill_button("Anime Girl Voice (JP)", is_anime, p))
                        .clicked()
                    {
                        self.config.sound_pack = "Anime Girl".to_string();
                        config_changed = true;
                    }
                    if ui
                        .add(pill_button("Classic System Beep", !is_anime, p))
                        .clicked()
                    {
                        self.config.sound_pack = "Classic Beep".to_string();
                        config_changed = true;
                    }
                });
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Voice Volume:").size(12.5).color(p.text_muted));
                    let mut pct = (self.config.sound_volume * 100.0).round() as u32;
                    if ui
                        .add(
                            egui::Slider::new(&mut pct, 0..=100)
                                .suffix("%")
                                .show_value(true),
                        )
                        .changed()
                    {
                        self.config.sound_volume = pct as f32 / 100.0;
                        config_changed = true;
                    }
                });
                ui.add_space(12.0);

                ui.label(
                    RichText::new("Preview Embedded Voice Lines:")
                        .size(11.5)
                        .color(p.text_muted),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    let preview_items = [
                        (
                            Icon::Play,
                            "Start  (\"Sutaato! Ikuyo!\")",
                            SoundEvent::Start,
                            p.primary_container,
                        ),
                        (
                            Icon::Pause,
                            "Stop  (\"Sutoppu! Otsukaresama!\")",
                            SoundEvent::Stop,
                            p.tertiary_purple,
                        ),
                        (
                            Icon::StopOctagon,
                            "Panic  (\"Kya! Kinkyuu Teishi!\")",
                            SoundEvent::Emergency,
                            p.error_red,
                        ),
                    ];
                    for (icon, label, event, accent) in preview_items {
                        if icon_button(
                            ui,
                            icon,
                            13.0,
                            label,
                            12.0,
                            p.btn_default_bg,
                            Stroke::new(1.0_f32, p.card_border),
                            accent,
                            Rounding::same(8.0),
                            Vec2::new(0.0, 34.0),
                        )
                        .clicked()
                        {
                            play_sound(
                                event,
                                true,
                                self.config.use_anime_voice(),
                                self.config.sound_volume,
                            );
                        }
                    }
                });
            });
        ui.add_space(12.0);

        // Card 2: Window Disguise & Evasion
        Self::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_heading(
                ui,
                Icon::Shield,
                "EVASION & PROCESS STEALTH",
                p.primary_container,
            );
            ui.add_space(10.0);

            ui.label(
                RichText::new("Window Title Disguise")
                    .size(13.0)
                    .strong()
                    .color(p.text_main),
            );
            ui.label(
                RichText::new("Masks taskbar & window title to avoid process window scanners.")
                    .size(11.5)
                    .color(p.text_muted),
            );
            ui.add_space(6.0);

            ComboBox::from_id_salt("disguise_title_combo")
                .selected_text(
                    RichText::new(&self.config.disguise_title)
                        .strong()
                        .color(p.primary),
                )
                .width(240.0)
                .show_ui(ui, |ui| {
                    for opt in [
                        "Normal (Auto Clicker)",
                        "System Host Process",
                        "Calculator",
                        "Notepad - Untitled",
                        "Windows Settings",
                        "Task Manager",
                    ] {
                        if ui
                            .selectable_value(
                                &mut self.config.disguise_title,
                                opt.to_string(),
                                opt,
                            )
                            .changed()
                        {
                            config_changed = true;
                        }
                    }
                });

            ui.add_space(12.0);
            if ui
                .checkbox(
                    &mut self.config.human_mode,
                    RichText::new(
                        "Human Mode Jitter — randomizes click intervals (±8%) & hold duration (25–50ms)",
                    )
                    .size(12.5),
                )
                .changed()
            {
                config_changed = true;
            }
            if ui
                .checkbox(
                    &mut self.config.sendinput_mode,
                    RichText::new(
                        "Low-Level Windows SendInput API — uses hardware scancodes for DirectInput games",
                    )
                    .size(12.5),
                )
                .changed()
            {
                config_changed = true;
            }
        });

        if config_changed {
            self.sync_and_save_config(ctx);
        }
    }

    fn render_presets(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let mut selected_val: Option<&str> = None;
        let mut config_changed = false;

        ui.label(
            RichText::new("Speed Presets & Profiles")
                .size(21.0)
                .strong()
                .color(p.text_main),
        );
        ui.label(
            RichText::new("Apply tuned click speeds instantly and jump back to the dashboard")
                .size(12.0)
                .color(p.text_muted),
        );
        ui.add_space(14.0);

        let presets = [
            (
                Icon::Bolt,
                "Ultra Fast CPS",
                "50",
                "20 CPS",
                "Ideal for rapid-fire clickers & fast spam loops.",
            ),
            (
                Icon::Target,
                "Balanced Gaming",
                "100",
                "10 CPS",
                "Optimal for Minecraft, Roblox & Action RPGs.",
            ),
            (
                Icon::Shield,
                "Anti-Detect Stealth",
                "500",
                "2 CPS",
                "Safe human clicking rhythm with low detection risk.",
            ),
            (
                Icon::Clock,
                "Slow Automation",
                "1000",
                "1 CPS",
                "Steady 1 click per second for background tasks.",
            ),
            (
                Icon::Moon,
                "AFK / Idle Macro",
                "2000",
                "0.5 CPS",
                "Relaxed 2-second interval for long AFK sessions.",
            ),
        ];

        let cols_gap = 12.0_f32;
        let col_w = ((ui.available_width() - cols_gap) * 0.5).max(260.0);
        let tile_h = 140.0_f32;

        // 3 balanced rows × 2 columns (5 presets + 1 interactive Custom Interval card)
        for row in 0..3 {
            let row_total_w = ui.available_width();
            let (row_rect, _) = ui.allocate_exact_size(Vec2::new(row_total_w, tile_h), Sense::hover());

            for col in 0..2 {
                let idx = row * 2 + col;
                let cell_rect = Rect::from_min_size(
                    egui::pos2(row_rect.min.x + col as f32 * (col_w + cols_gap), row_rect.min.y),
                    Vec2::new(col_w, tile_h),
                );
                let inner_pad = Vec2::new(14.0, 12.0);
                let inner_w = (col_w - inner_pad.x * 2.0).max(160.0);

                if idx < presets.len() {
                    let (icon, title, val, cps, desc) = presets[idx];
                    let active = self.config.interval_ms.trim() == val;
                    let border = if active {
                        p.primary_container
                    } else {
                        p.card_border
                    };
                    let fill = if active { p.active_cyan_bg } else { p.card_bg };

                    ui.painter().rect(
                        cell_rect,
                        Rounding::same(10.0),
                        fill,
                        Stroke::new(1.0_f32, border),
                    );

                    let mut cell_ui = ui.new_child(
                        UiBuilder::new()
                            .max_rect(cell_rect.shrink2(inner_pad))
                            .layout(Layout::top_down(Align::LEFT)),
                    );
                    let ui = &mut cell_ui;
                    ui.set_width(inner_w);

                    split_row(
                        ui,
                        108.0,
                        8.0,
                        24.0,
                        |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let accent = if active {
                                p.primary_container
                            } else {
                                p.primary
                            };
                            draw_icon(ui, icon, 15.0, accent);
                            ui.label(
                                RichText::new(title)
                                    .size(13.5)
                                    .strong()
                                    .color(if active {
                                        p.primary_container
                                    } else {
                                        p.text_main
                                    }),
                            );
                        },
                        |ui| {
                            Frame::none()
                                .fill(p.card_elevated)
                                .stroke(Stroke::new(0.8_f32, p.card_border))
                                .rounding(Rounding::same(5.0))
                                .inner_margin(Margin::symmetric(7.0, 2.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(format!("{val}ms • {cps}"))
                                            .monospace()
                                            .size(10.0)
                                            .strong()
                                            .color(p.primary),
                                    );
                                });
                        },
                    );

                    ui.add_space(4.0);
                    ui.add(
                        egui::Label::new(RichText::new(desc).size(11.5).color(p.text_muted)).wrap(),
                    );
                    ui.add_space(10.0);

                    let (btn_icon, btn_lbl) = if active {
                        (Icon::Check, "Active Profile")
                    } else {
                        (Icon::Play, "Apply Profile")
                    };
                    if icon_button(
                        ui,
                        btn_icon,
                        12.5,
                        btn_lbl,
                        12.0,
                        if active {
                            p.primary_container
                        } else {
                            p.btn_default_bg
                        },
                        Stroke::new(1.0_f32, border),
                        if active {
                            p.on_primary
                        } else {
                            p.primary_container
                        },
                        Rounding::same(7.0),
                        Vec2::new(inner_w, 30.0),
                    )
                    .clicked()
                    {
                        selected_val = Some(val);
                    }
                } else {
                    // 6th slot: Custom Interval Card for a symmetric 3x2 grid
                    ui.painter().rect(
                        cell_rect,
                        Rounding::same(10.0),
                        p.card_bg,
                        Stroke::new(1.0_f32, p.tertiary_purple_dark),
                    );

                    let mut cell_ui = ui.new_child(
                        UiBuilder::new()
                            .max_rect(cell_rect.shrink2(inner_pad))
                            .layout(Layout::top_down(Align::LEFT)),
                    );
                    let ui = &mut cell_ui;
                    ui.set_width(inner_w);

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        draw_icon(ui, Icon::Sliders, 15.0, p.tertiary_purple);
                        ui.label(
                            RichText::new("Custom Interval")
                                .size(13.5)
                                .strong()
                                .color(p.tertiary_purple),
                        );
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Enter any millisecond delay and jump to Dashboard.")
                            .size(11.5)
                            .color(p.text_muted),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.config.interval_ms)
                                .desired_width(90.0)
                                .font(egui::TextStyle::Monospace)
                                .text_color(p.primary_container),
                        );
                        if resp.changed() {
                            config_changed = true;
                        }
                        ui.label(RichText::new("ms").size(11.5).color(p.text_muted));
                        let apply_w = (inner_w - 134.0).max(96.0);
                        if icon_button(
                            ui,
                            Icon::Check,
                            12.5,
                            "Use Custom",
                            12.0,
                            p.purple_bg,
                            Stroke::new(1.0_f32, p.tertiary_purple_dark),
                            p.tertiary_purple,
                            Rounding::same(7.0),
                            Vec2::new(apply_w, 28.0),
                        )
                        .clicked()
                        {
                            config_changed = true;
                            self.current_tab = Tab::Dashboard;
                        }
                    });
                }
            }
            ui.add_space(10.0);
        }

        if let Some(val) = selected_val {
            self.config.interval_ms = val.to_string();
            self.sync_and_save_config(ctx);
            self.current_tab = Tab::Dashboard;
        } else if config_changed {
            self.sync_and_save_config(ctx);
        }
    }

    fn render_settings(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        ui.label(
            RichText::new("System & Configuration")
                .size(21.0)
                .strong()
                .color(p.text_main),
        );
        ui.label(
            RichText::new(
                "Runtime engine diagnostics, hotkey summary, and configuration management",
            )
            .size(12.0)
            .color(p.text_muted),
        );
        ui.add_space(14.0);

        let platform_str = if cfg!(windows) {
            "Windows (Native Rust + Win32 DirectInput SendInput API)"
        } else if cfg!(target_os = "linux") {
            "Linux (Native Rust + ydotool / xdotool Engine)"
        } else {
            "Cross-Platform Native Rust"
        };

        let config_path_str = AppConfig::config_path()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "~/.stealth_clicker_config.json".to_string());

        Self::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_heading(ui, Icon::Cpu, "ENGINE TELEMETRY", p.primary_container);
            ui.add_space(10.0);

            let rows = [
                ("Edition", "Stealth Clicker Pro v4.2.0 — Native Rust"),
                ("Platform", platform_str),
                ("UI Framework", "eframe / egui + Custom Vector Icon Engine"),
                ("Audio Engine", "Rodio MP3 (Embedded Anime Girl JP Voice Pack)"),
                ("Debounce Guard", "320ms toggle debounce + 75ms post-sim shield"),
                ("Config File", &config_path_str),
            ];

            egui::Grid::new("settings_info_grid")
                .num_columns(2)
                .spacing([20.0, 9.0])
                .show(ui, |ui| {
                    for (k, v) in rows {
                        ui.label(RichText::new(k).size(12.0).strong().color(p.text_muted));
                        ui.label(RichText::new(v).size(12.0).color(p.text_main));
                        ui.end_row();
                    }
                });
        });
        ui.add_space(12.0);

        Self::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            split_row(
                ui,
                162.0,
                16.0,
                44.0,
                |ui| {
                    let max_w = ui.available_width();
                    ui.vertical(|ui| {
                        ui.set_max_width(max_w);
                        ui.label(
                            RichText::new("Reset Settings")
                                .size(13.5)
                                .strong()
                                .color(p.text_main),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(
                                    "Restore default interval (500ms), 1.5s grace delay, hotkeys, and Anime Voice SFX.",
                                )
                                .size(11.5)
                                .color(p.text_muted),
                            )
                            .wrap(),
                        );
                    });
                },
                |ui| {
                    if icon_button(
                        ui,
                        Icon::Reset,
                        14.0,
                        "Restore Defaults",
                        12.0,
                        p.secondary_bg,
                        Stroke::new(1.0_f32, p.secondary_border),
                        p.error_red,
                        Rounding::same(8.0),
                        Vec2::new(156.0, 34.0),
                    )
                    .clicked()
                    {
                        self.config = AppConfig::default();
                        self.sync_and_save_config(ctx);
                    }
                },
            );
        });
    }

    fn target_summary(&self) -> String {
        if self.config.action_mode == "Mouse" {
            format!("{} Mouse", self.config.click_type)
        } else {
            format!("Key [{}]", self.config.effective_click_type().to_uppercase())
        }
    }
}

impl eframe::App for StealthClickerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_applied_dark != Some(self.config.is_dark_mode) {
            apply_visuals(ctx, self.config.is_dark_mode);
            self.last_applied_dark = Some(self.config.is_dark_mode);
        }

        // Smooth animation repaint while active/starting
        match self.engine.state() {
            EngineState::Starting => {
                ctx.request_repaint_after(std::time::Duration::from_millis(33));
            }
            EngineState::Running => {
                ctx.request_repaint_after(std::time::Duration::from_millis(120));
            }
            EngineState::Stopped => {}
        }

        let p = palette(self.config.is_dark_mode);

        self.render_sidebar(ctx, p);

        egui::CentralPanel::default()
            .frame(
                Frame::none()
                    .fill(p.bg)
                    .inner_margin(Margin::symmetric(24.0, 20.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    // Center content cleanly on wide/maximized displays
                    let avail = ui.available_width();
                    let content_w = avail.min(MAX_CONTENT_WIDTH);
                    let side_pad = ((avail - content_w) * 0.5).max(0.0);

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        if side_pad > 0.0 {
                            ui.add_space(side_pad);
                        }
                        ui.vertical(|ui| {
                            ui.set_width(content_w);
                            match self.current_tab {
                                Tab::Dashboard => self.render_dashboard(ui, ctx, p),
                                Tab::AntiCheat => self.render_anticheat(ui, ctx, p),
                                Tab::Presets => self.render_presets(ui, ctx, p),
                                Tab::Settings => self.render_settings(ui, ctx, p),
                            }
                        });
                    });
                });
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.config.save();
        self.engine.stop();
        self.listeners.stop();
    }
}

fn split_row(
    ui: &mut egui::Ui,
    right_w: f32,
    gap: f32,
    height: f32,
    left_fn: impl FnOnce(&mut egui::Ui),
    right_fn: impl FnOnce(&mut egui::Ui),
) {
    let total_w = ui.available_width();
    let (row_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, height), Sense::hover());
    let right_w = right_w.min((total_w - gap - 80.0).max(0.0));
    let left_w = (total_w - right_w - gap).max(0.0);

    let left_rect = Rect::from_min_size(row_rect.min, Vec2::new(left_w, height));
    let right_rect = Rect::from_min_size(
        egui::pos2(row_rect.max.x - right_w, row_rect.min.y),
        Vec2::new(right_w, height),
    );

    let mut left_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(left_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    left_fn(&mut left_ui);

    let mut right_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(right_rect)
            .layout(Layout::right_to_left(Align::Center)),
    );
    right_fn(&mut right_ui);
}

fn section_heading(ui: &mut egui::Ui, icon: Icon, title: &str, color: Color32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        draw_icon(ui, icon, 14.0, color);
        ui.label(RichText::new(title).size(11.0).strong().color(color));
    });
}

fn stat_tile(
    ui: &mut egui::Ui,
    width: f32,
    height: f32,
    label: &str,
    value: &str,
    unit: &str,
    value_color: Color32,
    p: Palette,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        Rounding::same(8.0),
        p.card_elevated,
        Stroke::new(1.0_f32, p.card_border),
    );

    let pad_x = 11.0;
    painter.text(
        egui::pos2(rect.left() + pad_x, rect.top() + 9.0),
        Align2::LEFT_TOP,
        label,
        FontId::proportional(9.5),
        p.text_muted,
    );

    let val_text = if unit.is_empty() {
        value.to_string()
    } else {
        format!("{value} {unit}")
    };
    painter.text(
        egui::pos2(rect.left() + pad_x, rect.bottom() - 8.0),
        Align2::LEFT_BOTTOM,
        val_text,
        FontId::monospace(15.0),
        value_color,
    );
}

fn pill_button<'a>(label: &'a str, active: bool, p: Palette) -> Button<'a> {
    pill_button_sized(label, active, p, Vec2::new(56.0, 28.0))
}

fn pill_button_sized<'a>(label: &'a str, active: bool, p: Palette, min_size: Vec2) -> Button<'a> {
    Button::new(
        RichText::new(label)
            .size(12.0)
            .strong()
            .color(if active { p.on_primary } else { p.text_main }),
    )
    .fill(if active {
        p.primary_container
    } else {
        p.btn_default_bg
    })
    .stroke(Stroke::new(
        1.0_f32,
        if active {
            p.primary_container
        } else {
            p.card_border
        },
    ))
    .rounding(Rounding::same(7.0))
    .min_size(min_size)
}

fn compact_key_button<'a>(label: &'a str, active: bool, p: Palette) -> Button<'a> {
    Button::new(
        RichText::new(label)
            .monospace()
            .size(11.0)
            .strong()
            .color(if active { p.on_primary } else { p.primary }),
    )
    .fill(if active {
        p.primary_container
    } else {
        p.btn_default_bg
    })
    .stroke(Stroke::new(
        1.0_f32,
        if active {
            p.primary_container
        } else {
            p.card_border
        },
    ))
    .rounding(Rounding::same(6.0))
    .min_size(Vec2::new(30.0, 24.0))
}

fn paint_status_dot(ui: &mut egui::Ui, color: Color32, pulsing: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::hover());
    let center = rect.center();
    let painter = ui.painter();
    if pulsing {
        let t = ui.input(|i| i.time) as f32;
        let pulse = 0.5 + 0.5 * (t * 4.2).sin();
        let radius = 6.5 + pulse * 3.0;
        let alpha = (40.0 + pulse * 55.0) as u8;
        let halo = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
        painter.circle_filled(center, radius, halo);
    } else {
        let subtle = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 32);
        painter.circle_filled(center, 7.5, subtle);
    }
    painter.circle_filled(center, 4.6, color);
}

fn load_logo_texture(ctx: &egui::Context) -> Option<TextureHandle> {
    let img = image::load_from_memory(APP_ICON_PNG).ok()?.into_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_image = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture("stealth_logo", color_image, TextureOptions::LINEAR))
}

pub(crate) fn format_with_commas(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(b as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_with_commas() {
        assert_eq!(format_with_commas(0), "0");
        assert_eq!(format_with_commas(42), "42");
        assert_eq!(format_with_commas(999), "999");
        assert_eq!(format_with_commas(1_000), "1,000");
        assert_eq!(format_with_commas(1_234_567), "1,234,567");
    }

    #[test]
    fn test_config_backwards_compat_and_parsing() {
        // Simulates old Python v3.x JSON without new Rust fields
        let old_json = r#"{"interval_ms": "250", "hotkey": "Mouse Side (X1/X2)", "is_dark_mode": false}"#;
        let cfg: AppConfig = serde_json::from_str(old_json).unwrap();
        assert_eq!(cfg.interval_ms, "250");
        assert_eq!(cfg.hotkey, "Mouse Side (X1/X2)");
        assert!(!cfg.is_dark_mode);
        assert_eq!(cfg.start_delay_ms, 1500);
        assert_eq!(cfg.sound_pack, "Anime Girl");
        assert_eq!(cfg.parsed_interval_ms().unwrap(), 250.0);

        let mut bad = cfg.clone();
        bad.interval_ms = "0".to_string();
        assert!(bad.parsed_interval_ms().is_err());
        bad.interval_ms = "-10".to_string();
        assert!(bad.parsed_interval_ms().is_err());
        bad.interval_ms = "abc".to_string();
        assert!(bad.parsed_interval_ms().is_err());
        bad.interval_ms = "NaN".to_string();
        assert!(bad.parsed_interval_ms().is_err());
    }

    #[test]
    fn test_effective_click_type_and_title() {
        let mut cfg = AppConfig::default();
        assert_eq!(cfg.effective_click_type(), "Left");
        assert_eq!(cfg.window_title(), "Stealth Clicker Pro");

        cfg.action_mode = "Keyboard".to_string();
        cfg.custom_key = "  ".to_string();
        assert_eq!(cfg.effective_click_type(), "f");
        cfg.custom_key = "Space".to_string();
        assert_eq!(cfg.effective_click_type(), "Space");

        cfg.disguise_title = "Calculator".to_string();
        assert_eq!(cfg.window_title(), "Calculator");
    }
}
