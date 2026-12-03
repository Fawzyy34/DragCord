<div align="center">
  <img src="assets/icons/app/icon.svg?rev=drake10" width="116" height="116" alt="DragCord origami emblem">
  <h1>DragCord</h1>
  <p><strong>A native Discord client for Windows</strong><br>Chat, talk and share your screen in a desktop app built with Rust and Iced.</p>
  <p>
    <a href="https://github.com/Fawzyy34/DragCord/releases/latest"><img src="https://img.shields.io/github/v/release/Fawzyy34/DragCord?style=flat-square&amp;label=stable&amp;color=5865f2" alt="Latest stable release"></a>
    <a href="docs/enhanced-windows.md"><img src="https://img.shields.io/badge/Windows-x64-2e5b91?style=flat-square" alt="Windows x64"></a>
    <a href="docs/architecture.md"><img src="https://img.shields.io/badge/Built_with-Rust_%2B_Iced-9d62e0?style=flat-square&amp;logo=rust" alt="Built with Rust and Iced"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-24795c?style=flat-square" alt="GPL-3.0-or-later"></a>
  </p>
  <p><a href="https://github.com/Fawzyy34/DragCord/releases/latest"><strong>Download</strong></a> · <a href="#what-you-can-do">Features</a> · <a href="#dragcord-vs-discord">Benchmark</a> · <a href="#build-and-contribute">Contribute</a></p>
</div>

![DragCord on Windows with the Onyx theme and a sample conversation](docs/screenshots/dragcord-1.0.6-onyx.png)

<details>
<summary>See the Light theme</summary>

![DragCord on Windows with the Light theme and a sample conversation](docs/screenshots/dragcord-1.0.6-light.png)

</details>

## Get DragCord

Choose a Windows x64 package from the [latest stable release](https://github.com/Fawzyy34/DragCord/releases/latest).

| Package | First launch | Updates |
| --- | --- | --- |
| [Installer](https://github.com/Fawzyy34/DragCord/releases/download/v1.0.7/DragCord-1.0.7-windows-x64-setup.exe) | Run the setup file. It adds a Start menu entry and offers a desktop shortcut. | Check for updates in **Settings → About**. |
| [Portable ZIP](https://github.com/Fawzyy34/DragCord/releases/download/v1.0.7/DragCord-1.0.7-windows-x64-portable.zip) | Extract the whole ZIP and run **DragCord.exe**. Settings are saved in the adjacent `data` folder. | Replace the application files and keep the `data` folder. |

[Windows setup guide](docs/enhanced-windows.md) · [Verify the download](SECURITY.md#verifying-a-download) · [Release notes](https://github.com/Fawzyy34/DragCord/releases)

## What you can do

| Area | Features |
| --- | --- |
| **Chat** | Open servers, direct messages and group chats. Search the current conversation or switch to **All DMs** to search across private conversations. |
| **Voice and Go Live** | Join voice channels, share a window or screen, and watch streams. Choose your mic, speakers and noise reduction in **Voice & Video**. |
| **Server moderation** | Add roles from a member’s server profile. Review the selected roles before applying them. |
| **Appearance** | Choose Onyx, Ash, Dark, Light or a system-following palette. Set a custom font or theme and control GIF, emoji and sticker playback. |
| **Sounds** | Use Discord Classic by default, select another sound set, or adjust the volume of individual events. |
| **Emoji and stickers** | Enable external emoji and sticker links separately in **Settings → Messages**. The picker places eligible links in your draft so you can review them before sending. |
| **Accessibility and language** | Adjust text size, scrolling speed and reduced motion. French is available for settings navigation and selected controls. |

### A few settings worth knowing

- **Appearance** groups theme selection, window appearance and font controls. **Onyx** uses a near-black palette.
- **Voice & Video** includes a microphone test so you can listen to your input after the selected noise processing.
- **Accessibility** lets you choose when animations play, including only while DragCord is focused.
- **About** shows the installed version and offers an optional nightly update channel.

## DragCord vs Discord

![Signed-out Windows memory. DragCord uses 84.26 MiB in working sets and 49.59 MiB in private memory. Discord uses 310.64 and 161.88 MiB, respectively.](docs/images/dragcord-1.0.7-vs-discord-1.0.9270.png)

In three signed-out runs on the same Windows 11 PC, DragCord 1.0.7 used **72.9% less resident memory** and **69.4% less private memory** than Discord 1.0.9270. [Versions, settings and individual results](docs/windows-validation.md#dragcord-vs-discord).

### Go Live in 1.0.7

On the same PC, Go Live sent a local 640×360 H.265 stream at 60 FPS with NVENC. The preview reader consumed 120 frames in six seconds, with **360 → 120 preview wake-ups** compared with 1.0.6. [CPU, GPU, memory and test conditions](docs/windows-validation.md#go-live-before-and-after).

## Security and source

DragCord is an independent open-source client. Each signed stable release includes a corresponding source archive, a SHA-256 manifest and a Minisign signature for that manifest. Use these files to verify a download before opening it.

[Download verification](SECURITY.md#verifying-a-download) · [Recorded security checks](docs/security-checks.md) · [Report a vulnerability privately](https://github.com/Fawzyy34/DragCord/security/advisories/new)

## Build and contribute

1. Read the [Windows build guide](docs/building.md) for toolchain and native media requirements.
2. Browse the [architecture overview](docs/architecture.md) to find the UI, backend and test entry points.
3. Follow the [contribution guide](CONTRIBUTING.md) to propose a fix, theme or documentation change.

For a bug report, include your DragCord version, Windows version, whether you used the installer or ZIP, and the shortest steps to reproduce it. Use sample data or redact account names, server names and private messages before sharing screenshots or logs. If DragCord is useful to you, a star helps others find it.

[Open an issue](https://github.com/Fawzyy34/DragCord/issues/new/choose) · [Code of conduct](CODE_OF_CONDUCT.md) · [Accessibility](ACCESSIBILITY.md)

## License

DragCord is maintained by [Fawzyy34](https://github.com/Fawzyy34) under [GPL-3.0-or-later](LICENSE). See the [credits and third-party notices](docs/credits.md). DragCord is an independent project with no affiliation with Discord.
