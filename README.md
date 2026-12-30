<p align="center"><img src="docs/images/banner.svg" width="100%" alt="SmoothPet · Pet Island, Pill Hub &amp; PetCursor for Windows 11"></p>

<h1 align="center">SmoothPet</h1>

<p align="center">A floating taskbar for Windows 11. Keep your pets, your apps and your next meeting in sight.</p>
<p align="center">
  <a href="#start"><b>Get started</b></a> ·
  <a href="#pets">Pet Island</a> ·
  <a href="#hub">Pill Hub</a> ·
  <a href="#limits">AI limits</a> ·
  <a href="#build">Build from source</a> ·
  <a href="README.vi.md">Tiếng Việt</a>
</p>

Pin a few apps, start a timer and drop a file onto the pill to pick up later. When a build finishes, the pets on your bar can celebrate with you. SmoothPet pairs the native Rust desktop shell from [Smooth](https://github.com/fursonek/smooth) with a **Pet Island** on the bar and an optional **PetCursor** that follows your pointer.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/prism-dark.png">
  <img src="docs/images/prism-light.png" width="100%" alt="Prism bar with three cats, a music player, pinned apps and battery status">
</picture>

<a id="start"></a>
## Try it alongside the Windows taskbar

For Windows x64, check [Releases](https://github.com/BinhDang23/SmoothPet/releases) for a packaged build or [build from source](#build). If you have the portable ZIP, extract the whole folder and keep `smooth.exe` and `PetCursor.exe` together.

Quit any running copy of Smooth, then open PowerShell in the application folder and run

```powershell
.\smooth.exe --try
```

This keeps the Windows taskbar and system shortcuts active. To switch to SmoothPet, quit the trial from **Settings → About → Quit**, then open `smooth.exe` normally. Use the gear on the bar to open Settings. Right-click it to go straight to your pets.

<a id="pets"></a>
## A little company on the bar

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/images/pet-snow.png">
    <img src="docs/images/party.webp" width="78%" alt="A beagle, a Samoyed and a Mandarin duck playing ball on Pet Island">
  </picture>
</p>

Open **Pet Setting → Pet Party** and choose **Solo**, **Duo** or **Trio**. Mix 22 skins with 16 backgrounds. Pick a moonlit lake in Smooth mode, switch to Pixel, or let **Pet Weather** follow the location you chose in Weather and accounts.

Click the part of the island where your pet lives. In Trio, each pet gets a third of the island.

| One click | Two | Three | Four | Five · 60 XP |
| :---: | :---: | :---: | :---: | :---: |
| Pet | Feed | Throw yarn | Dance | Double jump |

Each sequence earns the island **3 XP**. Unlock a scarf at 30 XP, a star charm and double jump at 60, and the Moon coat at 90. With **Pet Emotion** enabled, pets can move to music, warn you about a low battery and react to builds that Live Activities detects.

<details>
<summary><b>Compare Pixel and Smooth</b></summary>

<p align="center"><img src="docs/images/pet-pixel.png" width="49%" alt="Pixel · Aurora"> <img src="docs/images/pet-snow.png" width="49%" alt="Smooth · Snow"></p>

For three pets, start with a length of 280 px. Right-click a pet to check hunger and happiness with speech bubbles enabled.
</details>

### Take a pet beyond the bar

Turn on **PetCursor Setting → Enable PetCursor**. Choose from 17 characters, including a corgi, a rabbit and a school of five fish. Drag and release one of nine toys. A marble rolls farther, while a rubber ball bounces higher.

<p align="center"><img src="docs/images/kennel.png" width="49%" alt="Dog room with three available coat designs"> <img src="docs/images/aquarium.png" width="49%" alt="Five fish swimming in the aquarium"></p>

The dog room above shows three breeds together for comparison. PetCursor hosts one companion or one school at a time. Use **Preview → Test room** to see a room for 15 seconds and adjust its size.

With **Interactive Pet World** on, an idle pet may sleep, visit the island or perch on a window. To invite it over, put Pet Island on your primary display and choose **Play together → Visit** while the pet is outside its room.

<a id="hub"></a>
## One pill, six views

Hold <kbd>Shift</kbd> and scroll over the pill to move between **Now**, **Apps**, **Tools**, **Alerts**, **Live** and **Today**. Once the Hub opens, press <kbd>1</kbd> through <kbd>6</kbd> to jump straight to a view. Scrolling over the collapsed pill changes volume.

<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/live-dark.png"><img src="docs/images/live-light.png" width="49%" alt="Live shows downloads, builds, extraction and installation"></picture>
  <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/today-dark.png"><img src="docs/images/today-light.png" width="49%" alt="Today shows weather, an upcoming meeting and a task"></picture>
</p>

- **Live Activities** tracks recognized downloads, builds, extractions and installs. A percentage appears when the source exposes progress. Short jobs can finish between checks.
- **Today** puts the next appointment, weather and tasks together. Tick off a task without leaving the Hub.
- **Task Star** opens a searchable list of running apps with memory usage. Save your work before using **End task**. It closes matching processes immediately.

<a id="limits"></a>
## How much is left this week?

Open **Settings → AI limits → Display style**. Choose an available source such as Codex, Claude Code or T3 Code, or point SmoothPet at a JSON file or HTTPS feed. Each account shows its own reset times. The examples below use demo data.

| Dual rings | Battery cells |
| :---: | :---: |
| ![Session and week](docs/images/limits-rings.png) | ![Twenty cells per limit](docs/images/limits-cells.png) |
| **Liquid glass** | **Watch cat** |
| ![Liquid levels](docs/images/limits-glass.png) | ![Cat following session allowance](docs/images/limits-cat.png) |

The cat follows the **first limit** for each account. It runs above 50% remaining, slows down as you use more, and sleeps at 10% or less.



## Make it yours

Try **Bar → Glass & colour → Prism** with opacity at 72 and highlights at 85. Under **Dynamic Themes**, the bar can follow your wallpaper, the time of day or the active app. Move the bar to the top, let it hide automatically, or drag an island to the other end.

In **Quick settings**, click the speaker to mute or unmute without losing your volume setting. When percentages are enabled, the battery shows the number inside the icon.

<p align="center"><img src="docs/images/battery-full.png" width="32%" alt="100%"><img src="docs/images/battery-medium.png" width="32%" alt="43%"><img src="docs/images/battery-low.png" width="32%" alt="12%"></p>

<details>
<summary><b>Quick settings and the volume mixer</b></summary>

<p align="center"><img src="docs/images/quick.png" width="49%" alt="Quick settings"> <img src="docs/images/mixer.png" width="49%" alt="Volume mixer"></p>

Click the arrow next to the volume slider for per-app levels. Choose the tiles you use most in **Settings → Quick settings**.
</details>

<details>
<summary><b>Arrange windows and save a layout</b></summary>

Under **Apps and windows → Smart Window Manager**, save your layout before trying Halves, Thirds, Grid or Focus. With Snap zones enabled, hold <kbd>Shift</kbd> while dragging a title bar. Release the mouse first to snap, or press <kbd>Esc</kbd> to cancel. Restore layout matches windows that are still open.
</details>

<details>
<summary><b>Keyboard shortcuts</b></summary>

Enable the shortcut groups you want in **Settings → Shortcuts** when running normally.

| Keys | Action |
| --- | --- |
| <kbd>Win</kbd> | Search apps and files, calculate or type `timer 10` |
| <kbd>Win</kbd> + <kbd>1</kbd> … <kbd>9</kbd> | Switch to a pinned app. Add Shift for a new window |
| <kbd>Alt</kbd> + <kbd>Tab</kbd> | Switch windows and type to filter |
| <kbd>Win</kbd> + <kbd>A</kbd> / <kbd>N</kbd> / <kbd>B</kbd> | Quick settings / notifications / tray icons |
| <kbd>Win</kbd> + <kbd>V</kbd> | Search clipboard history when enabled |
| <kbd>Win</kbd> + <kbd>Ctrl</kbd> + <kbd>V</kbd> | Sound output and mixer |
| <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>M</kbd> | Toggle PetCursor. Use the shortcut shown in Settings if already assigned |

</details>

## Startup and recovery

Under **General → Startup Mode**, Normal uses Windows startup apps. Fast starts at sign-in and waits for Explorer. Priority gives Smooth an above-normal priority and schedules PetCursor, Live Activities, weather and calendars after the bar appears. Selecting a mode enables automatic startup. To stop it, turn off **Start with Windows**.

Quit from **Settings → About → Quit**. If you need to bring the Windows taskbar back manually, open PowerShell in the application folder and run these commands in order.

```powershell
.\smooth.exe --quit
.\smooth.exe --restore
```

For upgrades, use a SmoothPet build. The upstream updater in About can replace the custom shell with Smooth.

### Data and privacy

Settings live in `%LOCALAPPDATA%\Smooth\config.toml` unless you set `SMOOTH_HOME`. Back up that folder before switching between Smooth and SmoothPet. The two share a data directory by default. Review clipboard history in **Privacy** and usage sources in **AI limits**. Weather, online calendars and remote feeds need network access.

<a id="build"></a>
## Build from source

Use Rust stable x64, Cargo and the Windows linker for your toolchain. From the repository root, build the shell and its companion in PowerShell.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $PWD 'target'
cargo build --release --locked --manifest-path smooth/Cargo.toml -p smooth-shell
cargo build --release --locked --manifest-path cat-cursor-main/Cargo.toml -p cat-app --features eco
Copy-Item .\target\release\cat-cursor.exe .\target\release\PetCursor.exe
.\target\release\smooth.exe --try
```

The shell lives in [smooth/](smooth/), the companion in [cat-cursor-main/](cat-cursor-main/). Their [bridge](PETCURSOR-BRIDGE.md) carries settings and interaction events. For bug reports, include your Windows version, display scaling and the steps that reproduce the issue. [Open an issue](https://github.com/BinhDang23/SmoothPet/issues).

## Credits and licences

SmoothPet is an independent project based on [fursonek/smooth](https://github.com/fursonek/smooth). The modified shell uses [GPL-3.0](LICENSE). The motion, shapes and compose crates offer MIT or Apache-2.0. PetCursor by aria uses the [MIT licence](cat-cursor-main/LICENSE). Weather data comes from [Open-Meteo](https://open-meteo.com/) under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

<p align="center"><a href="#start">Get started</a> · <a href="https://github.com/BinhDang23/SmoothPet">SmoothPet</a> · <a href="README.vi.md">Tiếng Việt</a></p>
