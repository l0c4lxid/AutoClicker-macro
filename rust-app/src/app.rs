use crate::config::AppConfig;
use crate::engine::{AutoClickerEngine, EngineState, RunSettings};
use crate::listeners::GlobalInputListeners;
use crate::sound::{play_sound, SoundEvent};
use crate::theme::{apply_visuals, palette, Palette};
use egui::{
    Align, Button, Color32, ColorImage, ComboBox, Frame, Layout, Margin, ProgressBar, RichText,
    Rounding, Sense, Stroke, TextureHandle, TextureOptions, Vec2,
};
use std::sync::{Arc, Mutex};

const APP_ICON_PNG: &[u8] = include_bytes!("../../assets/icon.png");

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
                // Guarantee a minimum grace delay when starting from the UI button so the
                // cursor never self-clicks the STOP button right underneath it.
                let min_ui_delay = if self.config.action_mode == "Mouse"
                    && self.config.click_type == "Left"
                {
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
            .exact_width(226.0)
            .frame(
                Frame::none()
                    .fill(p.surface_dim)
                    .stroke(Stroke::new(1.0_f32, p.card_border))
                    .inner_margin(Margin::symmetric(14.0, 18.0)),
            )
            .show(ctx, |ui| {
                // Brand Header with embedded app icon
                ui.horizontal(|ui| {
                    if let Some(tex) = &self.logo_texture {
                        ui.add(
                            egui::Image::new(tex)
                                .fit_to_exact_size(Vec2::new(36.0, 36.0))
                                .rounding(Rounding::same(8.0)),
                        );
                        ui.add_space(4.0);
                    }
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("STEALTH")
                                .size(17.0)
                                .strong()
                                .color(p.primary_container),
                        );
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("CLICKER PRO")
                                    .size(11.0)
                                    .strong()
                                    .color(p.text_muted),
                            );
                            Frame::none()
                                .fill(p.active_cyan_bg)
                                .rounding(Rounding::same(4.0))
                                .inner_margin(Margin::symmetric(5.0, 1.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("v4.1")
                                            .size(9.5)
                                            .strong()
                                            .color(p.primary_container),
                                    );
                                });
                        });
                    });
                });

                ui.add_space(18.0);
                ui.label(
                    RichText::new("NAVIGATION")
                        .size(10.0)
                        .strong()
                        .color(p.text_muted),
                );
                ui.add_space(6.0);

                // Navigation Tabs
                let nav_items = [
                    (Tab::Dashboard, "Dashboard", "Live control & timing"),
                    (Tab::AntiCheat, "Anti-Cheat & Voice", "Stealth & Anime SFX"),
                    (Tab::Presets, "Speed Presets", "One-click profiles"),
                    (Tab::Settings, "System Info", "Hotkeys & defaults"),
                ];

                for (tab, title, subtitle) in nav_items {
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

                    let resp = Frame::none()
                        .fill(fill)
                        .stroke(border)
                        .rounding(Rounding::same(8.0))
                        .inner_margin(Margin::symmetric(12.0, 8.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(title).size(13.5).strong().color(if selected {
                                        p.primary_container
                                    } else {
                                        p.text_main
                                    }),
                                );
                                ui.label(RichText::new(subtitle).size(10.5).color(p.text_muted));
                            });
                        })
                        .response
                        .interact(Sense::click());

                    if resp.clicked() {
                        self.current_tab = tab;
                    }
                    if resp.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    ui.add_space(4.0);
                }

                // Bottom footer: Live Mini Status + Theme Toggle + Engine Badge
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    let os_label = if cfg!(windows) {
                        "Rust Native • Win32 API"
                    } else if cfg!(target_os = "linux") {
                        "Rust Native • Linux"
                    } else {
                        "Rust Native"
                    };
                    ui.label(RichText::new(os_label).size(10.5).color(p.text_muted));
                    ui.add_space(8.0);

                    let toggle_txt = if self.config.is_dark_mode {
                        "☀  Switch to Light Mode"
                    } else {
                        "🌙  Switch to Dark Mode"
                    };
                    let theme_btn = Button::new(
                        RichText::new(toggle_txt)
                            .size(12.0)
                            .strong()
                            .color(p.text_main),
                    )
                    .fill(p.btn_default_bg)
                    .stroke(Stroke::new(1.0_f32, p.card_border))
                    .rounding(Rounding::same(8.0))
                    .min_size(Vec2::new(ui.available_width(), 34.0));

                    if ui.add(theme_btn).clicked() {
                        self.config.is_dark_mode = !self.config.is_dark_mode;
                        config_changed = true;
                    }
                    ui.add_space(8.0);

                    // Compact live status indicator in sidebar
                    let (dot_col, badge_bg, status_lbl) = match state {
                        EngineState::Running => (p.primary_container, p.active_cyan_bg, "ACTIVE"),
                        EngineState::Starting => (p.amber, p.amber_bg, "STARTING..."),
                        EngineState::Stopped => (p.error_red, p.card_bg, "STANDBY"),
                    };
                    Frame::none()
                        .fill(badge_bg)
                        .stroke(Stroke::new(1.0_f32, p.card_border))
                        .rounding(Rounding::same(8.0))
                        .inner_margin(Margin::symmetric(10.0, 8.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                paint_status_dot(ui, dot_col, state != EngineState::Stopped);
                                ui.label(
                                    RichText::new(status_lbl)
                                        .size(11.5)
                                        .strong()
                                        .color(dot_col),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!("Key: {}", self.config.hotkey))
                                            .size(10.5)
                                            .monospace()
                                            .color(p.text_muted),
                                    );
                                });
                            });
                        });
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

        // Top Header + Emergency Pill
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Command Dashboard")
                        .size(21.0)
                        .strong()
                        .color(p.text_main),
                );
                ui.label(
                    RichText::new("Precision macro automation with human jitter & anime voice cues")
                        .size(12.0)
                        .color(p.text_muted),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                Frame::none()
                    .fill(p.secondary_bg)
                    .stroke(Stroke::new(1.0_f32, p.secondary_border))
                    .rounding(Rounding::same(20.0))
                    .inner_margin(Margin::symmetric(12.0, 5.0))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("PANIC BREAK: [ {} ]", self.config.emergency_key))
                                .size(11.0)
                                .strong()
                                .color(p.error_red),
                        );
                    });
            });
        });
        ui.add_space(12.0);

        // A. HERO STATUS & TELEMETRY CARD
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

        Frame::none()
            .fill(hero_bg)
            .stroke(Stroke::new(1.2_f32, hero_border))
            .rounding(Rounding::same(12.0))
            .inner_margin(Margin::symmetric(16.0, 14.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    paint_status_dot(ui, dot_color, state != EngineState::Stopped);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(title_text)
                                .size(16.5)
                                .strong()
                                .color(dot_color),
                        );
                        ui.label(
                            RichText::new(subtitle_text)
                                .size(11.5)
                                .color(if state == EngineState::Stopped {
                                    p.text_muted
                                } else {
                                    p.text_main
                                }),
                        );
                    });

                    // Right telemetry chips
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // Reset counter compact button
                        let rst = Button::new(RichText::new("↺").size(14.0).color(p.text_muted))
                            .fill(p.btn_default_bg)
                            .stroke(Stroke::new(1.0_f32, p.card_border))
                            .rounding(Rounding::same(6.0))
                            .min_size(Vec2::new(28.0, 28.0));
                        if ui.add(rst).on_hover_text("Reset Click Counter").clicked() {
                            self.engine.reset_counter();
                        }

                        // Clicks counter pill
                        Frame::none()
                            .fill(p.card_elevated)
                            .stroke(Stroke::new(1.0_f32, p.card_border))
                            .rounding(Rounding::same(8.0))
                            .inner_margin(Margin::symmetric(12.0, 6.0))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("CLICKS")
                                            .size(9.0)
                                            .strong()
                                            .color(p.text_muted),
                                    );
                                    ui.label(
                                        RichText::new(format_with_commas(
                                            self.engine.click_count(),
                                        ))
                                        .monospace()
                                        .size(16.0)
                                        .strong()
                                        .color(p.primary_container),
                                    );
                                });
                            });

                        // CPS pill
                        let cps_str = self
                            .config
                            .parsed_interval_ms()
                            .map(|ms| format!("{:.1} CPS", 1000.0 / ms))
                            .unwrap_or_else(|_| "-- CPS".to_string());
                        Frame::none()
                            .fill(p.card_elevated)
                            .stroke(Stroke::new(1.0_f32, p.card_border))
                            .rounding(Rounding::same(8.0))
                            .inner_margin(Margin::symmetric(12.0, 6.0))
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("RATE")
                                            .size(9.0)
                                            .strong()
                                            .color(p.text_muted),
                                    );
                                    ui.label(
                                        RichText::new(cps_str)
                                            .monospace()
                                            .size(16.0)
                                            .strong()
                                            .color(p.primary),
                                    );
                                });
                            });
                    });
                });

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
                        ui.label(RichText::new(msg).size(12.0).strong().color(p.on_error));
                    });
            }
        }
        ui.add_space(12.0);

        // B. 2-COLUMN BALANCED CONFIGURATION CARDS
        ui.columns(2, |cols| {
            // LEFT CARD: Timing & Start Grace Delay
            Self::card_frame(p).show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(255.0);

                ui.label(
                    RichText::new("TIMING & START DELAY")
                        .size(11.0)
                        .strong()
                        .color(p.primary_container),
                );
                ui.add_space(8.0);

                ui.label(
                    RichText::new("Click Interval (milliseconds)")
                        .size(12.0)
                        .color(p.text_muted),
                );
                ui.horizontal(|ui| {
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.config.interval_ms)
                            .desired_width(94.0)
                            .font(egui::TextStyle::Monospace)
                            .text_color(p.primary_container),
                    );
                    if resp.changed() {
                        config_changed = true;
                    }
                    ui.label(RichText::new("ms").size(12.0).strong().color(p.text_muted));
                });
                ui.add_space(6.0);

                // Quick interval pills
                ui.horizontal_wrapped(|ui| {
                    for (label, val) in [
                        ("50ms", "50"),
                        ("100ms", "100"),
                        ("500ms", "500"),
                        ("1s", "1000"),
                        ("2s", "2000"),
                    ] {
                        let active = self.config.interval_ms.trim() == val;
                        if ui
                            .add(pill_button(label, active, p))
                            .clicked()
                        {
                            self.config.interval_ms = val.to_string();
                            config_changed = true;
                        }
                    }
                });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);

                // Start Grace Delay selector (fixes self-clicking STOP button)
                ui.label(
                    RichText::new("UI Start Grace Delay (prevents self-click)")
                        .size(12.0)
                        .color(p.text_muted),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for (label, ms) in [
                        ("0.5s", 500u64),
                        ("1.5s", 1500),
                        ("3.0s", 3000),
                        ("5.0s", 5000),
                    ] {
                        let active = self.config.start_delay_ms == ms;
                        if ui.add(pill_button(label, active, p)).clicked() {
                            self.config.start_delay_ms = ms;
                            config_changed = true;
                        }
                    }
                });
                ui.add_space(6.0);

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
            });

            // RIGHT CARD: Target Action & Hotkeys
            Self::card_frame(p).show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(255.0);

                ui.label(
                    RichText::new("ACTION TARGET & HOTKEYS")
                        .size(11.0)
                        .strong()
                        .color(p.primary_container),
                );
                ui.add_space(8.0);

                // Action Mode Segmented Pills
                ui.horizontal(|ui| {
                    let is_mouse = self.config.action_mode == "Mouse";
                    if ui.add(pill_button("Mouse Click", is_mouse, p)).clicked() {
                        self.config.action_mode = "Mouse".to_string();
                        config_changed = true;
                    }
                    if ui.add(pill_button("Keyboard Key", !is_mouse, p)).clicked() {
                        self.config.action_mode = "Keyboard".to_string();
                        config_changed = true;
                    }
                });
                ui.add_space(8.0);

                if self.config.action_mode == "Mouse" {
                    ui.label(RichText::new("Mouse Button").size(11.5).color(p.text_muted));
                    ui.horizontal(|ui| {
                        for btn_name in ["Left", "Right", "Middle"] {
                            let active = self.config.click_type == btn_name;
                            if ui.add(pill_button(btn_name, active, p)).clicked() {
                                self.config.click_type = btn_name.to_string();
                                config_changed = true;
                            }
                        }
                    });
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
                    ui.add_space(4.0);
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

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);

                egui::Grid::new("hotkey_grid")
                    .num_columns(2)
                    .spacing([10.0, 8.0])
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
                            .width(155.0)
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
                            .width(155.0)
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
            });
        });
        ui.add_space(12.0);

        // C. COMPACT STEALTH & ANIME VOICE STRIP
        Frame::none()
            .fill(p.purple_bg)
            .stroke(Stroke::new(1.0_f32, p.tertiary_purple_dark))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::symmetric(14.0, 10.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("STEALTH & SFX")
                            .size(10.5)
                            .strong()
                            .color(p.tertiary_purple),
                    );
                    ui.add_space(6.0);

                    if ui
                        .checkbox(
                            &mut self.config.human_mode,
                            RichText::new("Human Jitter (±8%)").size(12.0),
                        )
                        .changed()
                    {
                        config_changed = true;
                    }
                    ui.add_space(6.0);

                    let api_lbl = if cfg!(windows) {
                        "Win32 SendInput"
                    } else {
                        "Low-Level Input"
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
                    ui.add_space(6.0);

                    if ui
                        .checkbox(
                            &mut self.config.sound_enabled,
                            RichText::new(format!("Voice: {}", self.config.sound_pack))
                                .size(12.0),
                        )
                        .changed()
                    {
                        config_changed = true;
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let preview_btn = Button::new(
                            RichText::new("▶ Test Voice")
                                .size(11.0)
                                .strong()
                                .color(p.tertiary_purple),
                        )
                        .fill(p.card_bg)
                        .stroke(Stroke::new(1.0_f32, p.tertiary_purple_dark))
                        .rounding(Rounding::same(6.0));
                        if ui.add(preview_btn).clicked() {
                            play_sound(
                                SoundEvent::Start,
                                true,
                                self.config.use_anime_voice(),
                                self.config.sound_volume,
                            );
                        }
                    });
                });
            });
        ui.add_space(14.0);

        // D. ERGONOMIC PRIMARY CTA BAR (72% Start/Stop + 28% Panic Stop)
        let total_w = ui.available_width();
        let gap = 10.0;
        let primary_w = (total_w - gap) * 0.72;
        let panic_w = (total_w - gap) * 0.28;

        ui.horizontal(|ui| {
            let (btn_text, btn_fill, btn_fg, btn_stroke) = match state {
                EngineState::Stopped => (
                    format!("▶  START AUTO CLICKER ({})", self.config.hotkey),
                    p.primary_container,
                    p.on_primary,
                    Stroke::NONE,
                ),
                EngineState::Starting => {
                    let rem = countdown.map(|(s, _)| s).unwrap_or(0.0);
                    (
                        format!("⏳  CANCEL COUNTDOWN ({:.1}s)", rem),
                        p.amber,
                        Color32::from_rgb(0x1b, 0x13, 0x03),
                        Stroke::NONE,
                    )
                }
                EngineState::Running => (
                    format!("⏸  STOP AUTO CLICKER ({})", self.config.hotkey),
                    p.card_bright,
                    if self.config.is_dark_mode {
                        p.primary
                    } else {
                        Color32::WHITE
                    },
                    Stroke::new(1.5_f32, p.primary_container),
                ),
            };

            let main_btn = Button::new(RichText::new(btn_text).size(15.0).strong().color(btn_fg))
                .fill(btn_fill)
                .stroke(btn_stroke)
                .rounding(Rounding::same(10.0))
                .min_size(Vec2::new(primary_w, 46.0));

            if ui.add(main_btn).clicked() {
                self.toggle_from_ui_button();
            }

            let em_btn = Button::new(
                RichText::new(format!("🛑 PANIC ({})", self.config.emergency_key))
                    .size(13.5)
                    .strong()
                    .color(p.on_error),
            )
            .fill(p.error_bg)
            .stroke(Stroke::new(1.0_f32, p.secondary_border))
            .rounding(Rounding::same(10.0))
            .min_size(Vec2::new(panic_w, 46.0));

            if ui.add(em_btn).clicked() {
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
            RichText::new("Configure process disguise, human timing jitter, and Japanese anime girl sound cues")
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
                ui.label(
                    RichText::new("ANIME VOICE & AUDIO FEEDBACK")
                        .size(11.0)
                        .strong()
                        .color(p.tertiary_purple),
                );
                ui.add_space(8.0);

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

                // Volume Slider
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
                ui.add_space(10.0);

                // Interactive Voice Preview Buttons
                ui.label(
                    RichText::new("Preview Embedded Voice Lines:")
                        .size(11.5)
                        .color(p.text_muted),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    let preview_items = [
                        ("▶ Start (\"Sutaato! Ikuyo!\")", SoundEvent::Start, p.primary_container),
                        ("▶ Stop (\"Sutoppu! Otsukaresama!\")", SoundEvent::Stop, p.tertiary_purple),
                        ("▶ Panic (\"Kya! Kinkyuu Teishi!\")", SoundEvent::Emergency, p.error_red),
                    ];
                    for (label, event, accent) in preview_items {
                        let btn = Button::new(RichText::new(label).size(12.0).strong().color(accent))
                            .fill(p.btn_default_bg)
                            .stroke(Stroke::new(1.0_f32, p.card_border))
                            .rounding(Rounding::same(8.0))
                            .min_size(Vec2::new(0.0, 32.0));
                        if ui.add(btn).clicked() {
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
            ui.label(
                RichText::new("EVASION & PROCESS STEALTH")
                    .size(11.0)
                    .strong()
                    .color(p.primary_container),
            );
            ui.add_space(8.0);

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
                    RichText::new("Human Mode Jitter — randomizes click intervals (±8%) & hold duration (25–50ms)")
                        .size(12.5),
                )
                .changed()
            {
                config_changed = true;
            }
            if ui
                .checkbox(
                    &mut self.config.sendinput_mode,
                    RichText::new("Low-Level Windows SendInput API — uses hardware scancodes for DirectInput games")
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
                "Ultra Fast CPS",
                "50",
                "20 CPS",
                "Ideal for rapid-fire clickers & fast spam loops.",
            ),
            (
                "Balanced Gaming",
                "100",
                "10 CPS",
                "Optimal for Minecraft, Roblox & Action RPGs.",
            ),
            (
                "Anti-Detect Stealth",
                "500",
                "2 CPS",
                "Safe human clicking rhythm with low detection risk.",
            ),
            (
                "Slow Automation",
                "1000",
                "1 CPS",
                "Steady 1 click per second for background tasks.",
            ),
            (
                "AFK / Idle Macro",
                "2000",
                "0.5 CPS",
                "Relaxed 2-second interval for long AFK sessions.",
            ),
        ];

        for chunk in presets.chunks(2) {
            ui.columns(2, |cols| {
                for (i, &(title, val, cps, desc)) in chunk.iter().enumerate() {
                    let active = self.config.interval_ms.trim() == val;
                    let border = if active {
                        p.primary_container
                    } else {
                        p.card_border
                    };
                    let fill = if active {
                        p.active_cyan_bg
                    } else {
                        p.card_bg
                    };

                    Frame::none()
                        .fill(fill)
                        .stroke(Stroke::new(1.0_f32, border))
                        .rounding(Rounding::same(10.0))
                        .inner_margin(Margin::symmetric(14.0, 12.0))
                        .show(&mut cols[i], |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(title)
                                        .size(14.0)
                                        .strong()
                                        .color(if active {
                                            p.primary_container
                                        } else {
                                            p.text_main
                                        }),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    Frame::none()
                                        .fill(p.card_elevated)
                                        .rounding(Rounding::same(5.0))
                                        .inner_margin(Margin::symmetric(7.0, 2.0))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new(format!("{val}ms • {cps}"))
                                                    .monospace()
                                                    .size(10.5)
                                                    .strong()
                                                    .color(p.primary),
                                            );
                                        });
                                });
                            });
                            ui.add_space(4.0);
                            ui.label(RichText::new(desc).size(11.5).color(p.text_muted));
                            ui.add_space(10.0);

                            let btn_lbl = if active { "✓ Active" } else { "Apply Profile" };
                            let btn = Button::new(
                                RichText::new(btn_lbl)
                                    .size(12.0)
                                    .strong()
                                    .color(if active {
                                        p.on_primary
                                    } else {
                                        p.primary_container
                                    }),
                            )
                            .fill(if active {
                                p.primary_container
                            } else {
                                p.btn_default_bg
                            })
                            .stroke(Stroke::new(1.0_f32, border))
                            .rounding(Rounding::same(7.0))
                            .min_size(Vec2::new(ui.available_width(), 30.0));

                            if ui.add(btn).clicked() {
                                selected_val = Some(val);
                            }
                        });
                }
            });
            ui.add_space(10.0);
        }

        if let Some(val) = selected_val {
            self.config.interval_ms = val.to_string();
            self.sync_and_save_config(ctx);
            self.current_tab = Tab::Dashboard;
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
            RichText::new("Runtime engine diagnostics, hotkey summary, and configuration management")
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
            ui.label(
                RichText::new("ENGINE TELEMETRY")
                    .size(11.0)
                    .strong()
                    .color(p.primary_container),
            );
            ui.add_space(8.0);

            let rows = [
                ("Edition", "Stealth Clicker Pro v4.1.0 — Native Rust"),
                ("Platform", platform_str),
                ("Audio Engine", "Rodio MP3 (Embedded Anime Girl JP Voice Pack)"),
                ("Debounce Guard", "320ms toggle debounce + 75ms post-sim shield"),
                ("Config File", &config_path_str),
            ];

            egui::Grid::new("settings_info_grid")
                .num_columns(2)
                .spacing([16.0, 8.0])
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
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Reset Settings")
                            .size(13.5)
                            .strong()
                            .color(p.text_main),
                    );
                    ui.label(
                        RichText::new("Restore default interval (500ms), 1.5s grace delay, hotkeys, and Anime Voice SFX.")
                            .size(11.5)
                            .color(p.text_muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let reset_btn = Button::new(
                        RichText::new("↺ Restore Defaults")
                            .size(12.0)
                            .strong()
                            .color(p.error_red),
                    )
                    .fill(p.secondary_bg)
                    .stroke(Stroke::new(1.0_f32, p.secondary_border))
                    .rounding(Rounding::same(8.0))
                    .min_size(Vec2::new(136.0, 32.0));

                    if ui.add(reset_btn).clicked() {
                        self.config = AppConfig::default();
                        self.sync_and_save_config(ctx);
                    }
                });
            });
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

        // Smooth animation repaint while starting countdown is active
        if self.engine.state() == EngineState::Starting {
            ctx.request_repaint_after(std::time::Duration::from_millis(33));
        }

        let p = palette(self.config.is_dark_mode);

        self.render_sidebar(ctx, p);

        egui::CentralPanel::default()
            .frame(
                Frame::none()
                    .fill(p.bg)
                    .inner_margin(Margin::symmetric(22.0, 18.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| match self.current_tab {
                    Tab::Dashboard => self.render_dashboard(ui, ctx, p),
                    Tab::AntiCheat => self.render_anticheat(ui, ctx, p),
                    Tab::Presets => self.render_presets(ui, ctx, p),
                    Tab::Settings => self.render_settings(ui, ctx, p),
                });
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.config.save();
        self.engine.stop();
        self.listeners.stop();
    }
}

fn pill_button<'a>(label: &'a str, active: bool, p: Palette) -> Button<'a> {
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
    .min_size(Vec2::new(56.0, 28.0))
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

fn paint_status_dot(ui: &mut egui::Ui, color: Color32, glowing: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(16.0, 16.0), Sense::hover());
    let center = rect.center();
    let painter = ui.painter();
    if glowing {
        let halo = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 60);
        painter.circle_filled(center, 8.0, halo);
    }
    painter.circle_filled(center, 4.8, color);
}

fn load_logo_texture(ctx: &egui::Context) -> Option<TextureHandle> {
    let img = image::load_from_memory(APP_ICON_PNG).ok()?.into_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_image = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture("stealth_logo", color_image, TextureOptions::LINEAR))
}

fn format_with_commas(n: u64) -> String {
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
