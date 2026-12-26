# Stealth Clicker Pro v4.2.0

[![Rust](https://img.shields.io/badge/Rust-Native%20Binary-orange.svg)](https://www.rust-lang.org/)
[![GUI](https://img.shields.io/badge/GUI-eframe%20%2F%20egui-00d9f5.svg)](https://github.com/emilk/egui)
[![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux-brightgreen.svg)](https://github.com/l0c4lxid/AutoClicker-macro)
[![License](https://img.shields.io/badge/License-MIT-purple.svg)](LICENSE)

**Stealth Clicker Pro v4.2.0** adalah aplikasi Auto Clicker & Keyboard Key Presser modern berbasis **Native Rust (`eframe`/`egui`)** — ringan, super cepat, tanpa runtime Python/Tkinter, dan hadir dalam **1 file executable standalone**. Dilengkapi antarmuka **Cyberpunk Dark Mode & Soft Light Mode** dengan ikon vektor tajam, **Suara Anime Cewek Jepang (offline/embedded)** untuk Start/Stop/Panic, **Anti-Cheat Stealth Evasion**, serta **Start Grace Delay** agar tombol tidak pernah mengklik dirinya sendiri.

---

## Fitur Utama v4.2.0

- **100% Native Rust Standalone (~4.5 MB)**
  - Tidak memerlukan Python atau Tkinter di komputer target.
  - Konsumsi CPU & RAM sangat rendah dengan presisi waktu tinggi.
- **UI/UX Cyberpunk Modern + Custom Vector Icons**
  - Dual theme (**Dark Mode** & **Soft Light Mode**) real-time.
  - Seluruh ikon digambar sebagai **vector icons** anti-aliased (`icons.rs`) — tajam di semua DPI, bebas kotak tofu (`□`) di Windows maupun Linux.
  - Layout responsif dengan max-width terpusat sehingga rapi di jendela normal (`980x680`) maupun **fullscreen / maximized (1080p+)**.
  - **Hero Status Card** dengan beacon berdenyut, *live countdown progress bar*, serta tile telemetri **RATE (CPS)** & **CLICKS**.
- **Start Grace Delay & Anti-Bounce Protection**
  - **UI Start Grace Delay** (`0.5s`, `1.5s`, `3.0s`, `5.0s`) saat menekan tombol Start di UI agar kursor tidak langsung mengklik tombol `STOP` miliknya sendiri.
  - Opsi **Fast Start on Global Hotkey (`180ms` settle)** saat mengontrol dari dalam game.
  - **320ms toggle debounce** & **75ms post-simulation shield** agar input simulasi tidak memicu hotkey sendiri.
  - **Emergency Panic Break** instan (`<=5ms`) dengan `[ ESC ]`, `[ F12 ]`, atau `[ Pause/Break ]`.
- **Japanese Anime Girl Voice Pack (Embedded Offline)**
  - **Start:** 「スタート！いくよ！」 (*Sutaato! Ikuyo!*)
  - **Stop:** 「ストップ！お疲れ様！」 (*Sutoppu! Otsukaresama!*)
  - **Panic Break:** 「きゃっ！緊急停止！」 (*Kya! Kinkyuu Teishi!*)
  - Dilengkapi **Volume Slider (0–100%)**, opsi **Classic System Beep**, dan tombol **Preview** langsung di halaman *Anti-Cheat & Voice* serta *Dashboard*.
- **Anti-Cheat & Stealth Evasion**
  - **Human Mode Jitter**: Mengacak jeda klik sebesar ±8% dan durasi tahan tombol (25–50ms).
  - **Low-Level Win32 `SendInput` API**: Hardware scancode injection (`MapVirtualKeyW`) untuk kompatibilitas DirectInput/game.
  - **Linux Support**: Fallback otomatis `ydotool` / `xdotool`.
  - **Window Title Disguise**: Menyamarkan judul jendela & taskbar (*System Host Process, Calculator, Notepad, Windows Settings, Task Manager*).
- **Automatic Settings Persistence**
  - Menyimpan semua preferensi otomatis ke `~/.stealth_clicker_config.json` (kompatibel penuh dengan file config versi Python v3.x).

---

## Struktur Proyek

```text
AutoClicker-macro/
├── rust-app/                   # Aplikasi Native Rust utama (v4.2.0)
│   ├── Cargo.toml              # Dependensi & konfigurasi profil release (LTO + strip)
│   ├── build.rs                # Embed ikon .ico & metadata EXE Windows
│   └── src/
│       ├── main.rs             # Entry point eframe + embedded app icon
│       ├── app.rs              # 4 halaman UI (Dashboard, Anti-Cheat & Voice, Presets, System)
│       ├── icons.rs            # Custom anti-aliased vector icon engine
│       ├── theme.rs            # Palet Cyberpunk Dark Mode & Soft Light Mode
│       ├── engine.rs           # Thread auto-clicker, jitter, countdown & debounce
│       ├── input.rs            # Win32 SendInput / Linux ydotool & xdotool
│       ├── listeners.rs        # Global hotkey & emergency panic listener
│       ├── sound.rs            # Rodio MP3 player (embedded anime voice + beep fallback)
│       └── config.rs           # Auto-save/load JSON config
│
├── assets/
│   ├── icon.ico                # Ikon aplikasi Windows
│   ├── icon.png                # Ikon aplikasi Linux & UI sidebar
│   └── sounds/                 # Klip suara Anime Girl Jepang (di-embed ke binary)
│       ├── anime_start.mp3
│       ├── anime_stop.mp3
│       └── anime_emergency.mp3
│
├── .github/workflows/
│   └── build-release.yml       # CI/CD GitHub Actions (build Windows & Linux + Release)
├── build_windows.bat           # Builder 1-klik Windows (.exe)
├── build_linux.sh              # Builder 1-klik Linux
├── run_autoclicker.bat         # Launcher Windows
├── run_autoclicker.sh          # Launcher Linux
├── PKGBUILD                    # Packaging Arch Linux / CachyOS
├── CHANGELOG.md                # Catatan rilis tiap versi
├── README.md                   # Dokumentasi resmi
└── (legacy Python v3.x files)  # autoclicker/, main.py, requirements.txt
```

---

## Download & Instalasi

### 1. Download Siap Pakai (GitHub Releases)
Kunjungi [GitHub Releases](https://github.com/l0c4lxid/AutoClicker-macro/releases):
- **Windows:** `StealthClickerPro-Windows-x64.exe`
- **Linux:** `StealthClickerPro-Linux-x64.tar.gz`

### 2. Build Sendiri dari Source (Rust)

Prasyarat: install [Rust / Cargo](https://rustup.rs/).

#### Windows
```powershell
.\build_windows.bat
# atau manual:
cargo build --release --manifest-path rust-app\Cargo.toml
```
Output: `dist\StealthClickerPro.exe` (dan `rust-app\target\release\StealthClickerPro.exe`).

#### Linux (Ubuntu / Debian / Arch / CachyOS)
Install dependensi sistem:
```bash
# Ubuntu / Debian
sudo apt-get install -y libx11-dev libxcb-render0-dev libxcb-shape0-dev \
  libxcb-xfixes0-dev libxkbcommon-dev libgl1-mesa-dev libwayland-dev libasound2-dev xdotool

# Arch / CachyOS
sudo pacman -S --needed xdotool ydotool libx11 libxcb libxkbcommon mesa alsa-lib rust
```
Build aplikasi:
```bash
chmod +x build_linux.sh scripts/install_linux.sh
./build_linux.sh
```
Atau install via `PKGBUILD` di Arch/CachyOS:
```bash
makepkg -si
```

### 3. Menjalankan Test Lokal
```powershell
cargo test --manifest-path rust-app\Cargo.toml
```

---

## Referensi Hotkey

| Perintah | Default | Opsi Tersedia |
| :--- | :--- | :--- |
| **Start / Stop Clicker** | `F` | `F`, `Space`, `F6`, `F8`, `F9`, `F10`, `F11`, `Mouse Side (X1/X2)`, `Middle Mouse` |
| **Emergency Panic Break** | `ESC` | `ESC`, `F12`, `Pause/Break` (`ESC` selalu aktif sebagai pengaman darurat) |
| **Action Mode** | `Mouse Left` | Mouse (`Left`/`Right`/`Middle`) atau Keyboard (`F`, `Space`, `Enter`, `Tab`, `WASD`, `E`, `Q`, Custom) |

---

## Lisensi

Proyek ini dirilis di bawah lisensi **[MIT License](LICENSE)**.
