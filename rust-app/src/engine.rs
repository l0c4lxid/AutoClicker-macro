use crate::input::{perform_key_press, perform_mouse_click};
use crate::sound::{play_beep, play_emergency_beep};
use rand::Rng;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct RunSettings {
    pub interval_ms: f64,
    pub click_type: String,
    pub human_mode: bool,
    pub sendinput_mode: bool,
    pub sound_enabled: bool,
}

impl Default for RunSettings {
    fn default() -> Self {
        Self {
            interval_ms: 500.0,
            click_type: "Left".to_string(),
            human_mode: true,
            sendinput_mode: true,
            sound_enabled: true,
        }
    }
}

#[derive(Clone)]
pub struct AutoClickerEngine {
    running: Arc<AtomicBool>,
    simulating: Arc<AtomicBool>,
    click_count: Arc<AtomicU64>,
    settings: Arc<Mutex<RunSettings>>,
    egui_ctx: Arc<Mutex<Option<egui::Context>>>,
}

impl AutoClickerEngine {
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            simulating: Arc::new(AtomicBool::new(false)),
            click_count: Arc::new(AtomicU64::new(0)),
            settings: Arc::new(Mutex::new(RunSettings::default())),
            egui_ctx: Arc::new(Mutex::new(None)),
        }
    }

    pub fn set_egui_ctx(&self, ctx: egui::Context) {
        if let Ok(mut guard) = self.egui_ctx.lock() {
            *guard = Some(ctx);
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    pub fn is_simulating(&self) -> bool {
        self.simulating.load(Ordering::SeqCst)
    }

    pub fn click_count(&self) -> u64 {
        self.click_count.load(Ordering::Relaxed)
    }

    pub fn reset_counter(&self) {
        self.click_count.store(0, Ordering::Relaxed);
        self.request_repaint();
    }

    fn request_repaint(&self) {
        if let Ok(guard) = self.egui_ctx.lock() {
            if let Some(ctx) = guard.as_ref() {
                ctx.request_repaint();
            }
        }
    }

    pub fn start(&self, new_settings: RunSettings) {
        if self
            .running
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return;
        }

        let sound_enabled = new_settings.sound_enabled;
        if let Ok(mut guard) = self.settings.lock() {
            *guard = new_settings;
        }

        play_beep(850, 150, sound_enabled);
        self.request_repaint();

        let running = Arc::clone(&self.running);
        let simulating = Arc::clone(&self.simulating);
        let click_count = Arc::clone(&self.click_count);
        let settings = Arc::clone(&self.settings);
        let egui_ctx = Arc::clone(&self.egui_ctx);

        thread::spawn(move || {
            let mut rng = rand::thread_rng();

            while running.load(Ordering::SeqCst) {
                let cfg = match settings.lock() {
                    Ok(g) => g.clone(),
                    Err(_) => break,
                };

                let base_delay_sec = (cfg.interval_ms / 1000.0).max(0.001);

                // 1. Human Mode Jitter Calculation (±8% delay, 25-50ms hold)
                let (actual_delay, hold_duration) = if cfg.human_mode {
                    let jitter: f64 = rng.gen_range(0.92..=1.08);
                    let delay = (base_delay_sec * jitter).max(0.001);
                    let hold = rng.gen_range(0.025..=0.050);
                    (
                        Duration::from_secs_f64(delay),
                        Duration::from_secs_f64(hold),
                    )
                } else {
                    (
                        Duration::from_secs_f64(base_delay_sec),
                        Duration::from_millis(20),
                    )
                };

                // 2. Execution (Mouse vs Keyboard Key)
                let c_type = cfg.click_type.trim();
                simulating.store(true, Ordering::SeqCst);
                if matches!(c_type, "Left" | "Right" | "Middle") {
                    perform_mouse_click(c_type, hold_duration, cfg.sendinput_mode);
                } else {
                    let target_key = c_type.trim_start_matches("Key:").trim();
                    perform_key_press(target_key, hold_duration, cfg.sendinput_mode);
                }
                simulating.store(false, Ordering::SeqCst);

                click_count.fetch_add(1, Ordering::Relaxed);
                if let Ok(guard) = egui_ctx.lock() {
                    if let Some(ctx) = guard.as_ref() {
                        ctx.request_repaint();
                    }
                }

                // High-precision sleep loop for instant emergency break responsiveness
                let start = Instant::now();
                while running.load(Ordering::SeqCst) {
                    let elapsed = start.elapsed();
                    if elapsed >= actual_delay {
                        break;
                    }
                    let remaining = actual_delay - elapsed;
                    thread::sleep(remaining.min(Duration::from_millis(10)));
                }
            }
        });
    }

    pub fn stop(&self) {
        if self
            .running
            .compare_exchange(true, false, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            let sound_enabled = self
                .settings
                .lock()
                .map(|g| g.sound_enabled)
                .unwrap_or(true);
            play_beep(450, 150, sound_enabled);
            self.request_repaint();
        }
    }

    pub fn emergency_stop(&self) {
        if self
            .running
            .compare_exchange(true, false, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            let sound_enabled = self
                .settings
                .lock()
                .map(|g| g.sound_enabled)
                .unwrap_or(true);
            play_emergency_beep(sound_enabled);
            self.request_repaint();
        }
    }

    pub fn toggle(&self, new_settings: RunSettings) {
        if self.is_running() {
            self.stop();
        } else {
            self.start(new_settings);
        }
    }
}
