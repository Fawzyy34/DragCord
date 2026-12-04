<div align="center">
  <img src="assets/icons/app/icon.svg?rev=drake10" width="116" height="116" alt="DragCord origami drake">
  <h1>DragCord</h1>
  <p><strong>DragCord is a free, open-source Discord client for Windows with text chat, voice calls and Go Live screen sharing.</strong></p>
  <p>
    <a href="https://github.com/Fawzyy34/DragCord/releases/latest"><img src="https://img.shields.io/github/v/release/Fawzyy34/DragCord?style=flat-square&amp;label=stable&amp;color=5865f2" alt="Latest stable release"></a>
    <a href="#get-dragcord"><img src="https://img.shields.io/badge/Windows-x64-2e5b91?style=flat-square" alt="Windows x64"></a>
    <a href="docs/architecture.md"><img src="https://img.shields.io/badge/Built_with-Rust_%2B_Iced-9d62e0?style=flat-square&amp;logo=rust" alt="Built with Rust and Iced"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-24795c?style=flat-square" alt="GPL-3.0-or-later"></a>
  </p>
  <p><strong>84.26 MiB of resident memory at idle</strong> on our Windows 11 test PC, <a href="#dragcord-vs-discord">72.9% below the official Discord client</a> in the signed-out test.</p>
  <p>
    <a href="https://github.com/Fawzyy34/DragCord/releases/download/v1.0.11/DragCord-1.0.11-windows-x64-setup.exe"><strong>Download for Windows</strong></a> ·
    <a href="https://github.com/Fawzyy34/DragCord/releases/download/v1.0.11/DragCord-1.0.11-windows-x64-portable.zip">Portable ZIP</a> ·
    <a href="#what-you-can-do">Features</a> ·
    <a href="https://fawzyy34.github.io/DragCord/">Project website</a>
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

### Performance in DragCord 1.0.10

In a comparison with DragCord 1.0.9 on Windows, the GPU renderer used
**about 10 MiB less dedicated GPU memory** at idle. The software renderer
also spent less time comparing frames while scrolling. The Go Live worker
sustained 60 FPS in the local H.265 test. [Measurements and limitations](docs/windows-validation.md#december-4-performance-build-vs-109).

## What you can do

### Keep conversations in reach

- **Servers and private chats.** Browse text and voice channels, check the member list, open direct and group messages, and handle incoming message requests.
- **Favorites.** Open your saved categories and conversations from the star in the server rail. Add or remove a conversation from its context menu. Favorites follow the Discord account. [Favorites guide](docs/discord/favorites.md).
- **Search and jump.** Search the current conversation, use server search with filters, or switch to **All DMs** to look across private conversations. Open a result to jump back into its conversation.
- **Inbox and pins.** Catch up on unread channels and recent mentions in the inbox, or open a channel’s pinned messages directly.

### Write, share and browse

Reply, edit, react to, pin or forward a message. The composer supports formatting, spoilers, attachments and custom expressions. Play voice messages in the timeline and browse GIFs from the picker. You can also use supported bot buttons, menus, forms and slash commands. [Message and app interactions](docs/discord/messages.md).

Start a thread from a message or browse a channel’s existing threads. Forum channels show posts with their tags and previews so you can pick a discussion before opening it. Create or vote in polls from the chat interface. [Threads and forums](docs/discord/servers.md#threads).

### Stay in voice while you browse

Join a server voice channel or a DM call, then switch to another conversation while the call stays active. Pick your microphone and speakers, use push-to-talk or voice activity, and adjust individual participants’ volume. You can also use the camera or play soundboard sounds where available.

**Settings → Voice & Video** includes a microphone test and a choice of DeepFilterNet or RNNoise for noise suppression. **Settings → Keybinds** lets you configure actions such as push-to-talk, mute and deafen. [Voice and microphone guide](docs/discord/voice.md#microphone) · [Keybinds](docs/keybinds.md).

### Share your screen with Go Live

1. Join a voice channel or DM call.
2. Open **Share** and choose a display, window or camera. Set the available stream quality and audio options in the share dialog.
3. Use **Share** again to switch sources while live, or stop from the voice panel.

Open another person’s live tile to watch their stream. Shift-click lets you add a stream beside one you are already watching. DragCord uses hardware encoding where a compatible encoder is available, with H.264 software encoding as a fallback. Exact codecs and media behavior depend on hardware and viewers. [Go Live guide](docs/discord/go-live.md) · [Windows capture details](docs/windows-beta.md#go-live-on-windows).

### Help run a server

With the right permissions, you can manage channels and categories, change member nicknames, assign roles, or move someone between voice channels. The same permission checks apply when you drag someone onto another voice channel or use **Move to**.

To add roles from a server profile, open the member’s profile in that server, choose **Add roles**, check the roles you want and confirm the selection. Where Discord requires it, joining through an invite can continue in your browser. [Server permissions, invites and moderation](docs/discord/servers.md).

### Make the interface yours

- **Appearance** includes Onyx, Ash, Dark, Light and a system-following option, as well as custom fonts and window appearance controls.
- **Themes** lets you load themes and change their colors. **Accessibility** controls chat text size, scroll speed and reduced motion. You can also let animated media play only while DragCord is focused.
- **Sounds** starts with Discord Classic. Choose a different set or adjust individual sound volumes. The Classic assets download when needed and are cached locally.
- **Language** settings offer French for settings navigation and selected controls. Some screens remain in English. [Themes](docs/themes.md) · [Accessibility](ACCESSIBILITY.md).

<details>
<summary>See the Light theme</summary>

![DragCord with the Light theme and a sample conversation](docs/screenshots/dragcord-1.0.6-light.png)

</details>

### Use external emoji and sticker links

Under **Settings → Messages**, enable **Unlock Nitro Emojis** or **Unlock Nitro Stickers** independently. When an eligible item cannot be sent natively, the picker can insert an image link into your draft. You can remove the link or turn the setting off at any time. Animation and display size depend on the receiving client.

### Shortcuts to try

| Action | Default shortcut |
| --- | --- |
| Open the shortcut list | `Ctrl+/` |
| Open pins or inbox | `Ctrl+P` or `Ctrl+I` |
| Toggle mute or deafen | `Ctrl+Shift+M` or `Ctrl+Shift+D` |
| Go to the current call | `Ctrl+Alt+Shift+V` |
| Attach a file | `Ctrl+Shift+U` |

Some shortcuts are available only in the relevant view. [All shortcuts and global keybinds](docs/keybinds.md).

## Get DragCord

Choose a package for Windows x64 from the [latest stable release](https://github.com/Fawzyy34/DragCord/releases/latest).

| Package | First launch | Updates |
| --- | --- | --- |
| [Installer](https://github.com/Fawzyy34/DragCord/releases/download/v1.0.11/DragCord-1.0.11-windows-x64-setup.exe) | Run setup for a Start menu entry and optional desktop shortcut. | Check **Settings → About**. Nightly builds are optional. |
| [Portable ZIP](https://github.com/Fawzyy34/DragCord/releases/download/v1.0.11/DragCord-1.0.11-windows-x64-portable.zip) | Extract the whole ZIP and run **DragCord.exe**. | Enable automatic updates in **Settings → About**, or replace the application files and keep the adjacent `data` folder. |

[Windows setup guide](docs/enhanced-windows.md) · [Release notes](https://github.com/Fawzyy34/DragCord/releases) · [Verify the download](SECURITY.md#verifying-a-download)

### Try it without signing in

After extracting the portable ZIP, open PowerShell in its folder and run:

```powershell
.\DragCord.exe --preview
```

The preview opens sample conversations so you can browse the interface, switch themes and try the composer locally.

### Keep your settings when updating

The installer uses a per-user installation. Uninstalling it removes program files and shortcuts and preserves saved settings. For the portable edition, keep the adjacent `data` folder when you replace the app files. Nightly builds are opt-in under **Settings → About**. [Windows setup and update details](docs/enhanced-windows.md).

### What the benchmark covers

The memory table compares both clients at idle on fresh, signed-out profiles. The separate Go Live test uses a local test server, a fixed encoder and synthetic input. Real calls, signed-in accounts, other GPUs and gaming workloads can behave differently. [All measured scenarios](docs/windows-validation.md).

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
