<a id="top"></a>

<p align="center"><img src="docs/images/aurora.svg" width="100%" alt="SmoothPet · Windows 11"></p>

<p align="center">A floating taskbar for Windows 11. Keep your pets, your apps and your next meeting in sight.</p>

<p align="center"><a href="#start">Get started</a>　·　<a href="#gallery">Gallery</a>　·　<a href="#build">Build</a>　·　<a href="https://github.com/BinhDang23/SmoothPet/releases">Download App</a>　·　<a href="README.vi.md">Tiếng Việt</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/prism-dark.png">
  <img src="docs/images/prism-light.png" width="100%" alt="Prism bar with three cats, a music player, pinned apps and battery status">
</picture>

<a id="start"></a>
## Try SmoothPet

For Windows x64, check [Releases](https://github.com/BinhDang23/SmoothPet/releases) for a packaged build or [build from source](#build). If you have the portable ZIP, extract the whole folder and keep `smooth.exe` and `PetCursor.exe` together.

Quit any running copy of Smooth, then open PowerShell in the application folder and run

```powershell
.\smooth.exe --try
```

This keeps the Windows taskbar and system shortcuts active. To switch to SmoothPet, quit the trial from **Settings → About → Quit**, then open `smooth.exe` normally. Use the gear on the bar to open Settings. Right-click it to go straight to your pets.

<details>
<summary>Verify your download before opening it</summary>

From your Downloads folder in PowerShell, run the command matching your package.

~~~powershell
Get-FileHash .\SmoothPet_Setup.exe -Algorithm SHA256
Get-FileHash .\SmoothPet-V5.4.1-win64.zip -Algorithm SHA256
~~~

Compare all 64 digits with the matching entry in **SHA256SUMS.txt** from a trusted release. If the values differ, stop and download the file again. The release also includes a separate list of checksums for the three EXEs in the app folder. After updating an individual component, use its new checksum.

SHA-256 verifies file integrity. Use Microsoft Defender or another antivirus to scan for malware.

</details>

<a id="gallery"></a>

## Explore the bar

Drop a file on the pill to pick it up later, or click a pet twice to feed it. Expand a section for a closer look.

<a id="pets"></a>

<details>
<summary><b>🐾　Pet Island　·　Trio, weather and XP</b></summary>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/images/pet-snow.png">
    <img src="docs/images/party.webp" width="78%" alt="A beagle, a Samoyed and a Mandarin duck playing ball on Pet Island">
  </picture>
</p>

Open **Pet Setting → Pet Party** and choose **Solo**, **Duo** or **Trio**. Mix 22 skins with 16 backgrounds. Pick a moonlit lake in Smooth mode, switch to Pixel, or let **Pet Weather** follow the location you chose in Weather and accounts. Pet Weather is off by default for new profiles.

Click the part of the island where your pet lives. In Trio, each pet gets a third of the island.

| One click | Two | Three | Four | Five · 60 XP |
| :---: | :---: | :---: | :---: | :---: |
| Pet | Feed | Throw yarn | Dance | Double jump |

Each sequence earns the island **3 XP**. Unlock a scarf at 30 XP, a star charm and double jump at 60, and the Moon coat at 90. With **Pet Emotion** enabled, pets can move to music, warn you about a low battery and react to builds that Live Activities detects.

<p align="center"><img src="docs/images/pet-pixel.png" width="49%" alt="Pixel · Aurora"> <img src="docs/images/pet-snow.png" width="49%" alt="Smooth · Snow"></p>

For three pets, start with a length of 280 px. Right-click a pet to check hunger and happiness with speech bubbles enabled.

<p align="center"><img src="docs/images/settings-pet-en.png" width="78%" alt="Pet settings"></p>

</details>

<details>
<summary><b>🐕　PetCursor　·　Dog room, aquarium and toys</b></summary>

Turn on **PetCursor Setting → Enable PetCursor** and choose from 26 options. **Coral Reef** combines Clownfish, Blue Tang and Bannerfish. Choose one to swim alone. **Lagoon** brings together Sea Turtle, Jellyfish, Octopus, Manta Ray and Pufferfish.

### V5.4.1 · Marine gestures

| Gesture | Response |
| --- | --- |
| Left click | Each swimmer takes a bite. Golden flecks mark the catch. |
| Double left click | Hearts float above the group. |
| Right click | Coral Reef turns in a whirlpool. Lagoon sways around the octopus. |
| Hold either button | Repeat its action. Release to finish the current motion. |
| Scroll up or down | Reverse the current and send bubbles in that direction. |

Try a right click with a single swimmer. Blue Tang draws a figure eight, Clownfish loops and Bannerfish bows. The turtle retracts its flippers, the jellyfish glows, the octopus releases ink, the ray banks and the pufferfish inflates.

Select **Marine trick → Play** in the preview section to try the right-click action. For other gestures, choose an empty area first. The app under the pointer still receives clicks and scrolls. You can also drag and release one of nine toys.

Start with **Frame limit** at **60**, **Low power** off, **Idle animation** set to **Adaptive** and size at **100%**. Smaller sizes reduce the drawing cost. **Low power** caps animation at 15 FPS. Set **Pet volume** to zero to mute bubbles.

<p align="center"><img src="docs/images/marine.png" width="626" alt="Gallery of all eight marine companions in the aquarium"></p>

<p align="center"><img src="docs/images/Reef-actions.png" width="340" alt="Feeding and whirlpool animation"></p>

<p align="center"><img src="docs/images/kennel.png" width="49%" alt="Dog room with three available coat designs"> <img src="docs/images/aquarium.png" width="49%" alt="Coral Reef companions swimming together"></p>

The dog room above shows three breeds together for comparison. PetCursor hosts one companion or one school at a time. Use **Preview → Test room** to see a room for 15 seconds and adjust its size.

With **Interactive Pet World** on, an idle pet may sleep, visit the island or perch on a window. To invite it over, put Pet Island on your primary display and choose **Play together → Visit** while the pet is outside its room.

</details>

<a id="hub"></a>

<details>
<summary><b>🎛️　Pill Hub　·　Six tabs and live activities</b></summary>

Hold <kbd>Shift</kbd> and scroll over the pill to move between **Now**, **Apps**, **Tools**, **Alerts**, **Live** and **Today**. Once the Hub opens, press <kbd>1</kbd> through <kbd>6</kbd> to jump straight to a view. Scrolling over the collapsed pill changes volume.

<p align="center"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/images/hub-en.png"><img src="docs/images/tour-en.webp" width="65%" alt="Now, windows, tools, alerts, live and today"></picture></p>

<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/live-dark.png"><img src="docs/images/live-light.png" width="49%" alt="Live shows downloads, builds, extraction and installation"></picture>
  <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/today-dark.png"><img src="docs/images/today-light.png" width="49%" alt="Today shows weather, an upcoming meeting and a task"></picture>
</p>

- **Live Activities** tracks recognized downloads, builds, extractions and installs. A percentage appears when the source exposes progress. Short jobs can finish between checks.
- **Today** puts the next appointment, weather and tasks together. Tick off a task without leaving the Hub.
- **Task Star** opens a searchable list of running apps with memory usage. Save your work before using **End task**. It closes matching processes immediately.

</details>

<details>
<summary><b>🌤️　Home, weather and search</b></summary>

<p align="center"><img src="docs/images/home-en.png" width="36%" alt="Home"> <img src="docs/images/weather-en.png" width="58%" alt="Forecast"></p>

Open Search and type `timer 10` to start a ten-minute timer.

<p align="center"><img src="docs/images/search-en.png" width="82%" alt="Search"></p>

</details>

<details>
<summary><b>🎨　Prism, quick settings and audio</b></summary>

Try **Bar → Glass & colour → Prism** with opacity at 72 and highlights at 85. Under **Dynamic Themes**, the bar can follow your wallpaper, the time of day or the active app. Move the bar to the top, let it hide automatically, or drag an island to the other end.

In **Quick settings**, click the speaker to mute or unmute without losing your volume setting. When percentages are enabled, the battery shows the number inside the icon.

<p align="center"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/images/battery-medium.png"><img src="docs/images/charge.webp" width="50%" alt="Battery at 100%, 43% and 12%"></picture></p>

Click the arrow next to the volume slider for per-app levels. Choose the tiles you use most in **Settings → Quick settings**.

<p align="center"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/images/quick-en.png"><img src="docs/images/audio-en.webp" width="55%" alt="Quick settings and volume mixer"></picture></p>

[Quick settings](docs/images/quick-en.png) · [Mixer](docs/images/mixer-en.png)

</details>

<a id="limits"></a>

<details>
<summary><b>📊　AI limits　·　Four display styles</b></summary>

Open **Settings → AI limits → Display style**. Choose an available source such as Codex, Claude Code or T3 Code, or point SmoothPet at a JSON file or HTTPS feed. Each account shows its own reset times. The examples below use demo data.

**On the bar → Only rings** shows one pair per account. The outer ring shows remaining daily capacity or a shorter session if daily data is unavailable. The inner ring shows the week. White means full, yellow half, red 12% or less. Hover for values.

| Dual rings | Battery cells |
| :---: | :---: |
| ![Session and week](docs/images/limits-rings.png) | ![Twenty cells per limit](docs/images/limits-cells.png) |
| **Liquid glass** | **Watch cat** |
| ![Liquid levels](docs/images/limits-glass.png) | ![Cat following session allowance](docs/images/limits-cat.png) |

The cat follows the **first limit** for each account. It runs above 50% remaining, slows down as you use more, and sleeps at 10% or less.

</details>

<details>
<summary><b>⌨️　Window layouts and shortcuts</b></summary>

<p align="center"><img src="docs/images/switcher-en.png" width="94%" alt="Window switcher"></p>

Under **Apps and windows → Smart Window Manager**, save your layout before trying Halves, Thirds, Grid or Focus. With Snap zones enabled, hold <kbd>Shift</kbd> while dragging a title bar. Release the mouse first to snap, or press <kbd>Esc</kbd> to cancel. Restore layout matches windows that are still open.

Enable the shortcut groups you want in **Settings → Shortcuts** when running normally.

| Keys | Action |
| --- | --- |
| <kbd>Win</kbd> | Search apps and files, calculate or type `timer 10` |
| <kbd>Win</kbd> + <kbd>1</kbd> … <kbd>9</kbd> | Switch to a pinned app. Add Shift for a new window |
| <kbd>Alt</kbd> + <kbd>Tab</kbd> | Settings → Shortcuts → Windows, All tabs or Apps. Hold Alt while accessible tabs load and type to filter. Apps without exposed tabs stay grouped by window. |
| <kbd>Win</kbd> + <kbd>A</kbd> / <kbd>N</kbd> / <kbd>B</kbd> | Quick settings / notifications / tray icons |
| <kbd>Win</kbd> + <kbd>V</kbd> | Search clipboard history when enabled |
| <kbd>Win</kbd> + <kbd>Ctrl</kbd> + <kbd>V</kbd> | Sound output and mixer |
| <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>M</kbd> | Toggle PetCursor. Use the shortcut shown in Settings if already assigned |

</details>

<details>
<summary><b>⚙️　Startup, recovery and privacy</b></summary>

Under **General → Startup Mode**, Normal uses Windows startup apps. Fast starts at sign-in and waits for Explorer. Priority gives Smooth an above-normal priority and schedules PetCursor, Live Activities, weather and calendars after the bar appears. Selecting a mode enables automatic startup. To stop it, turn off **Start with Windows**.

Quit from **Settings → About → Quit**. If you need to bring the Windows taskbar back manually, open PowerShell in the application folder and run these commands in order.

```powershell
.\smooth.exe --quit
.\smooth.exe --restore
```

About checks SmoothPet Releases for `SmoothPet_Setup.exe`. Back up your settings and save work before confirming installation.

### Data and privacy

Settings live in `%LOCALAPPDATA%\Smooth\config.toml` unless you set `SMOOTH_HOME`. Back up that folder before switching between Smooth and SmoothPet. The two share a data directory by default. Review clipboard history in **Privacy** and usage sources in **AI limits**. Weather, online calendars and remote feeds need network access.

</details>

<a id="build"></a>

<details>
<summary><b>🛠️　Build from source</b></summary>

Use Rust stable x64, Cargo and the Windows linker for your toolchain. From the repository root, build the shell and its companion in PowerShell.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $PWD 'target'
cargo build --release --locked --manifest-path smooth/Cargo.toml -p smooth-shell
cargo build --release --locked --manifest-path cat-cursor-main/Cargo.toml -p cat-app --features eco
Copy-Item .\target\release\cat-cursor.exe .\target\release\PetCursor.exe
.\target\release\smooth.exe --try
```

The shell lives in [smooth/](smooth/), the companion in [cat-cursor-main/](cat-cursor-main/). Their [bridge](PETCURSOR-BRIDGE.md) carries settings and interaction events. For bug reports, include your Windows version, display scaling and the steps that reproduce the issue. [Open an issue](https://github.com/BinhDang23/SmoothPet/issues).

</details>

<details>
<summary><b>📜　Credits and licences</b></summary>

SmoothPet is an independent project based on [fursonek/smooth](https://github.com/fursonek/smooth). The modified shell uses [GPL-3.0](LICENSE). The motion, shapes and compose crates offer MIT or Apache-2.0. PetCursor by aria uses the [MIT licence](cat-cursor-main/LICENSE). Weather data comes from [Open-Meteo](https://open-meteo.com/) under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

</details>

<p align="center"><a href="#top">↑ Back to top</a>　·　<a href="https://github.com/BinhDang23/SmoothPet/issues">Report an issue</a></p>
