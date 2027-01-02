# Smooth+ — Bug Fixes & Updates

A short log of bugs and issues fixed in **Smooth+** (maintained by **Ayush Sharma**).

## Fixed Issues

### Windows 10 Compatibility
- **`VCRUNTIME140.dll was not found` on Windows 10 / fresh Windows 11 PCs:** Enabled static CRT linking (`+crt-static` via `.cargo/config.toml` and `.github/workflows/ci.yml`) so `Smooth+.exe` and `Smooth+ Try.exe` run standalone with zero VC++ Redistributable or `api-ms-win-crt-*.dll` dependencies.

### GitHub Actions / Releases
- **`release / build` failing on `v2.0` tag push:** Switched `.github/workflows/release.yml` to manual `workflow_dispatch` with static CRT flags and relaxed the strict tag/changelog check (fixes failure when publishing releases manually with `Smooth+.exe` / `Smooth+ Try.exe`).

### Brightness Pill & Sleep Recovery
- **Old Windows brightness pill overlapping Smooth+'s pill:** Added a 60 ms burst poll after OSD events, a 1500 ms matching window (for drivers that lag past 400 ms), `EVENT_OBJECT_UNCLOAKED` detection, and instant hook-thread hiding (`HIDE_BUBBLE_FAST`) to eliminate the ~2 ms flash on press-and-hold.
- **Brightness pill breaking after laptop lid close / sleep:** Replaced the permanent polling-disable latch with a 2-second retry timer, reset bubble state on wake/unlock (`Ev::Resumed`, `Ev::Visible`), and handled `PBT_APMRESUMESUSPEND`.

### Wallpaper & Visual Fixes
- **Unreadable text in Start menu, Settings & panels over busy/white backgrounds:** Added an adaptive contrast scrim (`GlassStyle.scrim` + `scrim_for` for compact taskbar islands) **plus** a `1/3`-scale blurred frosted live Liquid Glass layer (`panel_scrim_for`: `0.62–0.78` black in dark theme, `0.68–0.82` white in light theme) for Start menu, Settings, Quick Settings, Weather, Clipboard, Home, context menus, tooltips, cargo, and expanded bar islands. Drops the blurred layer when panels close for zero idle overhead.
- **Taskbar app hover effect:** Added springy `4.5 px` lift, `1.10×` scale pop, and a soft wallpaper-accent radial glow halo (`pic_halo`) on hovered taskbar app icons and the Start button.
- **Added live Liquid Glass effect across taskbar, menus, panels, and Settings:** Added *Liquid glass* toggle (mutually exclusive with *Blur*) and intensity slider (`0–100%`) with bright white bevel rim, multi-stop glossy sheen, optical saturation lift, and live `WDA_EXCLUDEFROMCAPTURE` screen capture with adaptive `50 ms / 120 ms` smoothing (clearly labeled in Settings as using more CPU/RAM).
- **Sideways/misaligned wallpaper behind taskbar (EXIF Orientation):** Applied WIC `IWICBitmapFlipRotator` inside `image::load()` so wallpapers with EXIF rotation tags align upright automatically.
- **Taskbar & edge glow not updating after wallpaper change:** Added a start/middle/end content hash to the wallpaper cache, handled `ImmersiveColorSet` theme broadcasts, and added delayed follow-up refresh ticks (`450 ms` / `800 ms` + `1500 ms`).
- **Dynamic edge glow stuck on default blue:** Applied upstream [PR #953](https://github.com/fursonek/smooth/pull/953) so the bottom-edge opening glow matches the active wallpaper/accent color.
- **White cloud / fog icon in Weather tab & bar:** Replaced the white `☁️` / `🌫️` icons with a solid filled sky-blue cloud (`#3BA6FF`).
- **Live glass rendering solid black on some GPUs:** Defaulted *Blur* On to switch background to *Wallpaper* with `tint = 0.0` (range `0.0`–`0.95`).

### Bluetooth Controls
- **Bluetooth battery pill with custom Earbuds logo & remembered devices (`Island::Bluetooth`):** Added an auto-showing left-side pill whenever Bluetooth devices connect (with `15 s` battery polling while Bluetooth is on, low-battery warning colors, and **On / Off toggle** in *Settings → Bar → Islands → Bluetooth battery pill*). Auto-detects 10 device types using name heuristics + classic Class of Device (`cod`), draws a custom transparent-cutout Direct2D vector **pair of earbuds** (`Painter::earbuds`), provides a clickable manual icon picker in the popup, and automatically remembers every connected device and its type in `config.toml` (`[bar.bt_icons]`).
- **Devices not clickable & no delete option:** Enabled click-to-connect / disconnect (`KSPROPSETID_BtAudio` + WinRT fallback), added a trash icon to unpair/remove devices, and showed connected device names with battery percentage.
- **Confusing "Paired" status text:** Changed disconnected Bluetooth device status label from **Paired** to **Not connected**.

### Branding, Performance & Packaging
- **GPU usage meter & toggle (`Island::Gpu`):** Added a live taskbar GPU meter (icon, `%`, 30-sample sparkline) and 60-sample popup card backed by Windows PDH (`\GPU Engine(*engtype_3D)\Utilization Percentage`). Reports busiest adapter on dual-GPU laptops, skips waking discrete GPUs, defaults **Off** in *Settings → Bar → Islands → GPU*, and immediately closes its PDH query when turned off.
- **High RAM & GPU usage in Liquid Glass mode:** Replaced per-frame `8 MB` GDI `DIBSection` + `to_vec()` + `pixels.clone()` churn with reusable `StripCapture` (`StretchBlt`) buffers; split compact `1/2`-scale taskbar strip (`~165 KB` VRAM) from `1/4`-scale in-place blurred panel captures (`~518 KB` max) with independent hashes; reused the cached shadow `NineGridBrush` (`GlassStyle::with_backdrop`) and a single shared saturation `CompositionBrush` per style; relaxed `Tick::Liquid` from `50/120 ms` to `100/350 ms`; shrank fallback Liquid Glass wallpaper cache (`1/2 → 1/4`); and immediately freed/trimmed D3D resources when panels close or Liquid Glass turns off.
- **Auto-update linked to `Ayush-ghost/Smooth-Plus`:** Turned auto-update back **On** by default, pointed releases to `Ayush-ghost/Smooth-Plus`, matched `Smooth+.exe` assets (with `smooth.exe` fallback), supported 2-part tags like `v2.0`, and bumped Settings → About version to **`2.0.0`**.
- **Version & branding:** Rebranded app metadata and installer paths to **Smooth+** and kept *About* version synced with `Cargo.toml`.
- **Try mode:** Added standalone `Smooth+ Try.exe` (auto-runs in safe `--try` mode whenever filename contains `try`).
- **Low-end PC optimizations:** Halved icon-loader threads (`4 → 2`), capped icon cache (`500 → 160`), and slowed idle bar stats polling (`2s → 3s`).
