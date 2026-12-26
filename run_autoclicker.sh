#!/bin/bash
# Stealth Clicker Pro - Native Rust Launcher Script
cd "$(dirname "$0")"
if [ -x "dist/StealthClickerPro" ]; then
    exec "./dist/StealthClickerPro"
elif [ -x "rust-app/target/release/StealthClickerPro" ]; then
    exec "./rust-app/target/release/StealthClickerPro"
else
    echo "[i] Binary not found. Building Rust release app..."
    exec cargo run --release --manifest-path rust-app/Cargo.toml
fi
