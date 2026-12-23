<p align="center">
  <img src="website/blue-arctic-fox-mascot.png" width="180" alt="Youby Client blue arctic fox mascot">
</p>

<h1 align="center">Youby Client</h1>
<p align="center">A small, quick Minecraft launcher. Open it, press Enter, play.</p>

## Contents
- [Features](#features)
- [Screenshots](#screenshots)
- [Download](#download)
- [Quick start](#quick-start)
- [Build from source](#build-from-source)
- [Website](#website)
- [Project structure](#project-structure)
- [Troubleshooting](#troubleshooting)
- [Contributing](#contributing)
- [Legal](#legal)

## Features
- **One small file.** No installer, no Python.
- **Automatic Java.** Downloads the Java runtime each version needs, straight from Mojang, with checksum verification.
- **Automatic memory.** Half of your RAM, between 2 and 6 GB, or set your own.
- **Mod loaders.** Fabric, Forge (1.13+), and local installers such as OptiFine.
- **Windows and Linux.**

> **Status: early access.** Game download and launch still need wider testing on real machines.

## Screenshots
<table>
  <tr>
    <td align="center">
      <strong>Welcome</strong><br>
      <img src="website/screen-welcome.png" width="460" alt="Youby Client welcome screen">
    </td>
    <td align="center">
      <strong>Main menu</strong><br>
      <img src="website/screen-menu.png" width="460" alt="Youby Client main menu">
    </td>
  </tr>
  <tr>
    <td align="center">
      <strong>Version selection</strong><br>
      <img src="website/screen-versions.png" width="460" alt="Youby Client version selection screen">
    </td>
    <td align="center">
      <strong>Mod loaders</strong><br>
      <img src="website/screen-mods.png" width="460" alt="Youby Client mod loaders screen">
    </td>
  </tr>
</table>

## Download
**[Download for Windows](https://github.com/iTsTimeCoder/YoubyClient/releases/download/windows/YoubyClient.exe)** · **[Download for Linux](https://github.com/iTsTimeCoder/YoubyClient/releases/download/Linux/YoubyClient-linux)**

| System | File | Requirement |
|---|---|---|
| Windows 10/11 (64-bit) | `YoubyClient.exe` | None |
| Linux (x86_64) | `YoubyClient-linux` | glibc 2.28 or newer |

The Windows build isn’t code-signed, so SmartScreen may ask you to confirm (**More info → Run anyway**).

## Quick start
**Windows:** open `YoubyClient.exe`.

**Linux:**
```bash
chmod +x YoubyClient-linux
./YoubyClient-linux
```
Type your name, then press **Enter** to play. The first launch downloads the game and can take several minutes.

| Key | Action |
|---|---|
| Enter | Play |
| 1 | Change name |
| 2 | Change version |
| 3 | Memory |
| 4 | Add mods |
| 5 | Exit |

Data is stored in `%APPDATA%\.youbyclient` (Windows) or `~/.youbyclient` (Linux). Game logs are in `logs/game_output.log`.

## Build from source
Requires [Rust](https://rustup.rs) (stable, edition 2024). On Windows also install the Visual Studio C++ Build Tools. On Linux install `build-essential`.

```bash
cd source
cargo build --release
```
The binary is created in `source/target/release/`. On Windows you can run `build.bat` instead.

## Website
`index.html` in the repository root is a static page with no build step.

1. Push the repository to GitHub.
2. In Vercel choose **Add New → Project** and import it.
3. Set the framework preset to **Other** and deploy.

The download buttons point to the `windows` and `Linux` releases. Keep those tag and file names, or update the links in `index.html`.

## Project structure
```
index.html          Landing page
website/            Mascot images
robots.txt          Search engine rules
source/
  src/main.rs       Menus
  src/game.rs       Install and launch
  src/java.rs       Java runtime download
  src/loaders.rs    Fabric, Forge, local installers
  src/config.rs     Settings and paths
  src/ui.rs         Terminal helpers
```

## Troubleshooting
- **Download fails:** check your connection and press Enter again. Finished files are not downloaded twice.
- **Game closes at startup:** read the message in the window or `logs/game_output.log`.
- **Forge fails on old versions:** only 1.13 and newer are supported.

## Contributing
Open an issue describing the bug or idea before sending a pull request. Include your system, Minecraft version and the full error message.

## Legal
You need to own Minecraft to use it. The launcher currently signs in with an offline profile only and does not verify ownership; Microsoft sign-in is not yet implemented.

Youby Client is not an official Minecraft product. It is not approved by or associated with Mojang or Microsoft.

Youby Client is licensed under the [MIT License](LICENSE).

© 2026 iTsTimeCoder. All rights reserved.
