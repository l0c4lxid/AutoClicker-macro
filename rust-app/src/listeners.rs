use crate::config::AppConfig;
use crate::engine::{AutoClickerEngine, RunSettings};
use crate::input::{hotkey_to_vks, is_vk_down};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[cfg(windows)]
use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;

pub struct GlobalInputListeners {
    stop_flag: Arc<AtomicBool>,
}

impl GlobalInputListeners {
    pub fn start(
        engine: AutoClickerEngine,
        shared_config: Arc<Mutex<AppConfig>>,
        last_error: Arc<Mutex<Option<String>>>,
    ) -> Self {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_clone = Arc::clone(&stop_flag);

        thread::spawn(move || {
            let mut prev_trigger_down = false;
            let mut prev_emergency_down = false;

            while !stop_clone.load(Ordering::Relaxed) {
                let cfg = match shared_config.lock() {
                    Ok(g) => g.clone(),
                    Err(_) => break,
                };

                // 1. Check Emergency Break Key (configured key + always ESC)
                let mut em_vks = hotkey_to_vks(&cfg.emergency_key);
                #[cfg(windows)]
                {
                    let esc = VK_ESCAPE as i32;
                    if !em_vks.contains(&esc) {
                        em_vks.push(esc);
                    }
                }

                let em_down = em_vks.iter().any(|&vk| is_vk_down(vk));
                if em_down && !prev_emergency_down {
                    engine.emergency_stop();
                }
                prev_emergency_down = em_down;

                // 2. Check Trigger Hotkey (ignore while engine is simulating or within post-sim window)
                let trig_vks = hotkey_to_vks(&cfg.hotkey);
                let trig_down =
                    !engine.is_suppressing_hotkey() && trig_vks.iter().any(|&vk| is_vk_down(vk));

                if trig_down && !prev_trigger_down && !em_down {
                    match cfg.parsed_interval_ms() {
                        Ok(interval_ms) => {
                            if let Ok(mut err) = last_error.lock() {
                                *err = None;
                            }
                            let start_delay_ms = if cfg.hotkey_instant_start {
                                // Short 180ms settle delay so releasing the hotkey won't interfere
                                180
                            } else {
                                cfg.start_delay_ms
                            };
                            engine.toggle(RunSettings {
                                interval_ms,
                                start_delay_ms,
                                click_type: cfg.effective_click_type(),
                                human_mode: cfg.human_mode,
                                sendinput_mode: cfg.sendinput_mode,
                                sound_enabled: cfg.sound_enabled,
                                anime_voice: cfg.use_anime_voice(),
                                sound_volume: cfg.sound_volume,
                            });
                        }
                        Err(msg) => {
                            if let Ok(mut err) = last_error.lock() {
                                *err = Some(msg);
                            }
                        }
                    }
                }
                prev_trigger_down = trig_down;

                thread::sleep(Duration::from_millis(10));
            }
        });

        Self { stop_flag }
    }

    pub fn stop(&self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }
}

impl Drop for GlobalInputListeners {
    fn drop(&mut self) {
        self.stop();
    }
}
