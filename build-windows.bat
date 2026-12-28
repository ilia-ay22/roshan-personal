@echo off
setlocal
chcp 65001 >nul
cd /d "%~dp0"
echo ============================================
echo  ROSHAN - Windows Desktop Release Builder
echo ============================================
echo.
where node >nul 2>nul || (echo [ERROR] Node.js 20 or newer is required. & echo https://nodejs.org/ & pause & exit /b 1)
where npm >nul 2>nul || (echo [ERROR] npm was not found. Reinstall Node.js. & pause & exit /b 1)
where cargo >nul 2>nul || (echo [ERROR] Rust is required. Install it from https://rustup.rs/ & pause & exit /b 1)
where rustc >nul 2>nul || (echo [ERROR] rustc was not found. Reopen this window after installing Rust. & pause & exit /b 1)
rustc --version
echo [INFO] Open this script from a Developer Command Prompt if cl.exe is not on PATH.
where cl >nul 2>nul || echo [WARNING] MSVC cl.exe was not found on PATH. Install Visual Studio Build Tools with Desktop development with C++.
echo.
echo [1/3] Installing JavaScript build tools...
call npm install
if errorlevel 1 (echo [ERROR] npm install failed. & pause & exit /b 1)
echo.
echo [2/3] Building the desktop application and NSIS installer...
call npm run tauri:build
if errorlevel 1 (echo [ERROR] Tauri build failed. Check the prerequisites in README-FA.md. & pause & exit /b 1)
echo.
echo [3/3] Build complete.
echo Installer output: src-tauri\target\release\bundle\nsis\
explorer "%~dp0src-tauri\target\release\bundle\nsis"
pause
