@echo off
title Stealth Clicker Pro Launcher
cd /d "%~dp0"
if exist "dist\StealthClickerPro.exe" (
    start "" "dist\StealthClickerPro.exe"
) else if exist "rust-app\target\release\StealthClickerPro.exe" (
    start "" "rust-app\target\release\StealthClickerPro.exe"
) else (
    echo [i] Binary not found. Building Rust release app...
    cargo run --release --manifest-path rust-app\Cargo.toml
)
