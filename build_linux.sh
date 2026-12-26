#!/bin/bash
# Stealth Clicker Pro - Linux Native Rust Builder
set -e

cd "$(dirname "$0")"

echo "========================================================"
echo "   Stealth Clicker Pro - Building Native Rust App"
echo "========================================================"

cargo build --release --manifest-path rust-app/Cargo.toml

mkdir -p dist
cp rust-app/target/release/StealthClickerPro dist/StealthClickerPro
chmod +x dist/StealthClickerPro

echo ""
echo "[✓] Executable compiled successfully at dist/StealthClickerPro"
echo "[i] To install desktop shortcut, run: ./scripts/install_linux.sh"
