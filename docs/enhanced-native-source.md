# Native source and notices

DragCord incorporates and modifies [Yapfast 0.5.0](https://github.com/yapfast/yapfast/tree/v0.5.0). The project is distributed under [GPL-3.0-or-later](../LICENSE). The release notes record the DragCord changes, and dependency notices accompany the Windows packages.

The archive named in `SOURCE.txt` contains the tracked DragCord code,
the Rust lockfile, the WebRTC wrappers, the vendored C source and build scripts.
The Git revision and SHA-256 in `BUILD.json` identify the corresponding snapshot.
Cargo registry packages can be obtained by name, version and checksum from Cargo.lock.
`THIRD-PARTY.json` maps linked and build-time packages to their notices.
For registry archives that omit a license file, the package includes upstream
license files at the package’s source revision or the published SPDX terms.

The native Windows build links LiveKit’s
[webrtc-win-x64-release.zip](https://github.com/livekit/rust-sdks/releases/tag/webrtc-51ef663).
Archive SHA-256:
`0a56a5c91b3b7b4222082b8a09388d16a802cde22d67295beb24c55700755b30`.
The corresponding extracted static library is verified before building.
LiveKit’s aggregate license accompanies the portable ZIP as
`licenses/libwebrtc-LICENSE.md`.

LiveKit’s [tagged build script](https://github.com/livekit/rust-sdks/blob/webrtc-51ef663/webrtc-sys/libwebrtc/build_windows.cmd)
and [source manifest](https://github.com/livekit/rust-sdks/blob/webrtc-51ef663/webrtc-sys/libwebrtc/.gclient)
specify its Windows build, including the patches and WebRTC’s `m144_release`
branch. The archive also contains the native build arguments and headers.
The statically linked Chromium FFmpeg identifies itself as
`N-123075-g71b8313894` and its headers declare LGPL 2.1 or later.
Yapfast's other FFmpeg is in `vendor/ffmpeg-src` in the source archive.

The prebuilt archive is pinned by hash. The full resolved
WebRTC/Chromium source revisions and rebuild of that upstream prebuilt
library have not been independently verified for this delivery. To use a
locally rebuilt WebRTC library in a development executable, set
`LK_CUSTOM_WEBRTC` to its extracted build directory and run Cargo as shown
in `docs/enhanced-windows.md`. The release packaging script uses the pinned
upstream binary.
