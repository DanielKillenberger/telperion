# Replay Results: Short jobs use the card while a long one holds it

## Replay setup and inputs (R1, R2, R4, R8)

Replayed through the queue's own admission code via `replay()` in `scripts/test_telperion_heavy.py` (comparing `origin/master:scripts/telperion_heavy.py` as **Before** against this branch's `scripts/telperion_heavy.py` as **After**, with no copy of the rules).

- **Log window:** `2026-12-26 11:26:00` to `18:03:59` CET (`193` jobs, `110` card: `21` alone, `89` share; real logged wait `756.2 min`, all `756.2 min` card, `39.6 min` definite under-50%-use card wait with `179.9 min` unknown because order-only/mixed waits do not record whether order was memory or card, longest `<3 min` job wait `88.4 min`, longest alone job wait `150.2 min`). Preceding rows of `~/.local/state/telperion-heavy/log.jsonl` seed history.
- **Ranks input (`ranks.json`):** `668678d4` ranked `first` `13:43–17:43`, `af6bae05` ranked `first` `17:54–18:04`, `033c7d79` ranked `first` from `18:04`.
- **Historical log assumptions:**
  - **Time limit (`minutes`):** `log.jsonl` does not record `--minutes`, so `replay()` uses `row.get("minutes")` when present and `None` otherwise (never peeking at future `ran`), letting `drain_end()` use the job's history median directly.
  - **Parent gate inference (R3):** For historical logs, `replay()` attaches a `gate.py --device` parent's arrival time only to card jobs running device-gate `nextest run` commands (`a_graphics_card_answers`, `telperion-render`, `telperion-tune`) in the same worktree whose lifetime falls inside the parent gate.
  - **Under-50%-GPU-use metric:** `Desk.card()` records device-wide `gpu_util` as `card_use` on every running card holder, so overlapping holders are never summed as independent percentages. In `status --today` (actual recorded overlaps), intervals where all holders read `< 50 %` count as under-50 %, all `>= 50 %` as at/above 50 %, and missing or conflicting readings as `unknown`; only pure card waits (`wait_card > 0` with `wait_mem == 0` and `wait_order == 0`) count as definite card waiting, memory-only waits (`wait_card == 0` and `wait_order == 0`) are excluded, and order-only, mixed, or unsplit waits count as `unknown` when no definite card waiter overlaps. In `replay()` (simulated overlaps), memory-only waits are excluded using the actual refusal reason, active external `--holds` count as `unknown`, single holders use their recorded `card_use` (`None` -> `unknown`), and multi-holder simulated overlaps count as under-50 % only when `sum(uses) < 50`, at/above 50 % when `min(uses) >= 50`, and `unknown` otherwise.
- **Desk capacity:** `26 GB` available RAM before the `2 GB` `RESERVE` (`24 GB` for jobs) and `10,240 MiB` GPU VRAM with `1,800 MiB` foreign desktop use (`8.24 GB` free before the `1 GB` margin), matching `#395`. Tight-RAM sensitivity (`22 GB`, `20 GB`) measures R8's cost on CPU jobs.
- **Why pure open-loop baseline differs from real logged wait (`397.4 min` vs `756.2 min`):** Two unlogged real-life card holds exist in the afternoon log (`14:05:24–14:06:20`, 56 s; `15:01:54–15:06:40`, 286 s — e.g. cancelled jobs or transient foreign GPU use not recorded in `log.jsonl`). Without them, open-loop replay finishes `14:07:23` 34 s early (leaving `lit-spli C` 29 s shy of 10 min at `14:26:03`) and clears `15:09:59` early so the `16:15–17:58` cascade (`150.2m` + `88.4m` + `72.3m`) never triggers. Both pure open-loop and cascade-calibrated replays (adding those two observed holds to reproduce `726.8 min` vs real `756.2 min`) are reported below.

Command (pure open-loop):

```bash
tmp=$(mktemp -d)
git show origin/master:scripts/telperion_heavy.py > "$tmp/before.py"
python3 scripts/test_telperion_heavy.py --replay ~/.local/state/telperion-heavy/log.jsonl \
  --start 2026-12-26T11:26:00 --until 2026-12-26T18:03:59 \
  --ranks .flow/evidence/short-jobs-use-the-card-while-a-long-one-holds-it/ranks.json \
  --avail 26 --foreign 1800 --profile const --before "$tmp/before.py"
rm -rf "$tmp"
```

## Before and after (`11:26–18:03`, 193 jobs, `foreign = 1,800 MiB`)

### Pure open-loop (ranks only, no external holds)

| Setup / Profile | Before total / card (CPU) | After total / card (CPU) | Card cut | Under-50% card wait (unk) | Max `<3 min` wait (all / share) | Max alone wait | Overshoots (RAM, VRAM, alone) |
|---|---:|---:|---:|---:|---:|---:|---|
| `avail=26`, `const` | 401.0 / 397.4 (3.6) min | **356.9 / 353.3 (3.6) min** | **-11.1 %** | 94.1 (35.4) -> **79.0 (8.0) min** | 48.0 / 48.0 -> **42.9 / 14.6 min** | 60.5 -> **42.9 min** | 0, 0, 0 |
| `avail=26`, `ramp` | 410.6 / 399.2 (11.4) min | **395.6 / 371.5 (24.1) min** | **-6.9 %** | 93.2 (36.4) -> **79.1 (20.3) min** | 48.0 / 48.0 -> **42.9 / 26.3 min** | 60.5 -> **42.9 min** | 0, 0, 0 |
| `avail=26`, `late60` | 400.4 / 397.6 (2.7) min | **357.3 / 354.6 (2.7) min** | **-10.8 %** | 94.1 (35.4) -> **79.0 (8.5) min** | 48.0 / 48.0 -> **42.9 / 14.6 min** | 60.5 -> **42.9 min** | 0, 0, 0 |
| `avail=22`, `const` | 617.5 / 577.3 (40.2) min | **554.6 / 507.0 (47.6) min** | **-12.2 %** | 87.3 (10.5) -> **71.8 (9.8) min** | 42.9 / 35.6 -> **42.9 / 28.2 min** | 42.9 -> **42.9 min** | 0, 0, 0 |
| `avail=20`, `const` | 638.3 / 558.9 (79.5) min | **401.8 / 318.6 (83.2) min** | **-43.0 %** | 128.4 (35.4) -> **60.0 (10.7) min** | 46.9 / 31.1 -> **16.6 / 16.3 min** | 91.6 -> **32.8 min** | 0, 0, 0 |

### Cascade-calibrated (reproducing real `756.2 min` afternoon with the two observed unlogged holds, `avail = 26`, `const`)

| Variant | Total wait | Card wait | Card cut | Under-50% card wait (unk) | Max `<3 min` wait (all / share) | Max alone wait | Overshoots |
|---|---:|---:|---:|---:|---:|---:|---|
| Real logged (`log.jsonl`) | 756.2 min | 756.2 min | — | 39.6 min (179.9 unk) | 88.4 / 88.4 min | 150.2 min | — |
| Before (`#395`, calibrated) | 730.1 min | 726.8 min | — | 134.1 min (37.0) | 102.7 / 102.7 min | 96.6 min | 0, 0, 0 |
| + R1 only (short share passes before drain) | 701.6 min | 698.4 min | -3.9 % | 125.6 min (37.0) | 102.7 / 102.7 min | 96.6 min | 0, 0, 0 |
| + R1 + R2 (`RANK_PATIENCE = 10 min`) | 270.1 min | 266.2 min | -63.4 % | 55.6 min (11.2) | 14.6 / 14.6 min | 32.8 min | 0, 0, 0 |
| **+ R1 + R2 + R3 + R8 (full)** | **268.4 min** | **264.6 min** | **-63.6 %** | **56.7 min (11.2)** | **14.6 / 14.6 min** | **32.8 min** | **0, 0, 0** |

## R8 CPU-job cost (`R1+R2+R3` without R8 vs with R8, `const`)

| Desk RAM | Card wait (no R8 -> with R8) | Under-50% card wait (unk) | CPU wait (no R8 -> with R8) | Net total wait delta |
|---|---:|---:|---:|---:|
| `avail=26 GB` | 353.3 -> 353.3 min (0.0) | 79.0 (8.0) -> 79.0 (8.0) min | 3.6 -> 3.6 min (**+0.0 min**) | 0.0 min |
| `avail=22 GB` | 514.4 -> 507.0 min (**-7.4 min**) | 72.5 (9.8) -> 71.8 (9.8) min | 40.2 -> 47.6 min (**+7.4 min**) | -0.1 min |
| `avail=20 GB` | 338.1 -> 318.6 min (**-19.5 min**) | 61.9 (10.7) -> 60.0 (10.7) min | 74.4 -> 83.2 min (**+8.8 min**) | **-10.7 min** |

## R2 threshold sweep (`RANK_PATIENCE`, with R1 + R3 + R8)

| `RANK_PATIENCE` | Pure `avail=26` card (`maxAlone`) | Cascade-calibrated card (`max<3m`, `maxAlone`) |
|---|---:|---:|
| 30 min | 335.6 min (59.4 min) | 476.2 min (43.8 min, 72.5 min) |
| 20 min | 353.3 min (42.9 min) | 478.4 min (43.8 min, 48.3 min) |
| 15 min | 353.3 min (42.9 min) | 440.4 min (43.8 min, 48.3 min) |
| **10 min (`PATIENCE`)** | **353.3 min (42.9 min)** | **264.6 min (14.6 min, 32.8 min)** |

`10 min` matches the existing `PATIENCE` constant (one patience rule across and within ranks) and delivers the full `-63.6 %` card-wait cut and `-57.7 %` under-50%-use cut on the reproduced afternoon cascade.

## Live sampler episode (`18:26:40–18:33:00`, `/tmp/chat/q/idle.jsonl`)

Live sampling (`37` samples) observed the card averaging `8.2 %` busy (`1` running job) while `9–13` card jobs waited: overdue alone job `19922` (arrived `18:11:44`) stood at the front and blocked the waiting sharing jobs behind it, while `first`-ranked `033c7d79` gate parts took the shared card one by one so it never drained until the operator manually ranked `19922` `last` at `18:33:20`.

- **Direct `18:10–18:45` log window + unlogged job `19922` (`82` jobs, prior `18:01:59–18:20:50` card hold, `033c7d79` `first` to `18:33`, `17df52c7` `first` `18:33+`):** Before `56.3 / 55.5 min` (under-50% `13.2 min`, `14.9 min` unk, max alone `14.0 min`) -> After **`49.5 / 48.8 min`** (**-12.1 %** card, under-50% **`10.1 min`**, max alone **`11.4 min`**; note 1 VRAM overshoot in both Before and After is from two first-run tests that asked `--gpu 3` and peaked at `5.44` and `6.08 GB`).
- **Deterministic chained-gate replay (`test_live_sampler_1826_episode_drains_and_fills_card`, reproducing the back-to-back `first`-ranked gate chain across `19922`'s poll):** Before `103.2 min` card wait (`13.1 min` under-50%, `18.6 min` max alone, `0` R1 passes) -> After **`67.8 min`** (**-34.3 %** card, **`9.8 min`** under-50% **-24.8 %**, **`15.0 min`** max alone — starting the instant the long shared holder finishes, **`5`** R1 passes with `0 s` delay, `0, 0, 0` overshoots).

## R1 estimate error and `#395` regression check

- **R1 estimate error:** `0 s` max delay (`0 s` total, 1 pass) in `11:26–18:03`, and `0 s` max delay (`0 s` total, 2 passes) across all `2,886` post-`--share` rows of `log.jsonl`. Passing sharing jobs use `max(last 10 qualifying runs) * 1.25`; running shared jobs use `median(last 10 qualifying runs)` capped at `minutes` when present, ignoring signal kills (`exit >= 128` without `limit`). Without history on either side, no sharing job passes.
- **24 h window before `18:03` (`1,199` jobs, `avail = 26`, `const`, no ranks):** `1054.6 -> 1036.5 min` (**-18.1 min**; card `1041.5 -> 1023.5 min`, CPU `13.1 -> 13.0 min`), `under50`: `207.2 (89.2 unk) -> 201.2 (86.4 unk) min`, `max<3m = 20.3 min` unchanged, `0, 0, 0` overshoots.

## Largest risk

A running shared job with history finishes much faster than its median past duration (e.g. fails early after 2 minutes instead of running 20 minutes) right after a short sharing job passed an overdue alone job under R1, delaying that alone job by up to the passing job's remaining run time (bounded by `max(last 10 runs) * 1.25` for that short work). Under R8, a burst of card jobs waiting on memory can delay non-card jobs up to `PATIENCE` (10 min), after which CPU patience guarantees progress.
