use crate::input::{perform_key_press, perform_mouse_click};
use crate::sound::{play_sound, SoundEvent};
use rand::Rng;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const STATE_STOPPED: u8 = 0;
const STATE_STARTING: u8 = 1;
const STATE_RUNNING: u8 = 2;

const TOGGLE_DEBOUNCE_MS: u64 = 320;
const POST_SIM_SUPPRESS_MS: u64 = 75;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineState {
    Stopped,
    Starting,
    Running,
}

#[derive(Debug, Clone)]
pub struct RunSettings {
    pub interval_ms: f64,
    pub start_delay_ms: u64,
    pub click_type: String,
    pub human_mode: bool,
    pub sendinput_mode: bool,
    pub sound_enabled: bool,
    pub anime_voice: bool,
    pub sound_volume: f32,
}

impl Default for RunSettings {
    fn default() -> Self {
        Self {
            interval_ms: 500.0,
            start_delay_ms: 1500,
            click_type: "Left".to_string(),
            human_mode: true,
            sendinput_mode: true,
            sound_enabled: true,
            anime_voice: true,
            sound_volume: 0.85,
        }
    }
}

#[derive(Clone)]
pub struct AutoClickerEngine {
    state: Arc<AtomicU8>,
    session_id: Arc<AtomicU64>,
    simulating: Arc<AtomicBool>,
    last_sim_end_ms: Arc<AtomicU64>,
    last_toggle_ms: Arc<AtomicU64>,
    countdown_end_ms: Arc<AtomicU64>,
    countdown_total_ms: Arc<AtomicU64>,
    click_count: Arc<AtomicU64>,
    settings: Arc<Mutex<RunSettings>>,
    egui_ctx: Arc<Mutex<Option<egui::Context>>>,
}

fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl AutoClickerEngine {
    pub fn new() -> Self {
        Self {
            state: Arc::new(AtomicU8::new(STATE_STOPPED)),
            session_id: Arc::new(AtomicU64::new(0)),
            simulating: Arc::new(AtomicBool::new(false)),
            last_sim_end_ms: Arc::new(AtomicU64::new(0)),
            last_toggle_ms: Arc::new(AtomicU64::new(0)),
            countdown_end_ms: Arc::new(AtomicU64::new(0)),
            countdown_total_ms: Arc::new(AtomicU64::new(0)),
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

    pub fn state(&self) -> EngineState {
        match self.state.load(Ordering::SeqCst) {
            STATE_STARTING => EngineState::Starting,
            STATE_RUNNING => EngineState::Running,
            _ => EngineState::Stopped,
        }
    }

    pub fn is_active(&self) -> bool {
        self.state.load(Ordering::SeqCst) != STATE_STOPPED
    }

    /// Returns true if the engine is currently injecting input or just finished
    /// injecting within the last few milliseconds (prevents hotkey self-trigger).
    pub fn is_suppressing_hotkey(&self) -> bool {
        if self.simulating.load(Ordering::SeqCst) {
            return true;
        }
        let last = self.last_sim_end_ms.load(Ordering::Relaxed);
        if last == 0 {
            return false;
        }
        now_epoch_ms().saturating_sub(last) < POST_SIM_SUPPRESS_MS
    }

    /// Returns `(remaining_secs, progress_0_to_1)` while in Starting countdown.
    pub fn countdown_progress(&self) -> Option<(f32, f32)> {
        if self.state() != EngineState::Starting {
            return None;
        }
        let end = self.countdown_end_ms.load(Ordering::Relaxed);
        let total = self.countdown_total_ms.load(Ordering::Relaxed).max(1);
        let now = now_epoch_ms();
        let rem_ms = end.saturating_sub(now);
        let progress = 1.0 - (rem_ms as f32 / total as f32).clamp(0.0, 1.0);
        Some((rem_ms as f32 / 1000.0, progress))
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

    fn check_and_mark_debounce(&self) -> bool {
        let now = now_epoch_ms();
        let prev = self.last_toggle_ms.load(Ordering::SeqCst);
        if now.saturating_sub(prev) < TOGGLE_DEBOUNCE_MS {
            return false;
        }
        self.last_toggle_ms.store(now, Ordering::SeqCst);
        true
    }

    pub fn start(&self, new_settings: RunSettings) {
        let initial_state = if new_settings.start_delay_ms > 0 {
            STATE_STARTING
        } else {
            STATE_RUNNING
        };

        if self
            .state
            .compare_exchange(
                STATE_STOPPED,
                initial_state,
                Ordering::SeqCst,
                Ordering::SeqCst,
            )
            .is_err()
        {
            return;
        }

        let my_session = self.session_id.fetch_add(1, Ordering::SeqCst) + 1;
        let sound_enabled = new_settings.sound_enabled;
        let anime_voice = new_settings.anime_voice;
        let sound_volume = new_settings.sound_volume;
        let start_delay_ms = new_settings.start_delay_ms;

        if start_delay_ms > 0 {
            let now = now_epoch_ms();
            self.countdown_total_ms
                .store(start_delay_ms, Ordering::Relaxed);
            self.countdown_end_ms
                .store(now + start_delay_ms, Ordering::Relaxed);
        }

        if let Ok(mut guard) = self.settings.lock() {
            *guard = new_settings;
        }

        play_sound(SoundEvent::Start, sound_enabled, anime_voice, sound_volume);
        self.request_repaint();

        let state = Arc::clone(&self.state);
        let session_id = Arc::clone(&self.session_id);
        let simulating = Arc::clone(&self.simulating);
        let last_sim_end_ms = Arc::clone(&self.last_sim_end_ms);
        let click_count = Arc::clone(&self.click_count);
        let settings = Arc::clone(&self.settings);
        let egui_ctx = Arc::clone(&self.egui_ctx);

        thread::spawn(move || {
            let repaint = || {
                if let Ok(guard) = egui_ctx.lock() {
                    if let Some(ctx) = guard.as_ref() {
                        ctx.request_repaint();
                    }
                }
            };

            // Phase 1: Grace delay countdown (cancellable in <=15ms)
            if start_delay_ms > 0 {
                let countdown_start = Instant::now();
                let target = Duration::from_millis(start_delay_ms);
                while countdown_start.elapsed() < target {
                    if session_id.load(Ordering::SeqCst) != my_session
                        || state.load(Ordering::SeqCst) == STATE_STOPPED
                    {
                        return;
                    }
                    repaint();
                    thread::sleep(Duration::from_millis(15));
                }

                if session_id.load(Ordering::SeqCst) != my_session {
                    return;
                }
                if state
                    .compare_exchange(
                        STATE_STARTING,
                        STATE_RUNNING,
                        Ordering::SeqCst,
                        Ordering::SeqCst,
                    )
                    .is_err()
                {
                    return;
                }
                repaint();
            }

            // Phase 2: Main clicking loop
            let mut rng = rand::thread_rng();

            while session_id.load(Ordering::SeqCst) == my_session
                && state.load(Ordering::SeqCst) == STATE_RUNNING
            {
                let cfg = match settings.lock() {
                    Ok(g) => g.clone(),
                    Err(_) => break,
                };

                let base_delay_sec = (cfg.interval_ms / 1000.0).max(0.001);

                // Human Mode Jitter (±8% delay, 25-50ms hold)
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

                // Execute simulated mouse or keyboard input
                let c_type = cfg.click_type.trim();
                simulating.store(true, Ordering::SeqCst);
                if matches!(c_type, "Left" | "Right" | "Middle") {
                    perform_mouse_click(c_type, hold_duration, cfg.sendinput_mode);
                } else {
                    let target_key = c_type.trim_start_matches("Key:").trim();
                    perform_key_press(target_key, hold_duration, cfg.sendinput_mode);
                }
                last_sim_end_ms.store(now_epoch_ms(), Ordering::Relaxed);
                simulating.store(false, Ordering::SeqCst);

                click_count.fetch_add(1, Ordering::Relaxed);
                repaint();

                // High-precision sleep loop (5ms granularity for instant stop response)
                let wait_start = Instant::now();
                while session_id.load(Ordering::SeqCst) == my_session
                    && state.load(Ordering::SeqCst) == STATE_RUNNING
                {
                    let elapsed = wait_start.elapsed();
                    if elapsed >= actual_delay {
                        break;
                    }
                    let remaining = actual_delay - elapsed;
                    thread::sleep(remaining.min(Duration::from_millis(5)));
                }
            }
        });
    }

    pub fn stop(&self) {
        let prev = self.state.swap(STATE_STOPPED, Ordering::SeqCst);
        if prev != STATE_STOPPED {
            self.session_id.fetch_add(1, Ordering::SeqCst);
            let (sound_enabled, anime_voice, sound_volume) = self
                .settings
                .lock()
                .map(|g| (g.sound_enabled, g.anime_voice, g.sound_volume))
                .unwrap_or((true, true, 0.85));
            play_sound(SoundEvent::Stop, sound_enabled, anime_voice, sound_volume);
            self.request_repaint();
        }
    }

    pub fn emergency_stop(&self) {
        let prev = self.state.swap(STATE_STOPPED, Ordering::SeqCst);
        if prev != STATE_STOPPED {
            self.session_id.fetch_add(1, Ordering::SeqCst);
            self.last_toggle_ms
                .store(now_epoch_ms(), Ordering::SeqCst);
            let (sound_enabled, anime_voice, sound_volume) = self
                .settings
                .lock()
                .map(|g| (g.sound_enabled, g.anime_voice, g.sound_volume))
                .unwrap_or((true, true, 0.85));
            play_sound(
                SoundEvent::Emergency,
                sound_enabled,
                anime_voice,
                sound_volume,
            );
            self.request_repaint();
        }
    }

    pub fn toggle(&self, new_settings: RunSettings) {
        if !self.check_and_mark_debounce() {
            return;
        }
        if self.is_active() {
            self.stop();
        } else {
            self.start(new_settings);
        }
    }
}
