# DragCord on Windows x64

Run the installer for a per-user installation, or extract the entire portable ZIP and run **DragCord.exe**. The installer adds a Start menu shortcut and offers an optional desktop shortcut. Settings and saved sessions use a distinct DragCord identity. The portable copy uses its adjacent `data` directory. Windows credentials remain local. The original Yapfast and Discord(Y) installations can still run independently.

Installed copies can check for signed updates in **Settings → About**. Portable copies are updated by replacing the application files while keeping the `data` folder. Uninstall deletes program files and shortcuts and preserves saved settings.

**Settings → Messages** provides independent **Unlock Nitro Emojis** and **Unlock Nitro Stickers** switches. For an eligible locked item, the picker inserts a normal image link into your draft. Animation and display size depend on Discord’s clients. These controls are translated into EN, FR, ES, DE, IT, PT-BR, AR, RU, TR, ZH, JA and KO. The rest of the interface uses upstream’s English strings.

**Settings → Appearance** offers Onyx and the other DragCord palettes. **Settings → Sounds** offers Discord Classic. Audio is fetched only after choosing the preset.

See [building.md](building.md) and [enhanced-native-source.md](enhanced-native-source.md) for build dependencies and corresponding source. Run `scripts/build-dragcord-windows.ps1` in the x64 Visual Studio developer shell with the pinned WebRTC directory and `-Iscc` pointing to Inno Setup's compiler.
