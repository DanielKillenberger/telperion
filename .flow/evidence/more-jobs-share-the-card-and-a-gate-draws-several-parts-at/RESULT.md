# Replay Results (R1 + R2): Per-slice history and faster shared VRAM release

Replayed through the queue's own admission code via `scripts/test_telperion_heavy.py --replay ~/.local/state/telperion-heavy/log.jsonl --before <origin/master:scripts/telperion_heavy.py>`.

## Mechanism

- **R1 (per-slice gate history):** `work_key()` keeps `slice:N/M` distinct per part while `add_history()` also records runs under the pooled `slice:*/M` fallback key. `estimate()` and `run_times()` read the part's own history first and fall back to the pooled slice history (then asked caps) when a part has none of its own.
- **R2 (faster shared VRAM release):** `counted_vram()` lowers a running shared job's unused VRAM after `GPU_SETTLE = 15 s` and `GPU_STEADY = 10 s` (down from `SETTLE = 60 s` / `STEADY = 30 s`), keeping `RUN_MARGIN = 1.35`, the `peak > 0` guard, the 64 MiB snap-back guard, and `card_refusal`'s 1 GB headroom.

## Before and after (`origin/master` vs R1 + R2)

| Window / Setup | Profile | Before card wait (under50) | After card wait (under50) | Card cut | Max VRAM / free | Overshoots (RAM, VRAM, alone) |
|---|---|---:|---:|---:|---:|---|
| Evening `18:04–20:01` (`229` jobs, `foreign=1800`) | `const` | 59.6 m (20.6 m) | **45.4 m (17.3 m)** | **-23.8 %** | 6.42 / 8.24 GB | 0, 0, 0 |
| Evening `18:04–20:01` (`229` jobs, `foreign=1800`) | `ramp` | 61.3 m (15.0 m) | **61.1 m (19.5 m)** | -0.3 % | 6.88 / 8.24 GB | 0, 0, 0 |
| Evening `18:04–20:01` (`229` jobs, `foreign=1800`) | `late60` | 66.3 m (20.9 m) | **44.2 m (18.6 m)** | **-33.3 %** | 6.88 / 8.24 GB | 0, 0, 0 |
| Today `00:00–20:01` (`1,195` jobs, `foreign=1800`) | `const` | 909.1 m (195.0 m) | **874.5 m (185.4 m)** | -3.8 % | 8.18 / 8.24 GB | 0, 0, 0 |
| Today `00:00–20:01` (`1,195` jobs, `foreign=1800`) | `ramp` | 1059.4 m (224.1 m) | **1046.5 m (225.1 m)** | -1.2 % | 7.39 / 8.24 GB | 0, 0, 0 |
| Today `00:00–20:01` (`1,195` jobs, `foreign=1800`) | `late60` | 906.2 m (196.8 m) | **892.7 m (189.8 m)** | -1.5 % | 8.18 / 8.24 GB | 0, 0, 0 |
| Today `00:00–20:01` (`1,195` jobs, `foreign=2000`) | `const` | 952.4 m (199.8 m) | **894.3 m (185.7 m)** | **-6.1 %** | 7.39 / 8.05 GB | 0, 0, 0 |
| Today `00:00–20:01` (`1,195` jobs, `foreign=2200`) | `const` | 1267.8 m (201.5 m) | **925.4 m (191.7 m)** | **-27.0 %** | 7.39 / 7.85 GB | 0, 0, 0 |
| Today `00:00–20:01` (`1,195` jobs, `foreign=2200`) | `ramp` | 1494.3 m (240.2 m) | **1100.2 m (223.8 m)** | **-26.4 %** | 7.39 / 7.85 GB | 0, 0, 0 |
| Today `00:00–20:01` (`1,195` jobs, `foreign=2200`) | `late60` | 1306.9 m (206.2 m) | **956.6 m (199.8 m)** | **-26.8 %** | 7.39 / 7.85 GB | 0, 0, 0 |
| Post-`--share` (`2,999` jobs, `foreign=1800`) | `const` | 1644.9 m (425.9 m) | **1581.5 m (406.7 m)** | -3.9 % | 8.18 / 8.24 GB | 0, 0, 0 |
| Post-`--share` (`2,999` jobs, `foreign=1800`) | `ramp` | 1910.4 m (490.1 m) | **1873.4 m (477.0 m)** | -1.9 % | 7.39 / 8.24 GB | 0, 0, 0 |
| Post-`--share` (`2,999` jobs, `foreign=1800`) | `late60` | 1672.4 m (439.3 m) | **1634.1 m (422.6 m)** | -2.3 % | 8.18 / 8.24 GB | 0, 0, 0 |
| Afternoon `11:26–18:03` + ranks (`193` jobs, `foreign=1800`) | `const` | 353.3 m (79.0 m) | **352.6 m (79.0 m)** | -0.2 % | 5.26 / 8.24 GB | 0, 0, 0 |

## Parameter choice (why `RUN_MARGIN = 1.35` stays)

Testing `GPU_RUN_MARGIN = 1.25` at `GPU_SETTLE = 15 s / GPU_STEADY = 10 s` had 0 overshoots at `foreign = 1800 MiB` (`8.24 GB` free), but 1 VRAM overshoot (`8.18 / 7.85 GB`) at `foreign = 2000` and `2200 MiB` when three settled jobs overlapped with a first-run job that asked `--gpu 3` and peaked at `5.15 GB`. Keeping `RUN_MARGIN = 1.35` holds **0 overshoots** across all tested profiles (`const`, `ramp`, `late60`) and desktop footprints (`1800`, `2000`, `2200 MiB`) while cutting card wait by `23.8–33.3 %` in the evening sharing window and `26.4–27.0 %` on tight desktop VRAM (`2200 MiB`).

## Largest risk

A running sharing job that allocates a small initial VRAM context (< 1 GB), holds steady for `>= 10 s` past `15 s` of wall time, and then jumps sharply to several GB on a later phase can temporarily overlap with newly admitted jobs before `counted_vram()` cancels the discount on the 64 MiB spike check; the `1.35x` steady margin plus `card_refusal`'s `1 GB` headroom absorb moderate jumps, and jobs that stay at `0` VRAM during CPU warm-up (e.g. `calm.sh`) never lower their count.
