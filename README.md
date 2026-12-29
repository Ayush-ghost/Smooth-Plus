<p align="center">
  <img src="docs/images/banner.jpg" width="100%" alt="Smooth+ (Smooth-Plus) — Floating Glass Taskbar & Shell for Windows 11 · v1.0">
</p>

<h1 align="center">Smooth+ (Smooth-Plus)</h1>

<p align="center">
  A sleek floating glass taskbar &amp; shell for <strong>Windows 11</strong> — featuring dynamic wallpaper-matched edge glow, live blur controls, auto-hide toggle, brightness pill slider, and Bluetooth device controls.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-v1.0-0ea5e9?style=flat-square" alt="Version v1.0">
  <img src="https://img.shields.io/badge/platform-Windows%2011-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 11">
  <img src="https://img.shields.io/badge/built%20with-Rust-orange?style=flat-square&logo=rust&logoColor=white" alt="Built with Rust">
  <img src="https://img.shields.io/badge/license-GPL--3.0-22c55e?style=flat-square" alt="License GPL-3.0">
</p>

<p align="center">
  <a href="https://github.com/Ayush-ghost/Smooth-Plus/releases/download/v1.0/Smooth%2B.exe"><strong>⬇ Download Smooth+.exe (v1.0)</strong></a> ·
  <a href="#whats-new-in-smooth-v10">What's New</a> ·
  <a href="#installation">Install</a> ·
  <a href="#recommended-glass-settings">Glass Tips</a> ·
  <a href="https://github.com/fursonek/smooth">Upstream Project</a>
</p>

---

## What's New in Smooth+ v1.0

<p align="center">
  <img src="docs/images/features-v1.jpg" width="100%" alt="What's New in Smooth+ v1.0: Dynamic Edge Glow, Blur Controls, Auto-Hide Toggle">
</p>

Built on top of [fursonek/smooth](https://github.com/fursonek/smooth) (GPL-3.0), **Smooth+ v1.0** adds:

- **Full `Smooth+` Rebrand** — Display name, executable metadata (`Smooth+.exe`), Start Menu shortcut, install folder, and uninstall entry updated to `Smooth+`. Keeps `%LOCALAPPDATA%\Smooth` as the data directory so existing settings carry over seamlessly.
- **Dynamic Edge Glow & Wallpaper Color Fix ([PR #953](https://github.com/fursonek/smooth/pull/953))** — The taskbar accent and opening bottom-edge glow automatically update whenever your wallpaper or theme color changes, including delayed `TranscodedWallpaper` writes and wake/unlock events.
- **Blur Toggle & Live Intensity Slider** (*Settings → Appearance → Glass*) — Turn wallpaper blur **On/Off** and drag the **Blur intensity** slider (`0`–`30 px`) in real time. Turning Blur **On** automatically switches **Background** to **Wallpaper** and sets **Tint** to **0** (truly clear blurred glass; tint range expanded to `0.0`–`0.95`).
- **Auto-Hide Taskbar Switch** (*Settings → Bar → Position*) — Simple **On / Off** toggle right above *Hide by itself* (On = `Always`, Off = `Never`; stays synced with *When in the way*).
- **Live Brightness Pill Slider (Sleep/Lid-Close Resilient)** — Adjusting brightness (via slider or laptop brightness keys) pops up a clean sun + slider pill matching the volume bubble and hides the native Windows brightness pill while Smooth+ is running (restored automatically when Smooth+ closes). Automatically recovers brightness polling after sleep, hibernate, or lid close/reopen.
- **Bluetooth Device Controls & Battery** — The Quick Settings Bluetooth tile and tooltip show connected device name(s) with battery percentage (e.g., `Headphones · 80%`). Click any Bluetooth device row to **connect** or **disconnect** (audio devices via native Windows `KSPROPSETID_BtAudio` + WinRT fallback), click the **trash icon** to unpair/remove it, and disconnected devices clearly show **Not connected**.

---

## Screenshots

| Dark Theme | Light Theme |
| :---: | :---: |
| ![Dark Theme](docs/images/dark.jpg) | ![Light Theme](docs/images/light.jpg) |

<p align="center">
  <img src="docs/images/clipboard.jpg" width="90%" alt="Smooth+ Clipboard History and Screenshot Shelf">
</p>

---

## Core Features

- **Floating Glass Islands** — Separate, reorderable islands for apps, clock/weather, CPU, memory, disks, network, GitHub activity, screen time, wallpaper, and tray icons.
- **Dynamic Center Pill** — Shows live media playback with sound wave, timers, focus mode, upcoming calendar events, login codes, microphone/camera indicators, and notifications.
- **Native Performance** — Single standalone Rust executable rendered with the native Windows compositor. No Electron, no browser engine, no background service, no account, and no telemetry.
- **Built-in Utilities** — Start & search menu, live `Alt+Tab` window switcher, quick settings, clipboard history (`Win+V`), and drag-and-drop screenshot shelf.
- **Safe Taskbar Guard** — A lightweight watchdog restores the native Windows taskbar automatically if Smooth+ closes or crashes.

---

## Performance & Resource Usage

**Smooth+** is tuned to stay lightweight on low-end PCs (native Rust + Windows compositor, zero Electron/WebView overhead):

| Process | Private RAM | Working Set | Startup CPU |
| :--- | :---: | :---: | :---: |
| **`Smooth+.exe` (main shell)** | `~25.7 MB` | `~73.0 MB` | `~0.72s` *(~36% lower after optimizations)* |
| **`Smooth+.exe` (watchdog guard)** | `~2.2 MB` | `~1.5 MB` | `~0.03s` |

*Measured on Windows 11 (Intel UHD Graphics, release build).*

### Low-End PC Optimizations
- **Halved icon-loader threads (`4` → `2`)** — lower idle thread count and stack overhead.
- **Tighter icon bitmap cache (`500` → `160` + `shrink_to_fit()`)** — releases unused icon memory earlier.
- **Reduced idle stats polling (`2s` → `3s`)** — ~33% fewer background CPU wakeups on the idle bar (open widget panels stay at `1s`).
- **Cached downscaled wallpaper sources (`1/10` scale)** — dragging the Blur intensity slider skips re-decoding full wallpaper images from disk, uses ~36% fewer blur pixels, and frees the cache when *Wallpaper* glass is off.
- **Tight release build** — compiled with fat LTO, `opt-level = "s"`, `codegen-units = 1`, and stripped symbols (`~4.21 MB` standalone executable).

---

## Installation

Choose how you want to run **Smooth+**:

### Try Safely First (no permanent changes)
1. **Download `Smooth+ Try.exe`** from the [**v1.0 Release**](https://github.com/Ayush-ghost/Smooth-Plus/releases/tag/v1.0).
2. **Double-click `Smooth+ Try.exe`** — it runs safely alongside your normal Windows taskbar without replacing it or changing any system settings. *(Any copy of `Smooth+.exe` with `try` in its filename automatically opens in safe try mode.)*

### Full App / Install
1. **Download [`Smooth+.exe`](https://github.com/Ayush-ghost/Smooth-Plus/releases/download/v1.0/Smooth%2B.exe)** directly from the [**v1.0 Release**](https://github.com/Ayush-ghost/Smooth-Plus/releases/tag/v1.0).
2. **Double-click `Smooth+.exe`** to run it right away — it's a single standalone executable (no installer wizard required).
3. *(Optional)* Run from a terminal if you want to install it permanently or test safely:

| Command | What it does |
| :--- | :--- |
| `Smooth+ Try.exe` | Standalone try build — double-click to test safely alongside your normal Windows taskbar |
| `Smooth+.exe --try` | Test safely alongside your normal Windows taskbar without changing anything |
| `Smooth+.exe --install` | Install to `%LOCALAPPDATA%\Programs\Smooth+` with a Start Menu shortcut & *Installed apps* entry |

> **SmartScreen Notice:** Because `Smooth+.exe` is not code-signed with a paid certificate, Windows may show *"Windows protected your PC"* on first run. Click **More info → Run anyway**.

---

## Recommended Glass Settings

If **Live** glass appears solid black on your GPU/Windows build, switch to **Wallpaper** glass in *Settings → Appearance → Glass* (or edit `%LOCALAPPDATA%\Smooth\config.toml`):

```toml
[general]
updates = false      # Keep Smooth+ from being overwritten by upstream updates

[look]
theme = "auto"
glass = "wallpaper"
tint = 0.0
blur_on = false     # Toggle On in Settings → Appearance → Glass for blurred wallpaper glass
blur = 9             # Adjust 0–30 px in Settings → Appearance → Glass
accent = ""          # Automatically matches your wallpaper (including edge glow)

[bar]
hide = "never"       # Toggle On in Settings → Bar for Windows-style auto-hide
```

> **Tip:** Smooth+ reads wallpapers without applying JPEG EXIF rotation tags. If a photo's blurred tint looks rotated sideways, save an upright copy with the EXIF orientation tag removed.

---

## Building from Source

Requires Rust (`stable` MSVC toolchain) and Visual Studio 2022 C++ Build Tools:

```powershell
cargo test --workspace --locked
cargo build --release --locked -p smooth-shell
```

The compiled executable will be at `target\release\smooth.exe` (rename to `Smooth+.exe` when distributing).

---

## Feedback & Community

Like **Smooth+**, found a bug, or have an idea?

- **⭐ Star the repo** at the top right if you enjoy Smooth+.
- **💬 [Join Discussions](https://github.com/Ayush-ghost/Smooth-Plus/discussions)** to upvote ideas, react with 👍 / 👎, and leave comments.
- **🐛 [Open an Issue](https://github.com/Ayush-ghost/Smooth-Plus/issues)** to report bugs or request new features.

---

## Credits & License

**Smooth+** is licensed under the **GNU General Public License v3.0 (GPL-3.0)** — see [LICENSE](LICENSE).

- **All modifications in Smooth+ were done by Ayush Sharma.**
- **Upstream repository & core shell:** **[fursonek/smooth](https://github.com/fursonek/smooth)** — huge credit to the Smooth creator and contributors for building the original native Rust Windows 11 shell.
- **Dynamic edge glow fix:** **[fursonek/smooth#953](https://github.com/fursonek/smooth/pull/953)** — upstream pull request fixing edge glow accent updates.
- **Built & customized with:** **[Antigravity](https://antigravity.google)** — assisted with diagnosing the live-glass and EXIF wallpaper bugs, applying PR #953, adding the blur toggle/slider and auto-hide switch, branding Smooth+, creating the showcase visuals, and packaging the v1.0 release.
- Smooth+ is an independent open-source project and is not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.

---

## Uninstalling

You can close or completely remove **Smooth+** at any time:

- **Removing `Smooth+ Try.exe`:** It makes no permanent changes — simply click **Quit** in *Settings → About* (or run `"Smooth+ Try.exe" --quit`) and delete `Smooth+ Try.exe`.
- **Quit and restore the Windows taskbar:** Run `Smooth+.exe --quit` (or click **Quit** in *Settings → About*).
- **Uninstall via Windows Settings:** Open **Settings → Apps → Installed apps → Smooth+ → Uninstall**.
- **Uninstall via command line:** Run `Smooth+.exe --uninstall` (removes the installed executable, Start Menu shortcut, and startup entry, and asks before deleting your settings/notes in `%LOCALAPPDATA%\Smooth`).
- **Force-restore the Windows taskbar (if ever needed):** Run `Smooth+.exe --restore`.
