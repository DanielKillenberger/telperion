# Replay Results: The desk's queue wastes no memory and no card time

## Replay setup and assumptions (R1)

Replayed through the queue's own admission code via `replay()` in `scripts/test_telperion_heavy.py` (comparing `origin/master:scripts/telperion_heavy.py` as **Before** against this branch's `scripts/telperion_heavy.py` as **After**, with no copy of the rules).

Command:

```bash
git show origin/master:scripts/telperion_heavy.py > /tmp/old_heavy.py
python3 scripts/test_telperion_heavy.py --replay ~/.local/state/telperion-heavy/log.jsonl \
  --hours 24 --until 1798277100 --avail 26 --foreign 1800 --before /tmp/old_heavy.py --profile const
rm /tmp/old_heavy.py
```

Assumptions where `~/.local/state/telperion-heavy/log.jsonl` (pre-R7) lacks fields:

- **Window:** 24 hours ending 2026-12-26 10:25 CET (`1798190700..1798277100`, 1,411 jobs, real logged wait 43.84 h: 37.75 h card, 6.09 h non-card). Preceding log rows seed history. A wider 43.2 h window covering all 2,529 post-`--share` jobs (real logged wait 56.13 h) was also replayed.
- **Arrival time:** `ended - ran - waited` (open-loop fixed arrivals).
- **`share` flag:** `card and (asked_gpu_gb or 0) > 0` (the script defaults `--share` to 2 GB VRAM while `--card` without `--gpu` logs `asked_gpu_gb = 0`; in the real 24 h window, 0 jobs with `asked_gpu_gb == 0` strictly overlapped another card job).
- **Missing peaks:** In the 24 h window, 4 rows have `peak_gb: null` and 28 card rows have `peak_gpu_gb: null` (short runs that finished before the first sample). Replay substitutes `asked_gb` for missing `peak_gb` and `asked_gpu_gb` for missing `peak_gpu_gb` (which is `0` for exclusive `--card` jobs without `--gpu`), and uses recorded peaks unclipped for R4 safety checks. If any job cannot be admitted on the simulated desk, `replay()` raises `ValueError`.
- **Desk capacity:** 26 GB available RAM before the 2 GB `RESERVE` (= 24 GB for jobs, matching the log's p99 concurrent `asked_gb = 24` and calibrating the baseline replay to 44.40 h vs real 43.84 h); 10,240 MiB GPU VRAM with 1,800 MiB foreign desktop use (per `docs/heavy-queue.md`, leaving 8.24 GB free before the 1 GB margin). No active ranks, no external `queue.lock` holds, no foreign VRAM > 50 %.
- **Usage profiles tested (R4 safety):**
  - `const`: each running job sits at its recorded `peak_gb` and `peak_gpu_gb` for its entire run (strictest concurrent-peak test).
  - `ramp`: each running job ramps linearly from 20 % to 100 % over its first half, then stays steady.
  - `late60`: each running job uses 20 % RAM and 0 VRAM for `min(60 s, 0.5 * ran)` (simulating compile-before-GPU scripts), then jumps to its recorded peaks.

## Before and after (24 h window, 1,411 jobs, avail = 26 GB, foreign = 1,800 MiB)

| Profile | Before total | After total | Cut | Non-card (before -> after) | Card (before -> after) | Max peak RAM / limit | Max peak VRAM / free | Overshoots (RAM, VRAM) |
|---|---:|---:|---:|---|---|---:|---:|---|
| `const` | 44.40 h | **16.59 h** | **-62.6 %** | 10.12 h -> 0.16 h | 34.28 h -> 16.42 h | 17.25 / 24.0 GB | 7.39 / 8.24 GB | 0, 0 |
| `ramp` | 44.27 h | **19.81 h** | **-55.3 %** | 10.14 h -> 1.03 h | 34.13 h -> 18.78 h | 17.25 / 24.0 GB | 7.39 / 8.24 GB | 0, 0 |
| `late60` | 44.27 h | **16.82 h** | **-62.0 %** | 10.14 h -> 0.38 h | 34.13 h -> 16.44 h | 17.25 / 24.0 GB | 7.39 / 8.24 GB | 0, 0 |

Wait split on `const` (24 h):
- Memory wait: `17.79 h -> 1.12 h` (-93.7 %)
- Card wait: `21.69 h -> 14.11 h` (-34.9 %)
- Order wait: `4.92 h -> 1.35 h` (-72.6 %)

## Rule ablation (`const`, 24 h, avail = 26 GB, foreign = 1,800 MiB)

| Rule added | Total wait | Cut vs baseline | Max peak RAM / VRAM | Overshoots |
|---|---:|---:|---|---|
| Baseline (today's rules) | 44.40 h | — | 15.92 GB / 7.95 GB | 0, 0 |
| + History estimate (`work_key`, 10 runs, 1.25x margin, ignore `<30 s` failures) | 27.72 h | -37.6 % | 16.7 GB / 7.3 GB | 0, 0 |
| + Steady-peak lowering (60 s settle, 30 s steady, 1.35x margin; GPU only when `>0`) | 16.58 h | -62.7 % | 17.2 GB / 7.4 GB | 0, 0 |
| + Exclusive card batching (`serve_order`, same rank when card is free and head not overdue) | 16.59 h | -62.6 % | 17.25 GB / 7.39 GB | 0, 0 |

## Sensitivity across desk capacities and full 43.2 h log (`const`)

| Window | Desk (RAM, foreign VRAM) | Before | After | Cut | Max peak RAM / limit | Max peak VRAM / free | Overshoots |
|---|---|---:|---:|---:|---:|---:|---|
| 24 h (1,411 jobs) | 24 GB, 1,800 MiB | 106.56 h | 17.41 h | -83.7 % | 17.16 / 22.0 GB | 7.39 / 8.24 GB | 0, 0 |
| 24 h (1,411 jobs) | 26 GB, 1,800 MiB | 44.40 h | 16.59 h | -62.6 % | 17.25 / 24.0 GB | 7.39 / 8.24 GB | 0, 0 |
| 24 h (1,411 jobs) | 27 GB, 1,800 MiB | 36.86 h | 16.51 h | -55.2 % | 17.25 / 25.0 GB | 7.39 / 8.24 GB | 0, 0 |
| 24 h (1,411 jobs) | 28 GB, 1,800 MiB | 34.15 h | 16.47 h | -51.8 % | 17.25 / 26.0 GB | 7.39 / 8.24 GB | 0, 0 |
| 24 h (1,411 jobs) | 26 GB, 2,200 MiB | 104.84 h | 18.57 h | -82.3 % | 17.25 / 24.0 GB | 7.39 / 7.85 GB | 0, 0 |
| 43.2 h (2,529 jobs) | 26 GB, 1,800 MiB | 71.90 h | 19.69 h | -72.6 % | 20.04 / 24.0 GB | 7.39 / 8.24 GB | 0, 0 |

## What holds the remaining 16.59 h

- **~4.8 h:** `--card` (alone) jobs waiting for running `--share` jobs to drain (with the 10-minute patience rule preserved per R6).
- **~3.4 h:** `--share` jobs waiting while a timed `--card` job holds the card exclusively (irreducible).
- **~1.3 h:** `--card` jobs waiting behind another `--card` job (irreducible).
- **~1.3 h:** `--share` jobs waiting behind an overdue `--card` job while no-history `--share` jobs drain.
- **~3.5 h:** `--share` jobs waiting on VRAM during the initial 60 s settle window of no-history sharing jobs (safety floor against GPU OOM).
- **~1.9 h:** jobs waiting on RAM during the initial 60 s settle window of no-history jobs (safety floor against swapping).

## Largest risk

A brand-new multi-stage script with no prior history whose memory or VRAM stays flat for >= 60 s (so its running count lowers to `1.35 * peak`) and then jumps abruptly to a much larger second stage at the exact same moment another newly admitted job also spikes. Mitigations in place: (1) VRAM never lowers before `gpu_peak > 0`, protecting compile-then-render scripts; (2) any live peak growth > 64 MiB immediately cancels the steady discount and live cgroup/GPU readings reduce `room()`/`unclaimed()` immediately so no new job starts while it grows; (3) the desk's 2 GB RAM reserve and 1 GB VRAM margin absorb single-job transitions; (4) `MemoryMax` still enforces each job's cap with swap disabled (`MemorySwapMax=0`).
