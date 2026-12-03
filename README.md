<div align="center">
  <img src="assets/icons/app/icon.svg?rev=drake10" width="116" height="116" alt="DragCord origami drake">
  <h1>DragCord</h1>
  <p><strong>A native Discord client for Windows, built for chat, calls and Go Live.</strong></p>
  <p>
    <a href="https://github.com/Fawzyy34/DragCord/releases/latest"><img src="https://img.shields.io/github/v/release/Fawzyy34/DragCord?style=flat-square&amp;label=stable&amp;color=5865f2" alt="Latest stable release"></a>
    <a href="#get-dragcord"><img src="https://img.shields.io/badge/Windows-x64-2e5b91?style=flat-square" alt="Windows x64"></a>
    <a href="docs/architecture.md"><img src="https://img.shields.io/badge/Built_with-Rust_%2B_Iced-9d62e0?style=flat-square&amp;logo=rust" alt="Built with Rust and Iced"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-24795c?style=flat-square" alt="GPL-3.0-or-later"></a>
  </p>
  <p><strong>84.26 MiB of resident memory at idle</strong> on our Windows 11 test PC, <a href="#dragcord-vs-discord">72.9% below the official Discord client</a> in the signed-out test.</p>
  <p>
    <a href="https://github.com/Fawzyy34/DragCord/releases/download/v1.0.7/DragCord-1.0.7-windows-x64-setup.exe"><strong>Download for Windows</strong></a> ·
    <a href="https://github.com/Fawzyy34/DragCord/releases/download/v1.0.7/DragCord-1.0.7-windows-x64-portable.zip">Portable ZIP</a> ·
    <a href="#what-you-can-do">Features</a>
  </p>
  <img src="docs/screenshots/dragcord-1.0.6-onyx.png" alt="DragCord with the Onyx theme, showing a server channel and its member list">
  <br><sub>Onyx theme on Windows. The conversation uses sample data from the local preview.</sub>
</div>

## Why DragCord?

DragCord uses Rust and Iced to draw its own desktop interface. It gives you familiar access to servers, DMs and calls in a native Windows app. It also offers a portable build and controls for themes, motion and sound.

## DragCord vs Discord

| Windows 11, signed out and idle | DragCord 1.0.7 | Discord 1.0.9270 | Lower on DragCord |
| --- | ---: | ---: | ---: |
| Resident memory | **84.26 MiB** | 310.64 MiB | **72.9%** |
| Private memory | **49.59 MiB** | 161.88 MiB | **69.4%** |

Both clients ran three times with fresh profiles and their default renderers on the same PC. [Versions, settings and individual results](docs/windows-validation.md#dragcord-vs-discord).

<details>
<summary>See the memory chart</summary>

![Memory at idle for DragCord 1.0.7 and the official Discord client](docs/images/dragcord-1.0.7-vs-discord-1.0.9270.png)

</details>

### Go Live in 1.0.7

In a separate local test against DragCord 1.0.6, the worker sent a 640×360 H.265 stream configured for 60 FPS with NVENC. The preview consumed the same **120 frames in six seconds**, with **120 wake-ups instead of 360**. Outgoing CPU, GPU and memory figures were similar in this test. [Go Live test conditions and results](docs/windows-validation.md#go-live-before-and-after).

## What you can do

### Chat and find messages

Read servers, DMs and group chats. Search the conversation you have open, or switch to **All DMs** to look across private conversations. When you have permission to manage roles, you can select additions from a member’s server profile and review them before applying.

### Call, share and watch

Join a voice channel or DM call, share a window or screen with Go Live, and watch other streams. **Voice & Video** lets you select your mic and speakers, test your microphone and adjust noise suppression. [Go Live documentation](docs/discord/go-live.md).

### Set up your workspace

Pick **Onyx**, Ash, Dark, Light or a system-following palette under **Appearance**. Set a custom font or theme, adjust text size and reduced motion, and choose when GIFs and animated expressions play. **Discord Classic** is the default sound set and individual event volumes are adjustable. French is available for settings navigation and selected controls.

<details>
<summary>See the Light theme</summary>

![DragCord with the Light theme and a sample conversation](docs/screenshots/dragcord-1.0.6-light.png)

</details>

### Send external emoji and stickers

Enable external emoji and sticker links separately in **Settings → Messages**. The picker puts eligible links into your draft for review before sending.

## Get DragCord

Choose a package for Windows x64 from the [latest stable release](https://github.com/Fawzyy34/DragCord/releases/latest).

| Package | First launch | Updates |
| --- | --- | --- |
| [Installer](https://github.com/Fawzyy34/DragCord/releases/download/v1.0.7/DragCord-1.0.7-windows-x64-setup.exe) | Run setup for a Start menu entry and optional desktop shortcut. | Check **Settings → About**. Nightly builds are optional. |
| [Portable ZIP](https://github.com/Fawzyy34/DragCord/releases/download/v1.0.7/DragCord-1.0.7-windows-x64-portable.zip) | Extract the whole ZIP and run **DragCord.exe**. | Replace the application files and keep the adjacent `data` folder. |

[Windows setup guide](docs/enhanced-windows.md) · [Release notes](https://github.com/Fawzyy34/DragCord/releases) · [Verify the download](SECURITY.md#verifying-a-download)

## Security and source

Each signed stable release includes its corresponding source archive and a SHA-256 manifest with a Minisign signature.

[Verification guide](SECURITY.md#verifying-a-download) · [Recorded security checks](docs/security-checks.md) · [Private vulnerability reporting](https://github.com/Fawzyy34/DragCord/security/advisories/new)

## Build and contribute

Start with the [build guide](docs/building.md) and [architecture overview](docs/architecture.md). The [contribution guide](CONTRIBUTING.md) covers changes, local testing and pull requests.

For bug reports, include your DragCord version, Windows version, package type and the shortest steps to reproduce the issue. Redact private messages, user names and account details from screenshots or logs.

[Open an issue](https://github.com/Fawzyy34/DragCord/issues/new/choose) · [Code of conduct](CODE_OF_CONDUCT.md) · [Accessibility](ACCESSIBILITY.md)

## License

Maintained by [Fawzyy34](https://github.com/Fawzyy34). DragCord is available under [GPL-3.0-or-later](LICENSE). See the [credits and third-party notices](docs/credits.md).

DragCord is an independent project with no affiliation with Discord.
