use crate::config::AppConfig;
use crate::engine::{AutoClickerEngine, RunSettings};
use crate::listeners::GlobalInputListeners;
use crate::theme::{apply_visuals, palette, Palette};
use egui::{Align, Button, ComboBox, Frame, Layout, Margin, RichText, Rounding, Stroke, Vec2};
use std::sync::{Arc, Mutex};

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

    fn toggle_clicking(&mut self) {
        match self.config.parsed_interval_ms() {
            Ok(interval_ms) => {
                if let Ok(mut err) = self.last_error.lock() {
                    *err = None;
                }
                self.engine.toggle(RunSettings {
                    interval_ms,
                    click_type: self.config.effective_click_type(),
                    human_mode: self.config.human_mode,
                    sendinput_mode: self.config.sendinput_mode,
                    sound_enabled: self.config.sound_enabled,
                });
            }
            Err(msg) => {
                if let Ok(mut err) = self.last_error.lock() {
                    *err = Some(msg);
                }
            }
        }
    }

    fn render_sidebar(&mut self, ctx: &egui::Context, p: Palette) {
        let mut config_changed = false;

        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(220.0)
            .frame(
                Frame::none()
                    .fill(p.surface_dim)
                    .stroke(Stroke::new(1.0_f32, p.card_border))
                    .inner_margin(Margin::symmetric(14.0, 18.0)),
            )
            .show(ctx, |ui| {
                // Branding
                ui.label(
                    RichText::new("⚡ STEALTH")
                        .size(20.0)
                        .strong()
                        .color(p.primary_container),
                );
                ui.label(
                    RichText::new("CLICKER PRO")
                        .size(14.0)
                        .strong()
                        .color(p.text_muted),
                );
                ui.add_space(22.0);

                // Navigation buttons
                let nav_items = [
                    (Tab::Dashboard, "❖  Dashboard"),
                    (Tab::AntiCheat, "🛡  Anti-Cheat"),
                    (Tab::Presets, "⚡  Presets"),
                    (Tab::Settings, "⚙  Settings"),
                ];

                for (tab, label) in nav_items {
                    let selected = self.current_tab == tab;
                    let fill = if selected {
                        p.active_cyan_bg
                    } else {
                        p.surface_dim
                    };
                    let text_color = if selected {
                        p.primary_container
                    } else {
                        p.text_muted
                    };
                    let stroke = if selected {
                        Stroke::new(1.0_f32, p.primary_container)
                    } else {
                        Stroke::NONE
                    };

                    let btn = Button::new(RichText::new(label).size(13.5).strong().color(text_color))
                        .fill(fill)
                        .stroke(stroke)
                        .rounding(Rounding::same(6.0))
                        .min_size(Vec2::new(ui.available_width(), 38.0));

                    if ui.add(btn).clicked() {
                        self.current_tab = tab;
                    }
                    ui.add_space(4.0);
                }

                // Footer pinned at bottom
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    let os_label = if cfg!(windows) {
                        "Windows Native (Rust)"
                    } else if cfg!(target_os = "linux") {
                        "Linux Native (Rust)"
                    } else {
                        "Cross-Platform (Rust)"
                    };
                    ui.label(
                        RichText::new(format!("v3.2.0 Pro Native\nEngine: {os_label}"))
                            .size(11.0)
                            .color(p.text_muted),
                    );
                    ui.add_space(10.0);

                    let toggle_txt = if self.config.is_dark_mode {
                        "🌙  Dark Mode"
                    } else {
                        "☀  Light Mode"
                    };
                    let theme_btn = Button::new(
                        RichText::new(toggle_txt)
                            .size(12.5)
                            .strong()
                            .color(p.text_main),
                    )
                    .fill(p.btn_default_bg)
                    .stroke(Stroke::new(1.0_f32, p.card_border))
                    .rounding(Rounding::same(6.0))
                    .min_size(Vec2::new(ui.available_width(), 34.0));

                    if ui.add(theme_btn).clicked() {
                        self.config.is_dark_mode = !self.config.is_dark_mode;
                        config_changed = true;
                    }
                });
            });

        if config_changed {
            self.sync_and_save_config(ctx);
        }
    }

    fn render_dashboard(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let mut config_changed = false;
        let is_running = self.engine.is_running();

        ui.label(
            RichText::new("STEALTH CLICKER DASHBOARD")
                .size(18.0)
                .strong()
                .color(p.primary),
        );
        ui.add_space(8.0);

        // A. Emergency Banner
        Frame::none()
            .fill(p.secondary_bg)
            .stroke(Stroke::new(1.0_f32, p.secondary_border))
            .rounding(Rounding::same(6.0))
            .inner_margin(Margin::symmetric(12.0, 8.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(format!(
                        "⚠  EMERGENCY BREAK: Press [ {} ] or [ ESC ] to immediately stop all operations!",
                        self.config.emergency_key
                    ))
                    .size(12.5)
                    .strong()
                    .color(p.error_red),
                );
            });
        ui.add_space(10.0);

        // B. Status Card
        let (status_bg, status_border, status_icon, status_title, status_color, status_sub, sub_color) =
            if is_running {
                (
                    p.active_cyan_bg,
                    p.primary_container,
                    "🟢",
                    "STATUS: RUNNING",
                    p.primary_container,
                    format!(
                        "Clicking every ~{} ms. Press [{}] for Emergency Break!",
                        self.config.interval_ms, self.config.emergency_key
                    ),
                    p.text_main,
                )
            } else {
                (
                    p.card_bg,
                    p.error_red,
                    "🔴",
                    "STATUS: OFF",
                    p.error_red,
                    "Press Trigger Shortcut to Start Auto Clicker".to_string(),
                    p.text_muted,
                )
            };

        Frame::none()
            .fill(status_bg)
            .stroke(Stroke::new(1.0_f32, status_border))
            .rounding(Rounding::same(6.0))
            .inner_margin(Margin::symmetric(14.0, 12.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(status_icon).size(24.0));
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(status_title).size(16.0).strong().color(status_color));
                        ui.label(RichText::new(status_sub).size(12.0).color(sub_color));
                    });
                });
            });
        ui.add_space(10.0);

        // Inline validation error if any
        if let Ok(err_guard) = self.last_error.lock() {
            if let Some(msg) = err_guard.as_ref() {
                Frame::none()
                    .fill(p.error_bg)
                    .stroke(Stroke::new(1.0_f32, p.secondary_border))
                    .rounding(Rounding::same(6.0))
                    .inner_margin(Margin::symmetric(12.0, 6.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(msg).size(12.0).strong().color(p.on_error));
                    });
                ui.add_space(8.0);
            }
        }

        // C. Core Configuration Card
        Frame::none()
            .fill(p.card_bg)
            .stroke(Stroke::new(1.0_f32, p.card_border))
            .rounding(Rounding::same(6.0))
            .inner_margin(Margin::symmetric(14.0, 12.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                ui.label(
                    RichText::new("⏱  Click Interval (ms)")
                        .size(12.5)
                        .strong()
                        .color(p.text_muted),
                );
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.config.interval_ms)
                            .desired_width(96.0)
                            .font(egui::TextStyle::Monospace)
                            .text_color(p.primary_container),
                    );
                    if resp.changed() {
                        config_changed = true;
                    }
                    ui.label(
                        RichText::new("ms  (1000 ms = 1 sec)")
                            .size(12.0)
                            .color(p.text_muted),
                    );
                });
                ui.add_space(8.0);

                // Preset quick buttons
                ui.horizontal_wrapped(|ui| {
                    for (label, val) in [
                        ("50ms", "50"),
                        ("100ms", "100"),
                        ("500ms", "500"),
                        ("1000ms", "1000"),
                        ("2000ms", "2000"),
                    ] {
                        let active = self.config.interval_ms.trim() == val;
                        let btn = Button::new(
                            RichText::new(label)
                                .monospace()
                                .strong()
                                .size(12.0)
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
                        .min_size(Vec2::new(66.0, 28.0));

                        if ui.add(btn).clicked() {
                            self.config.interval_ms = val.to_string();
                            config_changed = true;
                        }
                    }
                });

                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);

                egui::Grid::new("config_grid")
                    .num_columns(2)
                    .spacing([14.0, 10.0])
                    .show(ui, |ui| {
                        // Row 1: Trigger Shortcut
                        ui.label(
                            RichText::new("⌨  Trigger Shortcut:")
                                .size(12.5)
                                .strong()
                                .color(p.text_muted),
                        );
                        ComboBox::from_id_salt("trigger_hotkey_combo")
                            .selected_text(
                                RichText::new(&self.config.hotkey)
                                    .strong()
                                    .color(p.primary),
                            )
                            .width(190.0)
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

                        // Row 2: Emergency Key
                        ui.label(
                            RichText::new("🚨  Emergency Key:")
                                .size(12.5)
                                .strong()
                                .color(p.error_red),
                        );
                        ComboBox::from_id_salt("emergency_key_combo")
                            .selected_text(
                                RichText::new(&self.config.emergency_key)
                                    .strong()
                                    .color(p.primary),
                            )
                            .width(190.0)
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

                        // Row 3: Action Type
                        ui.label(
                            RichText::new("⚡  Action Type:")
                                .size(12.5)
                                .strong()
                                .color(p.text_muted),
                        );
                        ui.horizontal(|ui| {
                            if ui
                                .radio_value(
                                    &mut self.config.action_mode,
                                    "Mouse".to_string(),
                                    RichText::new("Mouse Click").strong(),
                                )
                                .changed()
                            {
                                config_changed = true;
                            }
                            if ui
                                .radio_value(
                                    &mut self.config.action_mode,
                                    "Keyboard".to_string(),
                                    RichText::new("Keyboard Key").strong(),
                                )
                                .changed()
                            {
                                config_changed = true;
                            }
                        });
                        ui.end_row();

                        // Row 4: Mouse Button OR Keyboard Key
                        if self.config.action_mode == "Mouse" {
                            ui.label(
                                RichText::new("🖱  Mouse Button:")
                                    .size(12.5)
                                    .strong()
                                    .color(p.text_muted),
                            );
                            ui.horizontal(|ui| {
                                for btn_name in ["Left", "Right", "Middle"] {
                                    if ui
                                        .radio_value(
                                            &mut self.config.click_type,
                                            btn_name.to_string(),
                                            RichText::new(btn_name).strong(),
                                        )
                                        .changed()
                                    {
                                        config_changed = true;
                                    }
                                }
                            });
                            ui.end_row();
                        } else {
                            ui.label(
                                RichText::new("⌨  Key to Press:")
                                    .size(12.5)
                                    .strong()
                                    .color(p.text_muted),
                            );
                            ui.vertical(|ui| {
                                ui.horizontal_wrapped(|ui| {
                                    for kp in [
                                        "F", "Space", "Enter", "Tab", "E", "Q", "W", "A", "S", "D",
                                    ] {
                                        let active =
                                            self.config.custom_key.eq_ignore_ascii_case(kp);
                                        let btn = Button::new(
                                            RichText::new(kp)
                                                .monospace()
                                                .strong()
                                                .size(11.5)
                                                .color(if active {
                                                    p.on_primary
                                                } else {
                                                    p.primary
                                                }),
                                        )
                                        .fill(if active {
                                            p.primary_container
                                        } else {
                                            p.btn_default_bg
                                        })
                                        .stroke(Stroke::new(1.0_f32, p.card_border));

                                        if ui.add(btn).clicked() {
                                            self.config.custom_key = kp.to_string();
                                            config_changed = true;
                                        }
                                    }
                                });
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Custom Key:")
                                            .size(11.5)
                                            .color(p.text_muted),
                                    );
                                    let resp = ui.add(
                                        egui::TextEdit::singleline(&mut self.config.custom_key)
                                            .desired_width(80.0)
                                            .font(egui::TextStyle::Monospace)
                                            .text_color(p.primary_container),
                                    );
                                    if resp.changed() {
                                        config_changed = true;
                                    }
                                });
                            });
                            ui.end_row();
                        }
                    });
            });
        ui.add_space(10.0);

        // D. Anti-Cheat Stealth Quick Card
        Frame::none()
            .fill(p.card_bg)
            .stroke(Stroke::new(1.0_f32, p.tertiary_purple_dark))
            .rounding(Rounding::same(6.0))
            .inner_margin(Margin::symmetric(14.0, 10.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("🛡  Anti-Cheat Stealth Features")
                        .size(13.0)
                        .strong()
                        .color(p.tertiary_purple),
                );
                ui.add_space(4.0);

                if ui
                    .checkbox(
                        &mut self.config.human_mode,
                        RichText::new(
                            "🧠  Human Mode Jitter (Randomizes delay by ±8% & hold 25-50ms to simulate human timing)",
                        )
                        .size(12.0),
                    )
                    .changed()
                {
                    config_changed = true;
                }

                let api_text = if cfg!(windows) {
                    "⚙  Low-Level Windows SendInput API (DirectInput hardware scancode evasion)"
                } else {
                    "⚙  Low-Level Clicking Engine (ydotool / Cross-Platform)"
                };
                if ui
                    .checkbox(
                        &mut self.config.sendinput_mode,
                        RichText::new(api_text).size(12.0),
                    )
                    .changed()
                {
                    config_changed = true;
                }
            });
        ui.add_space(12.0);

        // E. Counter & Action Buttons
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Total Clicks:")
                    .size(13.0)
                    .strong()
                    .color(p.text_muted),
            );
            ui.label(
                RichText::new(format_with_commas(self.engine.click_count()))
                    .monospace()
                    .size(18.0)
                    .strong()
                    .color(p.primary_container),
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let reset_btn = Button::new(
                    RichText::new("🔄  Reset Counter")
                        .size(12.0)
                        .strong()
                        .color(p.text_muted),
                )
                .fill(p.btn_default_bg)
                .stroke(Stroke::new(1.0_f32, p.card_border));
                if ui.add(reset_btn).clicked() {
                    self.engine.reset_counter();
                }
            });
        });
        ui.add_space(8.0);

        // Main Start/Stop Button
        let (btn_text, btn_fill, btn_fg) = if is_running {
            (
                format!("⏸  STOP AUTO CLICKER ({})", self.config.hotkey),
                p.card_bright,
                if self.config.is_dark_mode {
                    p.text_main
                } else {
                    egui::Color32::WHITE
                },
            )
        } else {
            (
                format!("▶  START AUTO CLICKER ({})", self.config.hotkey),
                p.primary_container,
                p.on_primary,
            )
        };

        let main_btn = Button::new(RichText::new(btn_text).size(15.0).strong().color(btn_fg))
            .fill(btn_fill)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(6.0))
            .min_size(Vec2::new(ui.available_width(), 44.0));

        if ui.add(main_btn).clicked() {
            self.toggle_clicking();
        }
        ui.add_space(8.0);

        // Emergency Stop Button
        let em_btn = Button::new(
            RichText::new(format!(
                "🛑  EMERGENCY STOP ({})",
                self.config.emergency_key
            ))
            .size(13.0)
            .strong()
            .color(p.on_error),
        )
        .fill(p.error_bg)
        .stroke(Stroke::new(1.0_f32, p.secondary_border))
        .rounding(Rounding::same(6.0))
        .min_size(Vec2::new(ui.available_width(), 34.0));

        if ui.add(em_btn).clicked() {
            self.engine.emergency_stop();
        }

        if config_changed {
            self.sync_and_save_config(ctx);
        }
    }

    fn render_anticheat(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: Palette) {
        let mut config_changed = false;

        ui.label(
            RichText::new("ANTI-CHEAT STEALTH PROFILES")
                .size(18.0)
                .strong()
                .color(p.tertiary_purple),
        );
        ui.add_space(14.0);

        Frame::none()
            .fill(p.card_bg)
            .stroke(Stroke::new(1.0_f32, p.card_border))
            .rounding(Rounding::same(6.0))
            .inner_margin(Margin::symmetric(16.0, 16.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                ui.label(
                    RichText::new("🕵  Window Title Disguise (Evasion):")
                        .size(14.0)
                        .strong()
                        .color(p.text_main),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Changes taskbar & window title to evade process telemetry scanners.")
                        .size(12.0)
                        .color(p.text_muted),
                );
                ui.add_space(10.0);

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

                ui.add_space(14.0);

                if ui
                    .checkbox(
                        &mut self.config.sound_enabled,
                        RichText::new("🔊  Play Audio Beep on Start / Stop toggle").size(13.0),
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
            RichText::new("SAVED PRESETS & PROFILES")
                .size(18.0)
                .strong()
                .color(p.primary_container),
        );
        ui.add_space(14.0);

        let presets = [
            (
                "⚡ Ultra Fast CPS (50ms)",
                "50",
                "Ideal for fast spamming clickers & rapid fire.",
            ),
            (
                "🎯 Balanced Gaming (100ms)",
                "100",
                "Optimal for Minecraft, Roblox & Action RPGs.",
            ),
            (
                "🛡 Anti-Detect Stealth (500ms)",
                "500",
                "Standard safe human clicking speed.",
            ),
            (
                "⏱ Slow Automation (1000ms)",
                "1000",
                "1 click per second for background work.",
            ),
            (
                "⌛ Long Interval (2000ms)",
                "2000",
                "2 seconds delay for idle AFK scripts.",
            ),
        ];

        for (title, val, desc) in presets {
            Frame::none()
                .fill(p.card_bg)
                .stroke(Stroke::new(1.0_f32, p.card_border))
                .rounding(Rounding::same(6.0))
                .inner_margin(Margin::symmetric(14.0, 12.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(title).size(14.0).strong().color(p.primary));
                            ui.label(RichText::new(desc).size(12.0).color(p.text_muted));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let btn = Button::new(
                                RichText::new("Load Preset")
                                    .size(12.0)
                                    .strong()
                                    .color(p.primary_container),
                            )
                            .fill(p.btn_default_bg)
                            .stroke(Stroke::new(1.0_f32, p.card_border))
                            .min_size(Vec2::new(96.0, 30.0));

                            if ui.add(btn).clicked() {
                                selected_val = Some(val);
                            }
                        });
                    });
                });
            ui.add_space(8.0);
        }

        if let Some(val) = selected_val {
            self.config.interval_ms = val.to_string();
            self.sync_and_save_config(ctx);
            self.current_tab = Tab::Dashboard;
        }
    }

    fn render_settings(&self, ui: &mut egui::Ui, p: Palette) {
        ui.label(
            RichText::new("GENERAL SETTINGS")
                .size(18.0)
                .strong()
                .color(p.text_main),
        );
        ui.add_space(14.0);

        let platform_str = if cfg!(windows) {
            "Windows (Native Rust + Win32 DirectInput SendInput API)"
        } else if cfg!(target_os = "linux") {
            "Linux (Native Rust + ydotool Engine)"
        } else {
            "Cross-Platform Native Rust"
        };

        let config_path_str = AppConfig::config_path()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "~/.stealth_clicker_config.json".to_string());

        let info = format!(
            "• Stealth Clicker Pro v3.2.0 — Native Rust Edition\n\
             • Operating System Detected: {platform_str}\n\
             • Global Hotkey Listeners: Low-level Win32 Async Key State Polling\n\
             • Emergency Break Key: Immediate atomic thread interrupt\n\
             • Config File (auto-saved): {config_path_str}\n\n\
             Press [ ESC ] anytime to trigger Emergency Break.\n\n\
             Performance Advantages (Rust Native):\n\
             • Standalone single executable — zero Python / Tkinter runtime overhead\n\
             • Direct Win32 SendInput hardware scan codes for game compatibility\n\
             • Ultra-low CPU & memory footprint with sub-millisecond timing precision"
        );

        Frame::none()
            .fill(p.card_bg)
            .stroke(Stroke::new(1.0_f32, p.card_border))
            .rounding(Rounding::same(6.0))
            .inner_margin(Margin::symmetric(16.0, 16.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(info).size(13.0).color(p.text_muted));
            });
    }
}

impl eframe::App for StealthClickerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_applied_dark != Some(self.config.is_dark_mode) {
            apply_visuals(ctx, self.config.is_dark_mode);
            self.last_applied_dark = Some(self.config.is_dark_mode);
        }

        let p = palette(self.config.is_dark_mode);

        self.render_sidebar(ctx, p);

        egui::CentralPanel::default()
            .frame(
                Frame::none()
                    .fill(p.bg)
                    .inner_margin(Margin::symmetric(20.0, 16.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| match self.current_tab {
                    Tab::Dashboard => self.render_dashboard(ui, ctx, p),
                    Tab::AntiCheat => self.render_anticheat(ui, ctx, p),
                    Tab::Presets => self.render_presets(ui, ctx, p),
                    Tab::Settings => self.render_settings(ui, p),
                });
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.config.save();
        self.engine.stop();
        self.listeners.stop();
    }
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
