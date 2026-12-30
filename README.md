<h1 align="center">SmoothPet</h1>
<p align="center">A Windows desktop shell based on <a href="https://github.com/fursonek/smooth">Smooth</a>, combined with an interactive Bar Pet and bundled 3D PetCursor — written in Rust.</p>
<p align="center">
  <a href="https://github.com/BinhDang23/SmoothPet/releases/latest">Download</a> ·
  <a href="TODO.md">Roadmap</a> ·
  <a href="BUILD.md">Build from source</a> ·
  <a href="PETCURSOR-BRIDGE.md">PetCursor Bridge</a>
</p>

<!-- Bỏ comment dòng dưới khi bạn đã thêm ảnh banner vào docs/images/banner.png -->
<!-- <p align="center"><img src="docs/images/banner.png" width="100%" alt="SmoothPet bar with Pill Hub, Prism glass theme and PetCursor"></p> -->

**SmoothPet** takes the place of the Windows taskbar, Start menu, Alt+Tab, and quick settings. It is a native Rust shell rendered with Windows Composition — no browser engine, no account, no background telemetry — paired with **Pet Island** on the bar and **PetCursor** (`PetCursor.exe`), a companion desktop pet bundled right inside the same installation folder.

> **State: V5.3.3, active fork.** It runs carefully alongside your taskbar, and `smooth.exe --try` launches it next to the normal Windows taskbar without changing anything.
>
> **Note on Windows SmartScreen:** Binaries are currently unsigned, so Windows Defender may show an ML heuristic warning (`Wacatac.!ml`). Source code is fully open under GPLv3 / MIT for review and self-building.

## What it does

**The bar & glass themes** offer one island per thing: open apps, date & weather, CPU/RAM/disk/network, AI plan limits, GitHub activity, tray icons, and a quick close button. Choose **Classic, Glass, Liquid, Solid, or Prism** with 10 preset palettes, custom `#RRGGBB` colours, opacity, and highlights. Drag islands and apps to reorder them, hide automatically, or show the bar on every monitor.

**Pet Island (on the bar)** brings a living cat right onto the taskbar with **12 skins**, **12 scenes** (including Aurora & Starfield), **Smooth / Pixel** rendering styles, adjustable length, walk speed, sleep timer, and speech bubbles. Single-click to pet, double-click to feed, triple-click to play with yarn, and right-click for status.

**PetCursor (separate bundled app)** lives inside the same install folder (`PetCursor.exe`) and follows your cursor in 3D:
- **11 characters:** Black, Orange, Tuxedo, Calico, Siamese, White, Maine Coon, Dog, Hamster, Rabbit, and Goose.
- **Interactive toys & rooms:** Yarn, Basket, Tennis, Beach, and Dots balls (drag & throw), plus idle Cat Room and Goose Pond scenes.
- **Controlled directly from Smooth:** open *Settings → PetCursor Setting* to toggle, switch skins, scale (`35–300%`), FPS limit (`15–60`), low-power mode, grooming, dot indicator, and external PNG sprites without restarting.
- *Standalone mode:* launching `PetCursor.exe` directly opens its own system tray menu. Close the standalone instance before enabling the integrated mode inside Smooth.

**The Pill & Hub** sits in the middle showing music with live seeking, timers, Focus sessions, notifications, login codes, screenshots, and greetings. Click to open the **Hub** with **Now**, **Windows**, and **Tools** tabs.

**Task Star (Ngôi sao tác vụ)** replaces the Today button on the Pill: hover to enlarge and sparkle, click to open a searchable, sortable list of running apps with per-app icons, RAM usage (GB), and quick End Task.

**Start, Search & Alt+Tab** open instantly with <kbd>Win</kbd> and <kbd>Alt</kbd>+<kbd>Tab</kbd>, indexing apps, Steam games, files, quick math (`timer 10`, `yt lo-fi`, `gh rust`), and live window previews.

**Clipboard (<kbd>Win</kbd>+<kbd>V</kbd>)** keeps texts, links, colours, files, and image previews with search and pinning.

**AI plan limits** display compact quota rings on the bar by reading local data from [T3 Code](https://github.com/pingdotgg/t3code), the Claude app, Claude Code, Codex, or custom JSON/HTTPS feeds — showing remaining limits, reset times, and an animated quota cat indicator.

**Quick settings** hold Wi-Fi, Bluetooth & device batteries, per-app volume mixer, brightness, power mode, colour picker, night light, and background tray icons (`In the background`) with pinning support.

**Languages:** English, Tiếng Việt, Čeština, Deutsch, Español, Français, Italiano, Magyar, Polski, Português, Türkçe, Русский, 日本語, 简体中文, 繁體中文, and 한국어.

| Keys | Action |
|---|---|
| <kbd>Win</kbd> or <kbd>Ctrl</kbd>+<kbd>Esc</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | Switch to app on the bar (+ <kbd>Shift</kbd> for new window) |
| <kbd>Win</kbd>+<kbd>A</kbd> | Quick settings |
| <kbd>Win</kbd>+<kbd>N</kbd> | Notifications |
| <kbd>Win</kbd>+<kbd>B</kbd> | Background tray icons |
| <kbd>Win</kbd>+<kbd>V</kbd> | Clipboard history |
| <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>V</kbd> | Volume mixer & sound output |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | Live window switcher (type to filter, <kbd>Del</kbd> to close) |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>M</kbd> | Hide / show PetCursor temporarily (fallback: <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>M</kbd>) |
| Right-click Settings gear | Open Pet Setting directly |

## Your taskbar always comes back

- Settings and user data are stored separately in `%LOCALAPPDATA%\Smooth\` (or `SMOOTH_HOME`), so upgrading or reinstalling never resets your configuration.
- Safe test mode: `.\smooth.exe --try` leaves the Windows taskbar and shortcuts untouched.
- If the Windows taskbar ever fails to reappear, run from PowerShell in the install folder:

| Command | Purpose |
|---|---|
| `.\smooth.exe --version` | Show version |
| `.\smooth.exe --quit` | Quit Smooth cleanly |
| `.\smooth.exe --restore` | Restore the Windows taskbar |
| `.\smooth.exe --uninstall` | Uninstall Smooth |

## Install

1. Download **`SmoothPet_Setup.exe`** from [Releases](https://github.com/BinhDang23/SmoothPet/releases/latest).
2. Run the installer — it defaults to `%LOCALAPPDATA%\Programs\SmoothPet` (no administrator rights required).
3. Choose your optional shortcuts for **Smooth** and **PetCursor (separate app)** on the Desktop and Start Menu.
4. Note: **PetCursor** is a separate executable (`PetCursor.exe`) installed inside the same folder. Simply launch **Smooth** for daily use and toggle PetCursor under *Settings → PetCursor Setting*.

## Building from source

Requires **Rust stable x64**, Cargo, and either MSVC (Visual Studio C++ Build Tools + Windows SDK) or MinGW-w64 (`x86_64-pc-windows-gnu`).

```bat
Build.cmd
```

See [BUILD.md](BUILD.md) for detailed build/test steps and [PETCURSOR-BRIDGE.md](PETCURSOR-BRIDGE.md) for the JSON IPC bridge contract between Smooth and PetCursor.

## Upstream credits

- **Smooth** — [fursonek/smooth](https://github.com/fursonek/smooth)
- **PetCursor** — MIT-licensed companion desktop pet (`cat-cursor-main/`)

## Licence

- **SmoothPet** (modified from Smooth) is free software under **GNU GPL, version 3** (`LICENSE`). Corresponding source code is provided alongside releases.
- The `motion`, `shapes`, and `compose` crates are available under **MIT or Apache 2.0**.
- **PetCursor** is licensed under **MIT** (`cat-cursor-main/LICENSE` / `PetCursor-LICENSE.txt`).
- Weather data is provided by [Open-Meteo](https://open-meteo.com/), licensed under **CC BY 4.0**.

SmoothPet is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
