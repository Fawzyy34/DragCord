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

## December 4 performance build vs 1.0.9

Windows 11 x64, Core i5-12400F and RTX 3060. The released 1.0.9 executable
and the test build for 1.0.10 ran one at a time with fresh profiles against the
same local test server. The idle fixture had 30 servers, 300 added DMs and
300 added members, with a 1120×760 channel window and images in its history.
Each idle run collected eight one-second samples after an eight-second
warm-up. Figures are medians of two runs per build in alternating order.

| Idle metric | DragCord 1.0.9 | Performance build |
| --- | ---: | ---: |
| GPU renderer, dedicated GPU memory | 110.59 MiB | **100.91 MiB** |
| GPU renderer, private committed RAM | 298.26 MiB | 296.19 MiB |
| GPU renderer, private working set | 146.48 MiB | 153.80 MiB |
| Software renderer, private working set | 35.55 MiB | 36.39 MiB |

Private working set is the resident private RAM counter shown by process
monitors such as Argus. It varied from 145.69 to 161.90 MiB on the optimized
GPU runs. Idle measurements did not establish a RAM reduction. Dedicated
GPU memory dropped in both GPU-renderer comparisons.

During scripted scrolling through the same long messages, the software
renderer's median damage comparison took 38–39 µs in 1.0.9 and 22 µs in
both optimized runs. These are measurements of the comparison between
frames. Drawing took about 1.2 ms per changed frame in both builds.

### Go Live

Each run sent the built-in 640×360 moving bars to the local test server
using H.265 NVENC at 60 FPS. The preview was hidden. Nine samples were
taken at one-second intervals after the server received at least 60 frames.

| Stream worker | DragCord 1.0.9 | Performance build |
| --- | ---: | ---: |
| CPU time, ms per elapsed second | 69.07–90.51 | 66.70–68.99 |
| Private working set, MiB | 116.42–116.46 | 115.98–116.22 |
| Dedicated video encode engine utilization | 5.11–6.78% | 4.89–6.78% |
| Frames received per second | 60.02–60.04 | 59.97–60.00 |

The local server reported zero undecryptable packets in all four runs.
CPU measurements covered short intervals and video engine utilization
varied between runs.

In a separate allocation test with 600 encoded units, 700 KiB keyframes
every 120 frames, 20 KiB interframes and up to three live buffers, the
encoded-frame pool retained 192 KiB after the last frame, down from 3 MiB.
Peak pool memory fell from 3 MiB to 1.19 MiB. This isolates the pool and
its allocations from the encoder and the rest of the app.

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
