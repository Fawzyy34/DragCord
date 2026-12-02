# Windows validation

These measurements compare the signed portable releases of [DragCord 1.0.0](https://github.com/Fawzyy34/DragCord/releases/tag/v1.0.0) and [Yapfast 0.5.0](https://github.com/yapfast/yapfast/releases/tag/v0.5.0).

| Local preview, software renderer | DragCord 1.0.0 | Yapfast 0.5.0 |
| --- | ---: | ---: |
| First observed launch until a window appeared | 1,211 ms | 1,260 ms |
| Two subsequent launches until a window appeared | 34 and 43 ms | 34 and 42 ms |
| Median idle working set | 42.74 MiB | 42.14 MiB |
| Median idle private memory | 16.34 MiB | 16.31 MiB |

Each app was started three times on the same Windows 11 PC (build 26200, Intel Core i5-12400F), one at a time, with `--preview --renderer software --data-dir` and a new directory each time. Window creation was polled every 25 ms. After three seconds, memory and process CPU were sampled over five seconds. The median CPU reading was 0.31% of one logical core for DragCord and 0.00% for Yapfast. The sample is too short to distinguish such small values reliably. The first launch was observed once per app without clearing filesystem caches. Subsequent launch times are close to the polling interval.

DragCord also opened and closed a local preview with the GPU renderer enabled on this PC. These measurements describe an idle local preview. GPU load, real Discord video calls, in-game frame times and end-to-end voice or stream latency require other workloads. Check the [release notes](https://github.com/Fawzyy34/DragCord/releases/tag/v1.0.0) for installer and simulated voice tests.

## Coverage limits

DragCord had no open issues in its own tracker when this audit was run on December 2, 2026. A report of incoming screenshares freezing on Windows is still open upstream. The local test setup exercised Go Live and call recovery with a simulated Discord server, so it cannot establish whether that report reproduces on a live account. See [Yapfast issue #482](https://github.com/yapfast/yapfast/issues/482).

The desktop binary's test suite passed 69 tests on Windows, with 6 opt-in tests skipped. Two fake Discord tests passed for a move during call recovery and Go Live.
