# DragCord on Windows x64

Run the installer for a per-user installation, or extract the entire portable ZIP and run **DragCord.exe**. The installer adds a Start menu shortcut and offers an optional desktop shortcut. Settings and saved sessions use a distinct DragCord identity. The portable copy uses its adjacent `data` directory. Windows credentials remain local. Existing client installations can still run independently.

Installed copies can check for signed updates in **Settings → About**. Portable copies are updated by replacing the application files while keeping the `data` folder. Uninstall deletes program files and shortcuts and preserves saved settings.

**Settings → Messages** has separate switches for external emojis and stickers. Eligible items show without a lock and appear in a removable tray under the draft. They go out as image links. Discord's receiving client controls their animation and size. An external Lottie sticker still needs native sending.

**Settings → Appearance** offers English and French. New profiles use French in the Windows regions France, Belgium and Switzerland, and English elsewhere. Your choice is saved.

**Settings → About** can download a verified update automatically. On Windows, the installer and portable ZIP apply it when you quit or restart DragCord. A portable update keeps its adjacent `data` folder.

**Settings → Appearance** offers Onyx and the other DragCord palettes. **Settings → Sounds** defaults to Discord Classic. The sounds download in the background on first use and are cached locally.

See [building.md](building.md) and [enhanced-native-source.md](enhanced-native-source.md) for build dependencies and corresponding source. Run `scripts/build-dragcord-windows.ps1` in the x64 Visual Studio developer shell with the pinned WebRTC directory and `-Iscc` pointing to Inno Setup's compiler.

## Nightly builds

DragCord checks the same [GitHub releases](https://github.com/Fawzyy34/DragCord/releases)
for both channels. In About, turn on Check for updates and Include nightly builds
to opt in to nightlies.

Maintainers can run DragCord nightly packages on a tag such as
`v1.0.3-nightly.20261202.1` whose commit has the matching Cargo version.
The workflow builds the Windows packages and smoke-tests the portable program.
Download the workflow artifact, sign `SHA256SUMS.txt` offline with the DragCord
release key and the trusted comment `yapfast <tag> SHA256SUMS.txt`, then attach
all five files to a GitHub prerelease for that tag. The historical comment
format also works with clients already installed. Keep the signing key offline.
