use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppConfig {
    pub interval_ms: String,
    pub start_delay_ms: u64,
    pub hotkey_instant_start: bool,
    pub action_mode: String,
    pub click_type: String,
    pub custom_key: String,
    pub hotkey: String,
    pub emergency_key: String,
    pub sound_enabled: bool,
    pub sound_pack: String,
    pub sound_volume: f32,
    pub human_mode: bool,
    pub sendinput_mode: bool,
    pub disguise_title: String,
    pub is_dark_mode: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            interval_ms: "500".to_string(),
            start_delay_ms: 1500,
            hotkey_instant_start: true,
            action_mode: "Mouse".to_string(),
            click_type: "Left".to_string(),
            custom_key: "f".to_string(),
            hotkey: "F".to_string(),
            emergency_key: "ESC".to_string(),
            sound_enabled: true,
            sound_pack: "Anime Girl".to_string(),
            sound_volume: 0.85,
            human_mode: true,
            sendinput_mode: true,
            disguise_title: "Normal (Auto Clicker)".to_string(),
            is_dark_mode: true,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join(".stealth_clicker_config.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        if !path.exists() {
            return Self::default();
        }
        match fs::read_to_string(&path) {
            Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn effective_click_type(&self) -> String {
        if self.action_mode == "Mouse" {
            self.click_type.clone()
        } else {
            let trimmed = self.custom_key.trim();
            if trimmed.is_empty() {
                "f".to_string()
            } else {
                trimmed.to_string()
            }
        }
    }

    pub fn parsed_interval_ms(&self) -> Result<f64, String> {
        let val: f64 = self
            .interval_ms
            .trim()
            .parse()
            .map_err(|_| "Please enter a valid numeric interval in ms (e.g. 500).".to_string())?;
        if val <= 0.0 || !val.is_finite() {
            return Err("Interval must be a positive number in ms (e.g. 500).".to_string());
        }
        Ok(val)
    }

    pub fn window_title(&self) -> String {
        if self.disguise_title.starts_with("Normal") {
            "Stealth Clicker Pro".to_string()
        } else {
            self.disguise_title.clone()
        }
    }

    pub fn use_anime_voice(&self) -> bool {
        self.sound_pack != "Classic Beep"
    }
}
