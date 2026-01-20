@echo off
setlocal
title Key Forge Launcher

echo ========================================================
echo   Key Forge - Dev Environment Launcher
echo ========================================================
echo.

:: 1. Check for Rust
where cargo >nul 2>nul
if %errorlevel% neq 0 (
    echo [ERROR] Rust (cargo) is not found in your PATH.
    echo Please install Rust from https://rustup.rs/ and restart this script.
    pause
    exit /b 1
) else (
    echo [OK] Rust is installed.
)

:: 2. Check for Node
where npm >nul 2>nul
if %errorlevel% neq 0 (
    echo [ERROR] Node.js (npm) is not found in your PATH.
    echo Please install Node.js from https://nodejs.org/
    pause
    exit /b 1
) else (
    echo [OK] Node.js is installed.
)

:: 3. Setup Project
echo.
echo [INFO] Checking project dependencies...
cd /d "%~dp0apps\desktop"

if not exist "node_modules\" (
    echo [INFO] Installing frontend dependencies...
    call npm install
    if %errorlevel% neq 0 (
        echo [ERROR] Failed to install dependencies.
        pause
        exit /b 1
    )
)

:: 4. Run App
echo.
echo [INFO] Launching Key Forge...
echo.
call npm run tauri dev

if %errorlevel% neq 0 (
    echo.
    echo [ERROR] Application crashed or failed to build.
    echo Check the error messages above.
    pause
)
