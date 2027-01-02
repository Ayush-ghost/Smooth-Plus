<p align="center">
  <img src="docs/images/banner-v2.jpg" width="100%" alt="Smooth+ (Smooth-Plus) — Floating Glass Taskbar & Shell for Windows 10 & 11 · v2.0">
</p>

<h1 align="center">Smooth+ (Smooth-Plus)</h1>

<p align="center">
  A sleek floating glass taskbar &amp; shell for <strong>Windows 10 &amp; 11</strong> — featuring dynamic wallpaper-matched edge glow, live blur controls, auto-hide toggle, instant brightness pill slider, and full Bluetooth device controls.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-v2.0-0ea5e9?style=flat-square" alt="Version v2.0">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%26%2011-0078D4?style=flat-square&logo=windows&logoColor=white" alt="Windows 10 & 11">
  <img src="https://img.shields.io/badge/built%20with-Rust-orange?style=flat-square&logo=rust&logoColor=white" alt="Built with Rust">
  <img src="https://img.shields.io/badge/license-GPL--3.0-22c55e?style=flat-square" alt="License GPL-3.0">
</p>

<p align="center">
  <a href="https://github.com/Ayush-ghost/Smooth-Plus/releases/download/v2.0/Smooth%2B.exe"><strong>⬇ Download Smooth+.exe (v2.0)</strong></a> ·
  <a href="#whats-new-in-smooth-v20">What's New</a> ·
  <a href="#installation">Install</a> ·
  <a href="#recommended-glass-settings">Glass Tips</a> ·
  <a href="https://github.com/fursonek/smooth">Upstream Project</a>
</p>

---

## What's New in Smooth+ v2.0

<p align="center">
  <img src="docs/images/features-v2.jpg" width="100%" alt="What's New in Smooth+ v2.0: Windows 10 & 11 Standalone, Instant Brightness Pill, Bluetooth Controls, Dynamic Polish">
</p>

Built on top of [fursonek/smooth](https://github.com/fursonek/smooth) (GPL-3.0), **Smooth+ v2.0** brings standalone Windows 10 support plus every polish & fix since v1.0:

- **Windows 10 & 11 Standalone Support** — Statically linked CRT (`+crt-static`) removes the `VCRUNTIME140.dll` and `api-ms-win-crt-*.dll` dependencies completely. No Visual C++ Redistributable required — just download and run on Windows 10 or Windows 11. Automatically falls back from *Live* glass to *Wallpaper* glass on Windows 10.
- **Instant Brightness Pill Slider (Sleep/Lid-Close Resilient)** — Adjusting brightness (via slider or laptop brightness keys) shows a clean sun + slider pill and hides the native Windows 11 brightness pill with zero overlap or flash (`60 ms` burst polling, `1500 ms` matching window, `HIDE_BUBBLE_FAST` hook-thread hiding, and `EVENT_OBJECT_UNCLOAKED`). Automatically recovers after sleep, hibernate, or laptop lid close/reopen.
- **Bluetooth Battery Pill & Custom Device Logos** — Automatically pops up on the **left side** of the bar whenever any Bluetooth device connects, showing its battery `%` (with low-battery warning colors) and an auto-detected device logo (**Headphones**, custom vector **Earbuds** silhouette, **Speaker**, **Mouse**, **Keyboard**, **Controller**, **Phone**, **Watch**, **Laptop**, or **Bluetooth**). Click the pill to open a popup with a **manual icon picker**, automatically **remembers every connected device and its type** in `config.toml`, refreshes every `15 s` while Bluetooth is on, and includes an **On / Off toggle** in *Settings → Bar → Islands → Bluetooth battery pill*.
- **Bluetooth Device Controls & Battery** — Click any Bluetooth device row to **connect** or **disconnect** (audio devices via native `KSPROPSETID_BtAudio` + WinRT fallback), click the **trash icon** to unpair/remove it, see matching device icons with battery percentage (e.g., `Headphones · 80%`), and view **Not connected** for disconnected devices.
- **Dynamic Edge Glow & Wallpaper Auto-Refresh ([PR #953](https://github.com/fursonek/smooth/pull/953))** — The taskbar accent and bottom-edge opening glow update automatically whenever your wallpaper or theme color changes, using a start/middle/end content hash, `ImmersiveColorSet` broadcasts, and delayed follow-up refresh ticks.
- **Solid Blue Weather Cloud** — White `☁️` / `🌫️` weather icons are replaced with a crisp solid filled sky-blue vector cloud (`#3BA6FF`) in both the taskbar weather pill and the Weather tab.
- **Blur Toggle & Live Intensity Slider** (*Settings → Appearance → Glass*) — Turn wallpaper blur **On/Off** and drag the **Blur intensity** slider (`0`–`30 px`) in real time. Turning Blur **On** automatically switches **Background** to **Wallpaper** and sets **Tint** to **0** (`0.0`–`0.95` range) and turns off *Liquid glass*.
- **Live Liquid Glass Effect & Intensity Slider** (*Settings → Appearance → Glass*) — Clear glossy macOS-style rim sheen across the taskbar with **frosted, blurred live Liquid Glass** behind large text panels (**Start menu**, **Settings**, **Quick Settings**, **Weather**, **Clipboard**, **Home**, and menus) so text stays crisp even over busy or white windows. Captures the live screen using reused GDI `StretchBlt` buffers — `1/2`-scale taskbar strip (`~165 KB` VRAM) and `1/4`-scale blurred panel (`~518 KB` max) with independent hashes, shared shadow/saturation GPU brushes, `100 ms / 350 ms` adaptive polling, and immediate D3D trimming when panels close or Liquid Glass turns off. Turning *Liquid glass* **On** automatically turns **Blur Off**.
- **GPU Usage Meter & Toggle** (*Settings → Bar → Islands → GPU*) — Live taskbar GPU meter (icon, `%`, and 30-sample mini sparkline) with a clickable 60-sample history popup. Powered by Windows PDH (`\GPU Engine(*engtype_3D)\Utilization Percentage`) with zero discrete GPU wakeup, busiest-adapter reporting on dual-GPU laptops, and instant query cleanup when toggled **Off** (off by default).
- **Adaptive Text Readability Scrim** — Automatically adds a smooth dark smoke scrim over bright/white backgrounds (dark theme) or light frost over dark backgrounds (light theme), with stronger frosted contrast (`0.62–0.78` dark / `0.68–0.82` light) on open panels and menus so text stays sharp even when `tint = 0`.
- **Taskbar App Hover Effect** — Smooth springy lift (`4.5 px`), subtle scale pop (`1.10×`), and a soft wallpaper-accent radial glow halo glide smoothly across hovered taskbar app icons and the Start button (respects Windows' reduced-motion setting).
- **EXIF Wallpaper Orientation Fix** — Automatically applies EXIF rotation (`IWICBitmapFlipRotator`) when loading wallpapers so portrait/rotated images always align upright behind the glass.
- **Auto-Hide Taskbar Switch** (*Settings → Bar → Position*) — Simple **On / Off** toggle right above *Hide by itself* (On = `Always`, Off = `Never`).
- **Full `Smooth+` Rebrand** — Display name, executable metadata (`Smooth+.exe`), Start Menu shortcut, install folder, and uninstall entry updated to `Smooth+`. Keeps `%LOCALAPPDATA%\Smooth` as the data directory so existing settings carry over seamlessly.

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

- **Floating Glass Islands** — Separate, reorderable islands for apps, clock/weather, CPU, GPU, memory, disks, network, Bluetooth battery pill, GitHub activity, screen time, wallpaper, and tray icons.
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
- **Cached downscaled wallpaper sources (`1/10` blur scale, `1/4` Liquid Glass fallback)** — dragging the Blur intensity slider skips re-decoding full wallpaper images from disk, uses ~36% fewer blur pixels, and frees the cache when *Wallpaper* glass is off.
- **Reused Liquid Glass capture & shared GPU brushes** — eliminates per-frame `8 MB` GDI/Vec allocations, reuses the cached shadow `NineGridBrush` and a single shared saturation `CompositionBrush` per style, splits bar (`1/2`-scale) vs panel (`1/4`-scale, in-place blur) captures, relaxes polling to `100 ms / 350 ms`, and trims D3D resources when panels close or Liquid Glass turns off.
- **Standalone static-CRT release build** — compiled with fat LTO, `opt-level = "s"`, `codegen-units = 1`, stripped symbols, and `+crt-static` (`~4.46 MB`, zero VC++ runtime DLLs required).

---

## Installation

Choose how you want to run **Smooth+**:

### Try Safely First (no permanent changes)
1. **Download `Smooth+.Try.exe`** from the [**v2.0 Release**](https://github.com/Ayush-ghost/Smooth-Plus/releases/tag/v2.0).
2. **Double-click `Smooth+.Try.exe`** — it runs safely alongside your normal Windows taskbar without replacing it or changing any system settings. *(Any copy of `Smooth+.exe` with `try` in its filename automatically opens in safe try mode.)*

### Full App / Install
1. **Download [`Smooth+.exe`](https://github.com/Ayush-ghost/Smooth-Plus/releases/download/v2.0/Smooth%2B.exe)** directly from the [**v2.0 Release**](https://github.com/Ayush-ghost/Smooth-Plus/releases/tag/v2.0).
2. **Double-click `Smooth+.exe`** to run it right away — it's a single standalone executable (no installer wizard or Visual C++ Redistributable required).
3. *(Optional)* Run from a terminal if you want to install it permanently or test safely:

| Command | What it does |
| :--- | :--- |
| `Smooth+.Try.exe` | Standalone try build — double-click to test safely alongside your normal Windows taskbar |
| `Smooth+.exe --try` | Test safely alongside your normal Windows taskbar without changing anything |
| `Smooth+.exe --install` | Install to `%LOCALAPPDATA%\Programs\Smooth+` with a Start Menu shortcut & *Installed apps* entry |

> **SmartScreen Notice:** Because `Smooth+.exe` is not code-signed with a paid certificate, Windows may show *"Windows protected your PC"* on first run. Click **More info → Run anyway**.

> **Windows 10 Note:** Smooth+ v2.0 runs cleanly on Windows 10 using *Wallpaper* glass. Windows 10's native volume/brightness popup (`NativeHWNDHost`) is not hidden automatically yet, so it may briefly appear alongside Smooth+'s pill.

---

## Recommended Glass Settings

If **Live** glass appears solid black on your GPU/Windows build (or on Windows 10), switch to **Wallpaper** glass in *Settings → Appearance → Glass* (or edit `%LOCALAPPDATA%\Smooth\config.toml`):

```toml
[general]
updates = true       # Checks Ayush-ghost/Smooth-Plus for new Smooth+ releases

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

> **Tip:** Smooth+ v2.0 automatically applies JPEG EXIF orientation tags via WIC so rotated photos line up upright behind the glass.

---

## Building from Source

Requires Rust (`stable` MSVC toolchain) and Visual Studio 2022 C++ Build Tools (`.cargo/config.toml` automatically enables static CRT linking):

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
- **Built & customized with:** **[Antigravity](https://antigravity.google)** — assisted with diagnosing the live-glass and EXIF wallpaper bugs, applying PR #953, adding the blur toggle/slider, auto-hide switch, brightness pill, Bluetooth controls, blue weather cloud, frosted Liquid Glass panels, adaptive text scrim, app hover effect, Windows 10 static-CRT build, showcase visuals, and packaging.
- Smooth+ is an independent open-source project and is not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.

---

## Uninstalling

You can close or completely remove **Smooth+** at any time:

- **Removing `Smooth+.Try.exe`:** It makes no permanent changes — simply click **Quit** in *Settings → About* (or run `"Smooth+.Try.exe" --quit`) and delete `Smooth+.Try.exe`.
- **Quit and restore the Windows taskbar:** Run `Smooth+.exe --quit` (or click **Quit** in *Settings → About*).
- **Uninstall via Windows Settings:** Open **Settings → Apps → Installed apps → Smooth+ → Uninstall**.
- **Uninstall via command line:** Run `Smooth+.exe --uninstall` (removes the installed executable, Start Menu shortcut, and startup entry, and asks before deleting your settings/notes in `%LOCALAPPDATA%\Smooth`).
- **Force-restore the Windows taskbar (if ever needed):** Run `Smooth+.exe --restore`.
