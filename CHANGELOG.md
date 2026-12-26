# Changelog

All notable changes to **Stealth Clicker Pro** are documented in this file.

## [v4.2.0] - 2026-12-26

### Fixed
- **Hero Status Card Overlap (Maximized / Widescreen Layout)**: Replaced fragile `right_to_left` + `vertical` nesting with fixed-width telemetry tiles (`stat_tile`) and explicit horizontal space allocation so `RATE` and `CLICKS` never wrap vertically or overlap the status subtitle.
- **Sidebar Footer Status Overlap**: Stacked the live status dot (`STANDBY` / `STARTING...` / `ACTIVE`) cleanly above the full-width hotkey keycap badge so long names like `Mouse Side (X1/X2)` never collide.
- **Missing Emoji Glyphs (`□` Tofu Boxes)**: Replaced all emoji characters across buttons, tabs, banners, and cards with crisp anti-aliased custom vector icons (`rust-app/src/icons.rs`).
- **Uneven 2-Column Card Heights**: Matched widths and heights across the Dashboard configuration cards and turned Speed Presets into a symmetric **3x2 grid** by adding an interactive **Custom Interval** card.
- **Unchecked Checkbox Contrast**: Dark/Light theme inactive borders adjusted so unchecked options (`Win32 SendInput`, `Human Jitter`) are clearly visible.

### Added
- Custom vector icon engine (`src/icons.rs`) with 20 geometric icons + `icon_button` helper.
- Responsive centered content container (`MAX_CONTENT_WIDTH = 1100.0`) for crisp proportions on 1080p/ultrawide maximized windows.
- Pulsing status beacon animation when engine is `Starting` or `Running`.
- Unit tests in `src/app.rs` for number formatting, v3.x config backward compatibility, interval parsing validation, and target/title resolution.
- Updated `README.md`, `CHANGELOG.md`, `run_autoclicker.bat`, `run_autoclicker.sh`, `PKGBUILD`, and `scripts/installer_windows.iss` for Native Rust v4.2.0.

## [v4.1.0] - 2026-12-26

### Fixed
- **Accidental Self-Click Stop**: Added configurable **UI Start Grace Delay** (`0.5s`, `1.5s`, `3.0s`, `5.0s`, default `1.5s`) with a live countdown progress bar and a `500ms` safety floor for Mouse Left UI starts.
- **Hotkey Bounce & Self-Trigger**: Added `320ms` toggle debounce and `75ms` post-simulation hotkey suppression shield.

### Added
- Embedded Japanese anime girl voice pack (`assets/sounds/anime_start.mp3`, `anime_stop.mp3`, `anime_emergency.mp3`) powered by `rodio` + `symphonia-mp3`, with volume slider, Classic Beep fallback, and live preview buttons.
- Complete Cyberpunk UI/UX refresh across Dashboard, Anti-Cheat & Voice, Speed Presets, and System Info.
- Linux CI audio dependency (`libasound2-dev` / `alsa-lib`).

## [v4.0.0] - 2026-12-26

### Added
- Full rewrite of Stealth Clicker Pro in **Native Rust (`eframe`/`egui`)** under `rust-app/`.
- Direct Win32 `SendInput` API with hardware scancodes (`MapVirtualKeyW`) and `GetAsyncKeyState` global hotkey polling.
- Linux fallback support via `ydotool` / `xdotool`.
- Embedded Windows `.ico` metadata via `winresource` (`build.rs`).
- Rust-based GitHub Actions build & release workflow (`build` matrix + separate `release` job).
- Backward-compatible `~/.stealth_clicker_config.json` persistence.

## [v3.2.0] - Previous Python Edition
- Modular Python Tkinter UI, PyInstaller standalone builds, global `pynput` listeners, and automatic JSON config persistence.
