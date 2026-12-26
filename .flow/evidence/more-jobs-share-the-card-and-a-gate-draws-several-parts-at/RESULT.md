# Replay Results (R1 + R2): Per-slice VRAM history and faster shared VRAM release

Replayed through the queue's own admission code via `scripts/test_telperion_heavy.py --replay ~/.local/state/telperion-heavy/log.jsonl --before <origin/master:scripts/telperion_heavy.py>`.

## Mechanism

- **R1 (per-slice gate VRAM history):** `work_key(..., keep_slice=True)` keeps `slice:N/M` distinct per part while `work_key()` remains pooled across slices so desk RAM and run-time accounting are unchanged. `add_history()` records each slice under both keys; `estimate()` reads the part's own VRAM history first and falls back to the pooled slice history (then asked `--gpu`) when a part has none of its own.
- **R2 (faster shared VRAM release):** `counted_vram()` lowers a running shared job's unused VRAM after `GPU_SETTLE = 15 s` and `GPU_STEADY = 10 s` (down from `SETTLE = 60 s` / `STEADY = 30 s`), keeping `RUN_MARGIN = 1.35`, the `peak > 0` guard, the 64 MiB snap-back guard, and `card_refusal`'s 1 GB headroom.

## Before and after (`origin/master` vs R1 + R2)

| Window / Setup | Profile | Before card wait (under50) | After card wait (under50) | Card cut | Max VRAM / free | Overshoots (RAM, VRAM, alone) |
|---|---|---:|---:|---:|---:|---|
| Evening `18:04–20:06` (`241` jobs, `foreign=1800`) | `const` | 79.0 m (21.1 m) | **55.3 m (17.4 m)** | **-30.0 %** | 6.42 / 8.24 GB | 0, 0, 0 |
| Evening `18:04–20:06` (`241` jobs, `foreign=1800`) | `ramp` | 71.9 m (16.7 m) | **72.9 m (20.3 m)** | +1.4 % | 6.88 / 8.24 GB | 0, 0, 0 |
| Evening `18:04–20:06` (`241` jobs, `foreign=1800`) | `late60` | 85.3 m (21.5 m) | **54.8 m (18.8 m)** | **-35.8 %** | 6.88 / 8.24 GB | 0, 0, 0 |
| Today `00:00–20:06` (`1,207` jobs, `foreign=1800`) | `const` | 928.5 m (195.5 m) | **884.9 m (185.4 m)** | -4.7 % | 8.18 / 8.24 GB | 0, 0, 0 |
| Today `00:00–20:06` (`1,207` jobs, `foreign=1800`) | `ramp` | 1070.0 m (225.8 m) | **1057.0 m (225.7 m)** | -1.2 % | 7.39 / 8.24 GB | 0, 0, 0 |
| Today `00:00–20:06` (`1,207` jobs, `foreign=1800`) | `late60` | 925.2 m (197.4 m) | **900.9 m (189.8 m)** | -2.6 % | 8.18 / 8.24 GB | 0, 0, 0 |
| Today `00:00–20:06` (`1,207` jobs, `foreign=2000`) | `const` | 979.1 m (200.7 m) | **907.4 m (186.0 m)** | **-7.3 %** | 7.39 / 8.05 GB | 0, 0, 0 |
| Today `00:00–20:06` (`1,207` jobs, `foreign=2200`) | `const` | 1295.2 m (201.8 m) | **939.1 m (192.0 m)** | **-27.5 %** | 7.39 / 7.85 GB | 0, 0, 0 |
| Today `00:00–20:06` (`1,207` jobs, `foreign=2200`) | `ramp` | 1554.9 m (243.7 m) | **1124.3 m (224.7 m)** | **-27.7 %** | 7.39 / 7.85 GB | 0, 0, 0 |
| Today `00:00–20:06` (`1,207` jobs, `foreign=2200`) | `late60` | 1356.3 m (209.0 m) | **969.6 m (199.3 m)** | **-28.5 %** | 7.39 / 7.85 GB | 0, 0, 0 |
| Post-`--share` (`3,011` jobs, `foreign=1800`) | `const` | 1664.3 m (426.4 m) | **1593.0 m (406.7 m)** | -4.3 % | 8.18 / 8.24 GB | 0, 0, 0 |
| Post-`--share` (`3,011` jobs, `foreign=1800`) | `ramp` | 1921.0 m (491.8 m) | **1884.6 m (477.7 m)** | -1.9 % | 7.39 / 8.24 GB | 0, 0, 0 |
| Post-`--share` (`3,011` jobs, `foreign=1800`) | `late60` | 1691.4 m (439.9 m) | **1642.9 m (422.6 m)** | -2.9 % | 8.18 / 8.24 GB | 0, 0, 0 |
| Afternoon `11:26–18:03` + ranks (`193` jobs, `foreign=1800`) | `const` | 353.3 m (79.0 m) | **352.6 m (79.0 m)** | -0.2 % | 5.26 / 8.24 GB | 0, 0, 0 |

## Parameter choice (why `RUN_MARGIN = 1.35` stays)

Testing `GPU_RUN_MARGIN = 1.25` at `GPU_SETTLE = 15 s / GPU_STEADY = 10 s` had 0 overshoots at `foreign = 1800 MiB` (`8.24 GB` free), but 1 VRAM overshoot (`8.18 / 7.85 GB`) at `foreign = 2000` and `2200 MiB` when three settled jobs overlapped with a first-run job that asked `--gpu 3` and peaked at `5.15 GB`. Keeping `RUN_MARGIN = 1.35` holds **0 overshoots** across all tested profiles (`const`, `ramp`, `late60`) and desktop footprints (`1800`, `2000`, `2200 MiB`) while cutting card wait by `30.0 %` (`const`) and `35.8 %` (`late60`) in the evening sharing window (`+1.4 %` on `ramp`, where pure card wait still fell from `49.0` to `41.4 m`) and by `27.5–28.5 %` across all three profiles on tight desktop VRAM (`2200 MiB`).

## Largest risk

A running sharing job that allocates a small initial VRAM context (< 1 GB), holds steady for `>= 10 s` past `15 s` of wall time, and then jumps sharply to several GB on a later phase can temporarily overlap with newly admitted jobs before `counted_vram()` cancels the discount on the 64 MiB spike check; the `1.35x` steady margin plus `card_refusal`'s `1 GB` headroom absorb moderate jumps, and jobs that stay at `0` VRAM during CPU warm-up (e.g. `calm.sh`) never lower their count.
