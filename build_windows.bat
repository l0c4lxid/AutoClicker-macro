@echo off
title Stealth Clicker Pro - Windows Rust Builder
cd /d "%~dp0"
echo ========================================================
echo   Stealth Clicker Pro - Building Native Rust App (.exe)
echo ========================================================
echo.
cargo build --release --manifest-path rust-app\Cargo.toml
if %ERRORLEVEL% NEQ 0 (
    echo.
    echo [!] Rust build failed with error code %ERRORLEVEL%
    pause
    exit /b %ERRORLEVEL%
)
if not exist dist mkdir dist
copy /Y rust-app\target\release\StealthClickerPro.exe dist\StealthClickerPro.exe >nul
echo.
echo [OK] Executable generated at: dist\StealthClickerPro.exe
pause
