# DragCord 1.0.11

- Fix trails left by emoji and italic text when scrolling chat with software rendering.
- Additional packaging cleanup: remove the redundant low-memory launcher from Windows packages.

# DragCord 1.0.10

- Compare changed areas once per frame on the Windows software renderer.
- Load GPU mesh resources when geometry first uses them.
- Convert decoded pictures in their existing pixel buffers.
- Reuse smaller buffers for Go Live interframes after a large keyframe.

# DragCord 1.0.9

- All DMs now sends search results to their actual private conversation so Jump opens the right message.

# DragCord 1.0.8

- Preview external emojis and stickers in the composer before sending. Eligible picker items show without locks when their setting is enabled.
- Continue typing in the open conversation during a temporary Discord outage and retry the gateway connection sooner.
- Reopen the last channel, conversation or main page for each account.
- Apply scroll position before recalculating chat row heights to prevent jumps during downward scrolling.
- New Windows profiles use the Void theme and the new settings preset. Settings open in French for the France, Belgium and Switzerland regions.
- Automatically download and verify Windows updates, then install them on quit or restart. The installer and portable ZIP both support this.

# DragCord 1.0.7

- Coalesce preview wake-ups while keeping the newest frame available.
- Release Go Live decoder and scaling buffers while a watched stream is hidden and resting.
- Let the H.264 and HEVC decoders retain input packets by reference and use libyuv for hardware encoder frame preparation.

# DragCord 1.0.5

- A Discord voice channel can replace one that is still joining. Moving within a server sends a single voice-state update, and another move can interrupt an earlier media handshake.
- Server profiles have an Add roles button when roles can be granted. A confirmation applies only selected additions and the profile shows which requests succeeded.
- Go Live reuses its resize buffers and takes a fresh frame after a stall. Video outside the viewport skips drawing, and unencrypted video frames are borrowed for packetization.
- The voice mixer copies a single full-size voice at unity gain directly, clears silent blocks in place and reuses the speaking-indicator buffer. Noise suppression and the audio pipeline's frame sizes and timing are preserved.

# DragCord 1.0.4

- The Discord gateway resumes through its original address when the preferred address is unavailable. Delayed heartbeats no longer try to catch up in bursts.
- Jump opens existing private conversations missing from the sidebar and ignores repeated clicks during loading.
- All DMs shows results using cached media previews without downloading new previews first.
- Go Live encodes outgoing frames before the local preview. Voice-status updates avoid cloning unchanged lists, and DeepFilterNet mixes attenuation in one pass.
- The voice-channel switch prompt can be suppressed after confirmation. The option is reversible in Voice & Video.

# DragCord 1.0.3

- All DMs starts without an offset and follows Discord's search cursor for later pages. The result pane shows actionable search errors.

# DragCord 1.0.2

- Rebrands the remaining voice, media, theme and system error messages.

# DragCord 1.0.1

- The Windows executable, installer, tray and direct-message hub use the DragCord folded emblem.
- Appearance shows the Discord palettes first, including Onyx. Icon previews use the palette's colours and omit the redundant Auto entry.
- Discord Classic is the default sound set. DragCord downloads and caches it from Discord in the background. An explicit sound choice is kept.
- Voice & Video offers a balanced preset with DeepFilterNet Medium, leveled mono and 128 kbps Opus. It keeps the selected devices, input mode and stream settings.
- The private-message header searches the current conversation or every DM and group DM on the account.
- Appearance lets you switch the settings navigation and key controls between English and French.
- About links to the DragCord repository, issues and releases.

# DragCord 1.0.0

This version incorporates Yapfast 0.5.0 stable (`f899b4698a8dfddccde84b150590f49b088ce3f7`).

- Native Iced client with DragCord branding and isolated application data.
- DragCord palettes, Discord Classic sounds, sidebar scrolling fixes and desktop capture buffer reuse carried forward.
- Optional external emoji and sticker links in **Settings → Messages**, with 12 languages for these controls. GIF and PNG/APNG sources are supported. Discord clients determine how links render. Lottie JSON is outside this link mode.
- Windows x64 installer and standalone portable ZIP. Installed updates verify a DragCord signature before running an installer.
