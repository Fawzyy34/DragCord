# Windows performance measurements

## DragCord vs Discord

| Median idle memory | DragCord 1.0.7 | Discord 1.0.9270 | Lower on DragCord |
| --- | ---: | ---: | ---: |
| Working set | 84.26 MiB | 310.64 MiB | 72.9% |
| Private memory | 49.59 MiB | 161.88 MiB | 69.4% |

![Signed-out Windows memory. DragCord uses 84.26 MiB in working sets and 49.59 MiB in private memory. Discord uses 310.64 and 161.88 MiB, respectively.](images/dragcord-1.0.7-vs-discord-1.0.9270.png)

Both clients ran one at a time on Windows 11 x64 (Intel Core i5-12400F, RTX 3060), using the default renderer and a fresh signed-out profile for each run. After five seconds, five samples at one-second intervals were averaged per run. The table shows the median of three runs. Discord used the signed [official Windows x64 download](https://discord.com/download). The working set sums resident pages for each process and can count shared pages more than once. Private memory is committed exclusively to each process and may include pages outside physical RAM.

<details>
<summary>Six idle runs</summary>

| Client | Run | Working set (MiB) | Private memory (MiB) | Peak process count |
| --- | ---: | ---: | ---: | ---: |
| Discord | 1 | 310.64 | 161.93 | 5.0 |
| DragCord | 1 | 84.26 | 49.59 | 1.0 |
| DragCord | 2 | 83.15 | 48.57 | 1.0 |
| Discord | 2 | 310.53 | 161.88 | 5.0 |
| Discord | 3 | 315.56 | 161.44 | 5.0 |
| DragCord | 3 | 84.57 | 49.68 | 1.0 |

</details>

## Go Live before and after

On the same PC, the Windows release stream worker encoded the built-in moving-bars source at **640×360, 60 FPS, H.265 NVENC** and sent it to the local [Discord test server](../testing/fake_discord.ts). Each build ran three times in alternating order. Each sample ran for six seconds after RTP output started. The local preview consumer took frames at 20 Hz. CPU is process CPU time per elapsed second, with 1,000 ms/s equivalent to one fully used logical core. GPU readings use the Windows process counter for the video-encode engine. The GPU counters describe the stream worker, excluding the application window and other processes.

| Median per run | DragCord 1.0.6 | DragCord 1.0.7 |
| --- | ---: | ---: |
| Preview wake-ups in 6 s | 360 | 120 |
| Preview frames consumed in 6 s | 120 | 120 |
| CPU time per elapsed second (ms) | 80.72 | 78.12 |
| Working set (MiB) | 145.63 | 145.96 |
| Private memory (MiB) | 234.63 | 235.01 |
| GPU video engine utilization (%) | 2.74 | 2.75 |
| Outgoing video RTP packets per run | 614 | 614 |

The worker produced **66.7% fewer preview wake-ups** while the reader consumed the same number of frames. The short CPU samples overlap across runs. Memory and GPU readings for outgoing NVENC encoding were similar. Those results do not establish an overall CPU or GPU gain, a change in network latency, or in-game performance.

<details>
<summary>Six NVENC runs</summary>

| Build | Wake-ups | Preview frames | CPU (ms/s) | Working set (MiB) | Private memory (MiB) | Video engine (%) | RTP packets |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| baseline | 359 | 120 | 75.51 | 145.80 | 234.63 | 2.73 | 620 |
| optimized | 120 | 120 | 83.33 | 146.62 | 235.01 | 2.94 | 618 |
| optimized | 120 | 120 | 78.12 | 145.96 | 234.29 | 2.74 | 614 |
| baseline | 360 | 120 | 80.72 | 145.45 | 234.92 | 2.86 | 614 |
| baseline | 360 | 120 | 85.93 | 145.63 | 234.52 | 2.74 | 614 |
| optimized | 120 | 120 | 70.31 | 145.62 | 235.62 | 2.75 | 614 |

</details>

### Local preview and hidden streams

Without a network connection or encoder, the same pattern was produced at 60 FPS for five seconds. The table shows medians of three trials per reader cadence.

| Preview reader | Wake-ups 1.0.6 | Wake-ups 1.0.7 | Frames consumed 1.0.6 | Frames consumed 1.0.7 |
| --- | ---: | ---: | ---: | ---: |
| 20 Hz | 300 | 99 | 100 | 100 |
| 60 Hz | 300 | 299 | 300 | 300 |

For watching, each build decoded H.264 and H.265 recordings from the local test server. After seven seconds without taking frames, it resumed decoding when a new keyframe became available. One run per codec and build measured the worker's private memory while hidden.

| Recording | Hidden, 1.0.6 (MiB) | Hidden, 1.0.7 (MiB) |
| --- | ---: | ---: |
| h264 | 8.43 | 7.77 |
| h265 | 8.48 | 7.68 |

The packet handoff follows [FFmpeg's reference-counted input API](https://ffmpeg.org/doxygen/trunk/group__lavc__decoding.html). Encoder staging uses [libyuv's plane conversion](https://chromium.googlesource.com/libyuv/libyuv/+/refs/heads/main/include/libyuv/convert_from.h). The reference-aware reuse follows the same ownership principle as [WebRTC's frame-buffer pool](https://chromium.googlesource.com/external/webrtc/+/refs/heads/lkgr/common_video/video_frame_buffer_pool.cc).
