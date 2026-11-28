<p align="center"><img src="assets/logo.svg" width="88" height="88" alt="Mono icon" /></p>
<h1 align="center">Mono</h1>
<p align="center">A minimalist, aesthetic countdown timer, alarm clock, and focus tracker for Windows.<br/><strong>Built by Priyanuj Das</strong></p>

![Mono Overview](assets/mono-overview-en-2026-10-23.png)

<p align="center">
  <img src="assets/mini-window.png" width="516" alt="Mono mini window showing the focus countdown and expected finish time" />
  <br />
  <sub>Compact Floating Mini Window</sub>
</p>

## Overview

**Mono** is a lightweight, distraction-free productivity timer and alarm utility engineered for Windows. Built with a high-contrast minimalist aesthetic, Mono seamlessly blends elegant design with responsive desktop functionality.

**Built by Priyanuj Das.**

## Features

- **Focus & Countdown Timers**: 5, 10, 25, 45, and 60-minute presets or custom durations down to the second. Supports multiple timers, pause, resume, and auto-looping intervals.
- **Phone-Style Time Picker**: Smooth wheel, vertical drag, or arrow keys for fluid time selection.
- **Single Focus & Stopwatch**: Dedicated single-task focus and stopwatch mode with automatic state preservation.
- **Compact Floating Mini Window**: A resizable, always-on-top floating widget displaying the active countdown and alarms due within 30 minutes.
- **Alarms & Weekly Schedules**: One-time, daily, weekday, weekend, or custom weekly recurring schedules with optional 5-minute pre-alarm chimes.
- **Aesthetic Audio Chimes**: Built-in chimes with smooth fade-in and fade-out transitions; support for importing custom audio files (MP3, FLAC, M4A, OGG, WAV) with offline conversion.
- **Daily & Lifetime Focus Analytics**: Visual daily completion times, rounds, and hourly distribution charts alongside lifetime focus statistics.
- **Themes & Multi-Language Support**: High-contrast black and white palettes, dark and light modes, and multiple accent choices. Available in English, Hindi, Simplified Chinese, and Traditional Chinese.
- **Quick Shortcuts & Hotkeys**: Summon via `Ctrl + Alt + T`; focus shortcuts include tapping `M` three times to start/resume and `N` to pause.
- **Windows Desktop Integration**: Runs quietly in the system tray, supports automatic startup with Windows, single-instance protection, and JSON backup/restore.

## Data and Backups

- JSON backup includes all timers, alarms, custom schedules, theme preferences, name history, and focus statistics.
- User data is preserved in `%APPDATA%\Mono`. Custom audio files are saved in the `sounds` subdirectory.
- Uninstallation preserves user data for future upgrades.

## Architecture & Technology

- Developed in **Rust** using [Slint UI 1.18.1](https://slint.dev) with native static linking.
- Built with [Slint](https://slint.dev) — declarative native GUI toolkit.
- Optimized software rasterization engine for minimal memory and GPU overhead.
- Standalone portable executable with optional NSIS-based setup package.

## License

Mono is open source under the [Apache-2.0 License](LICENSE).
Third-party component notices and licenses are detailed in [NOTICE.txt](NOTICE.txt) and the `licenses/` directory.

---
<p align="center">Built by Priyanuj Das</p>
