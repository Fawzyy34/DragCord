# DragCord on Windows x64

Run the installer for a per-user installation, or extract the entire portable ZIP and run **DragCord.exe**. The installer adds a Start menu shortcut and offers an optional desktop shortcut. Settings and saved sessions use a distinct DragCord identity. The portable copy uses its adjacent `data` directory. Windows credentials remain local. The original Yapfast and Discord(Y) installations can still run independently.

Installed copies can check for signed updates in **Settings → About**. Portable copies are updated by replacing the application files while keeping the `data` folder. Uninstall deletes program files and shortcuts and preserves saved settings.

**Settings → Messages** provides independent **Unlock Nitro Emojis** and **Unlock Nitro Stickers** switches. For an eligible locked item, the picker inserts a normal image link into your draft. Animation and display size depend on Discord’s clients. These controls are translated into EN, FR, ES, DE, IT, PT-BR, AR, RU, TR, ZH, JA and KO. In **Settings → Appearance**, French is available for settings navigation and key controls. The rest of the app uses English.

**Settings → Appearance** offers Onyx and the other DragCord palettes. **Settings → Sounds** defaults to Discord Classic. The sounds download in the background on first use and are cached locally.

See [building.md](building.md) and [enhanced-native-source.md](enhanced-native-source.md) for build dependencies and corresponding source. Run `scripts/build-dragcord-windows.ps1` in the x64 Visual Studio developer shell with the pinned WebRTC directory and `-Iscc` pointing to Inno Setup's compiler.

## Nightly builds

DragCord checks the same [GitHub releases](https://github.com/Fawzyy34/DragCord/releases)
for both channels. In About, turn on Check for updates and Include nightly builds
to opt in to nightlies.

Maintainers can run DragCord nightly packages on a tag such as
`v1.0.2-nightly.20261202.1` whose commit has the matching Cargo version.
The workflow builds the Windows packages and smoke-tests the portable program.
Download the workflow artifact, sign `SHA256SUMS.txt` offline with the DragCord
release key and the trusted comment `yapfast <tag> SHA256SUMS.txt`, then attach
all five files to a GitHub prerelease for that tag. The historical comment
format also works with clients already installed. Keep the signing key offline.
