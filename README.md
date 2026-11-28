<div align="center">

<img src="assets/logo.svg" width="100" height="100" alt="Mono Logo" />

# Mono

**Minimalist, Aesthetic Countdown Timer, Alarm Clock & Focus Tracker for Windows**

*Built by **Priyanuj Das***

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-000000?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/ThePriyanuj/Mono)
[![Language](https://img.shields.io/badge/Rust-2024_Edition-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![UI Toolkit](https://img.shields.io/badge/GUI-Slint%201.18.1-000000?style=for-the-badge)](https://slint.dev)
[![License](https://img.shields.io/badge/License-Apache%202.0-000000?style=for-the-badge)](LICENSE)
[![Architecture](https://img.shields.io/badge/Arch-x86__64-000000?style=for-the-badge)](https://github.com/ThePriyanuj/Mono)

---

</div>

## 📖 Overview

**Mono** is an ultra-lightweight, distraction-free productivity timer and alarm clock utility engineered natively for Windows. Built with a pure, high-contrast monochrome aesthetic, Mono blends clean typography, zero desktop clutter, and responsive performance into a single elegant utility.

Whether you're deep in a coding session, practicing Pomodoro focus intervals, tracking creative sprints, or keeping structured weekly alarms, Mono stays out of your way and keeps your attention where it belongs.

---

## ✨ Features

- ⏱️ **Focus & Countdown Timers**
  Instant presets for 5, 10, 25, 45, and 60 minutes, or custom durations down to the exact second. Supports concurrent timers, pause/resume, and automatic cycle looping for continuous workflow rhythms.

- 🪟 **Backgroundless Floating Mini Window (HUD)**
  A zero-background, transparent, always-on-top floating HUD that blends directly onto your desktop. Features razor-sharp, hinted **Bahnschrift** numerals with custom subpixel anti-aliasing edge sharpening to eliminate color-key fringing. Seamlessly switches between countdown timers, stopwatch, hourly chimes, and active alarms.

- 🎛️ **Phone-Style Time Picker**
  Intuitive numerical scroll wheels, fluid vertical drag, and keyboard arrow controls for selecting focus durations and alarm times effortlessly.

- 🎯 **Single Focus & Stopwatch Mode**
  A dedicated distraction-free single-task focus interface alongside a precision stopwatch with persistent state preservation across sessions.

- ⏰ **Smart Alarms & Weekly Scheduling**
  Configure one-time, daily, weekday, weekend, or custom recurring weekly schedules with optional 5-minute pre-alarm warning notices.

- 🔔 **Offline Audio Chimes & Sound Import**
  Built-in harmonic chimes engineered with smooth volume fade-in/fade-out curves. Supports importing custom audio files (`.mp3`, `.flac`, `.m4a`, `.ogg`, `.wav`) with local offline conversion.

- 📊 **Daily & Lifetime Focus Analytics**
  Visualize productivity trends through interactive 24-hour distribution bar charts and cumulative focus statistics.

- 🎨 **Monochrome Themes & Multilingual Typography**
  Pure high-contrast black-and-white palettes, dark mode, light mode, and accent variants. Full internationalization support in **English**, **Hindi**, **Simplified Chinese**, and **Traditional Chinese**.

- ⌨️ **Global Hotkeys & Gestures Guide**
  Summon or hide Mono from anywhere via `Ctrl + Alt + T`. Includes a dedicated in-app **Gestures & Shortcuts** guide modal under Settings for seamless navigation.

- 🪶 **Native Windows Integration**
  Quiet system tray residency, single-instance mutex protection, optional Windows startup auto-launch, and portable JSON data backup/restore (`%APPDATA%\Mono`).

---

## 🖱️ Gestures & Shortcuts

Mono's floating transparent HUD is designed for rapid, fluid interactions without having to open the full application window:

| Interaction | Control | Action & Behavior |
| :--- | :---: | :--- |
| **Single Click** | 🖱️ | **Pause / Resume / Dismiss**: Tap anywhere to pause or resume the active timer, or dismiss active chimes & alarms. |
| **Double Click** | 🖱️ | **Restore Dashboard**: Instantly expands the mini window back to the full Mono dashboard. |
| **Click & Drag** | 🖱️ | **Move Anywhere**: Hold and drag directly on the floating numerals to dock anywhere on your screen. |
| **Global Summon** | ⌨️ `Ctrl + Alt + T` | **Summon / Minimize**: Toggle Mono to the foreground or minimize to system tray from any application. |
| **Quick Focus** | ⌨️ `Tap M` (x3) | **Instant Start**: Tap `M` three times in succession to immediately start or resume a focus session. |
| **Quick Pause** | ⌨️ `Tap N` | **Instant Pause**: Tap `N` to quickly pause the active focus countdown. |

---

## 🛠️ Architecture & Tech Stack

- **Core Language**: [Rust](https://www.rust-lang.org/) (2024 Edition) — guarantees memory safety, zero-cost abstractions, and instantaneous responsiveness.
- **GUI Framework**: [Slint UI 1.18.1](https://slint.dev/) — declarative, native GUI toolkit with dedicated software rasterization.
- **Typography Engine**: Windows DirectWrite and custom coverage-threshold rasterizers for ultra-crisp glyph edges on layered transparent windows. Primary numerals powered by Microsoft's variable **Bahnschrift** (DIN 1451).
- **Windows Subsystem**: Direct Win32 APIs (`windows-sys 0.61`) for DWM frame composition, layered window keying, system tray notifications (`Shell_NotifyIconW`), and low-level keyboard hooks.
- **Footprint**: ~20–40 MB RAM runtime usage, 0% idle CPU, and zero cloud/telemetry dependencies.

---

## 🚀 Building from Source

### Prerequisites

- [Rust & Cargo](https://rustup.rs/) (1.85.0 or newer)
- Windows 10 (Build 1809+) or Windows 11
- Microsoft Visual C++ Build Tools (MSVC toolchain)

### Build Instructions

1. **Clone the repository:**
   ```bash
   git clone https://github.com/ThePriyanuj/Mono.git
   cd Mono
   ```

2. **Verify dependencies and check compilation:**
   ```bash
   cargo check
   ```

3. **Build the optimized release binary:**
   ```bash
   cargo build --release
   ```

4. The portable standalone executable will be generated at:
   ```
   target/release/Mono.exe
   ```

---

## 💾 Data & Backups

Mono respects your privacy. All state is stored locally on your machine in standard JSON format:
- Data directory: `%APPDATA%\Mono`
- Custom sounds: `%APPDATA%\Mono\sounds`
- Full export and import backups can be created at any time directly in **Settings → Data & Backup**.

---

## 📄 License

Mono is open source and distributed under the [Apache-2.0 License](LICENSE).
Third-party component notices and licenses are detailed in [NOTICE.txt](NOTICE.txt) and the `licenses/` directory.

---

<div align="center">

**Built with precision by [Priyanuj Das](https://github.com/ThePriyanuj)**

</div>
