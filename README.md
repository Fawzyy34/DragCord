<div align="center">
  <img src="assets/icons/app/icon.svg" width="112" height="112" alt="DragCord folded emblem">
  <h1>DragCord</h1>
  <p>A lightweight, native Discord client for Windows.<br>Built with Rust and Iced for chat, voice and Go Live.</p>
  <p>
    <a href="https://github.com/Fawzyy34/DragCord/releases/latest"><img src="https://img.shields.io/github/v/release/Fawzyy34/DragCord?style=flat-square&amp;label=release&amp;color=5865f2" alt="Latest release"></a>
    <a href="docs/enhanced-windows.md"><img src="https://img.shields.io/badge/Windows-x64-2e5b91?style=flat-square" alt="Windows x64"></a>
    <a href="docs/architecture.md"><img src="https://img.shields.io/badge/Rust-%2B%20Iced-9d62e0?style=flat-square&amp;logo=rust" alt="Built with Rust and Iced"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-24795c?style=flat-square" alt="GPL-3.0-or-later"></a>
  </p>
  <p><a href="https://github.com/Fawzyy34/DragCord/releases/latest"><strong>Download DragCord</strong></a> · <a href="docs/enhanced-windows.md">Windows guide</a> · <a href="docs/windows-validation.md">Benchmarks</a></p>
</div>

![DragCord in Onyx on Windows, showing local sample chat](docs/screenshots/dragcord-onyx.png)

*Windows preview from the published v1.0.0 build.*

<details>
<summary>See the Light theme</summary>

![DragCord in Light on Windows, showing local sample chat](docs/screenshots/dragcord-light.png)

</details>

## Choose your Windows download

| Package | Use it when |
| --- | --- |
| [Installer](https://github.com/Fawzyy34/DragCord/releases/download/v1.0.5/DragCord-1.0.5-windows-x64-setup.exe) | You want a Start menu entry, an optional desktop shortcut and signed in-app updates. |
| [Portable ZIP](https://github.com/Fawzyy34/DragCord/releases/download/v1.0.5/DragCord-1.0.5-windows-x64-portable.zip) | You want to extract and run it from a folder, with settings in an adjacent `data` directory. |

[SHA-256 checksums](https://github.com/Fawzyy34/DragCord/releases/latest/download/SHA256SUMS.txt) · [Signature](https://github.com/Fawzyy34/DragCord/releases/latest/download/SHA256SUMS.txt.minisig) · [Release notes](https://github.com/Fawzyy34/DragCord/releases/latest)

[Verify a download](SECURITY.md#verifying-a-download) · [Security checks](docs/security-checks.md) · [Accessibility](ACCESSIBILITY.md)

## Windows memory benchmark

![Idle memory in the Windows preview. DragCord 1.0.5: 40.89 MiB working set and 14.38 MiB private memory. Yapfast 0.5.0: 40.29 MiB working set and 14.44 MiB private memory.](docs/images/idle-memory-windows.png)

The benchmark uses local previews with the software renderer and fresh profiles on the same PC. See the [numeric results and test method](docs/windows-validation.md#dragcord-105-vs-yapfast-050).

## What you can do

- **Talk and share.** Use voice channels, share your screen with Go Live and watch streams in the native client.
- **Manage server roles.** Add roles from a member’s server profile and review your selection before applying it.
- **Make it yours.** Choose Onyx, Ash, Dark, Light or system-following colors. Install themes or select Discord Classic sounds, downloaded on demand.
- **Share external expressions.** Turn on emoji and sticker image links independently in **Settings → Messages**. Review the link in your draft before sending. Discord clients determine how links render.

## Build and contribute

See the [contribution guide](CONTRIBUTING.md) and [architecture](docs/architecture.md). If something breaks, [open an issue](https://github.com/Fawzyy34/DragCord/issues/new/choose) with your version and steps to reproduce it. A star helps other people discover DragCord.

DragCord is maintained by [Fawzyy34](https://github.com/Fawzyy34). It builds on the work of [Yapfast and its contributors](https://github.com/yapfast/yapfast). The original source history is available through the [v1.0.0 tag](https://github.com/Fawzyy34/DragCord/tree/v1.0.0). It is not affiliated with Discord. Source is available under [GPL-3.0-or-later](LICENSE), with third-party notices shipped in the Windows packages.
