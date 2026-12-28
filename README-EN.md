# Roshan — Windows Desktop Planner

Roshan is a standalone Windows desktop application with its own app window, icon, executable, Start Menu entry and installer. Chrome or Edge do not open as separate browser windows. The interface is rendered by the Windows WebView2 control hosted inside the Tauri app window.

## Install and first run

1. Run `Roshan_*_x64-setup.exe`.
2. The NSIS installer shows a destination-folder page. Its per-user default is `%LOCALAPPDATA%\Roshan`; users can choose another folder. The default installation does not require Administrator privileges.
3. Launch Roshan from Start or the desktop shortcut.
4. On first launch, choose Persian or English and enter a display name. The name appears in the app header. Both can later be changed in Settings.

## Build the Windows installer

This package contains the desktop source and build script; the Setup.exe has not been compiled in this Linux environment. On Windows 10/11, install:

1. Node.js 20+: https://nodejs.org/
2. Rust stable via rustup (Tauri currently requires Rust 1.92+): https://rustup.rs/
3. Visual Studio Build Tools with the Desktop development with C++ workload and Windows SDK.

Then double-click `build-windows.bat`. It installs npm dependencies and builds the NSIS installer into:

`src-tauri\target\release\bundle\nsis\`

A GitHub Actions workflow is also included at `.github/workflows/build-windows.yml`; push this project to your GitHub repository to build it on a Windows runner.

## Automatic local saving and privacy

Tasks, habits, goals, notes, settings, weekly manual schedules and focus sessions are saved automatically on the device. The app writes a JSON data file to its dedicated Windows AppData folder and keeps a local mirror for startup recovery. Writes use a temporary file and safe replacement to reduce corruption after an abrupt shutdown. No planner data is sent to a server. Manual backup controls have been removed. For a commercial product, consider adding an optional secure data export feature in a later release.

## Features

- Persian and English UI (RTL/LTR) with a first-run language choice
- User profile and display name
- NSIS installer with selectable destination and Start Menu/Desktop shortcuts
- Tasks, habits, Persian calendar, priorities, goals, notes and reports
- Light, dark and additional color themes, including high contrast
- Accent color applied to completed items
- Focus presets: 5, 15, 25, 30, 45, 50, 60 and 120 minutes
- Locally synthesized focus-end alarm, multiple tones and silent mode
- Manual schedule blocks in weekly columns, with title, date, time and note
- Automatic local saving without a manual save/backup button

## WebView2 and installer size

The app runs in a native Tauri window and does not launch a standalone browser; its UI rendering engine is Windows WebView2. The current installer uses Tauri's `offlineInstaller` option, embedding WebView2 setup. Tauri documents an additional size of about 127 MB for this option, which allows installation without internet. A fixed WebView2 runtime is not bundled. The exact final installer size can only be measured after a Windows build; the target is below 200 MB, but this has not yet been verified.

## Build and commercial release status

- The final Windows installer has not yet been built because this Linux environment does not include MSVC/Windows SDK or the Windows packaging toolchain.
- The full source and `build-windows.bat` are included; run the steps above on Windows to produce the EXE.
- This project does not yet include commercial license activation, payment, auto-updates, publisher code signing or a published privacy policy.
- Before public sale, obtain Windows code signing to reduce SmartScreen warnings and possible Smart App Control blocks. See https://tauri.app/distribute/sign/windows/.
- Test installation, uninstall/reinstall data retention, offline WebView2 setup and focus alarms on real Windows 10 and 11 devices.
