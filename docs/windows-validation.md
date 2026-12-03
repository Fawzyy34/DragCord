# Windows memory benchmark

## DragCord vs Discord

| Median idle memory | DragCord 1.0.5 | Discord 1.0.9270 | Lower on DragCord |
| --- | ---: | ---: | ---: |
| Working set | 83.57 MiB | 314.80 MiB | 73.5% |
| Private memory | 48.52 MiB | 162.10 MiB | 70.1% |

![Idle memory on Windows while signed out. DragCord uses 83.57 MiB in working sets and 48.52 MiB in private memory. Discord uses 314.80 MiB and 162.10 MiB respectively.](images/dragcord-vs-discord-1.0.9270.png)

### Test conditions

- The same Windows 11 x64 PC (Intel Core i5-12400F) ran one client at a time.
- The [DragCord 1.0.5 portable release](https://github.com/Fawzyy34/DragCord/releases/tag/v1.0.5) and the [official Discord stable Windows x64 download](https://discord.com/download) ran from isolated folders. The Discord installer and extracted executable passed Windows signature verification. Each run used a fresh profile and no account sign-in. Both builds used their default renderer.
- The first sample was taken five seconds after the initial window appeared. Memory was sampled five times, once per second. Each run reports the mean of its five samples. The headline values are the medians across the three runs per client.
- Each sample sums the processes running the corresponding application executable. Summed working sets are resident physical memory and can count shared pages more than once. Private memory is committed exclusively to a process and may include pages outside physical RAM.

The figures cover signed-out idle memory. Signed-in activity, CPU and GPU load, voice, streaming, in-game performance and latency were outside the benchmark.

### Individual runs

| Client | Run | Working set (MiB) | Private memory (MiB) | Peak sampled process count |
| --- | ---: | ---: | ---: | ---: |
| Discord | 1 | 314.80 | 161.95 | 5 |
| DragCord | 1 | 80.86 | 45.42 | 1 |
| DragCord | 2 | 85.80 | 51.48 | 1 |
| Discord | 2 | 311.70 | 162.10 | 5 |
| Discord | 3 | 317.73 | 162.61 | 5 |
| DragCord | 3 | 83.57 | 48.52 | 1 |
