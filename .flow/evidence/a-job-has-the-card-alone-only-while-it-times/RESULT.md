# Result: A job has the card alone only while it times (PR 1 — queue script)

## R1 probe (real hardware: RTX 3080, systemd 262.2, 26 Dec 2026)

All probe jobs ran as child scopes started by this session under a private `TELPERION_HEAVY_STATE` folder; no other checkout's scope or live state folder was touched.

### Part 1 — Pause survival (5 trials per duration)

Targets: native wgpu test binary (`target/ci/deps/headless-917b1d24a67a0076 --test-threads=1` loop) and headless Chrome WebGPU (`r1_browser_worker.mjs`, 30 s default Playwright timeout, verifying identical canvas hash, zero errors, and `telperionLiveDevices === 1`).

| Pause | Native passed | Browser passed | Freeze (ms) | Thaw (ms) | Notes |
|---:|---:|---:|---:|---:|---|
| 5 s | 5 / 5 | 5 / 5 | 6.1–17.2 | 8.4–11.4 | All hashes identical, 0 errors |
| 20 s | 5 / 5 | 5 / 5 | 5.2–9.7 | 7.9–12.8 | All hashes identical, 0 errors |
| 60 s | 5 / 5 | 4 / 5 | 7.9–16.1 | 8.7–16.5 | Trial 5 failed: `page.waitForFunction: Timeout 30000ms exceeded.` (`post_error_gpu`: `devices=1, pumpError=null, pumpFrames=74`) |

**Finding:** WebGPU and native wgpu survive freezes up to 60 s with zero device loss or corruption, but `CLOCK_MONOTONIC` advances while a cgroup is frozen so Playwright's 30 s default timeout fires on thaw when a single pause exceeds 30 s. Per R1, the longest passing pause length becomes the single-window limit: **`MAX_QUIET = 20` s** (with a 2 s `QUIET_GAP` breather between consecutive freezes of the same scope).

### Part 2 — Timing alone vs beside paused GPU jobs

Target: `target/ci/examples/frames oregon-white-oak full whole` (5 runs alone bracketing 3 before + 2 after; 5 runs beside 2 paused GPU neighbours — native `frames` loop + headless Chrome WebGPU hitting 89–100% GPU use before freeze; 2 sanity runs beside the same neighbours unpaused).

| Mode | Runs | `total_p50_ms` | `p50_ms` | `frame_ms` |
|---|---:|---|---|---|
| Alone (all 5 / warm runs 4–5) | 5 | 2.8186–2.8385 (warm 2.8384) | 2.0326–2.0480 (warm 2.0475) | 2.172–2.185 (stdev 0.0054) |
| Beside 2 paused GPU jobs | 5 | 2.8357–2.8403 (mean 2.8376, stdev 0.0017) | 2.0460–2.0500 (mean 2.0470, stdev 0.0017) | 2.176–2.260 (median 2.191) |
| Beside 2 unpaused GPU jobs (sanity) | 2 | 5.3716–5.7039 (+96%) | 4.5670–4.9050 (+131%) | 2.491–2.573 (+16%) |

**Finding:** GPU-timestamp medians beside paused jobs agree with warm alone runs within 0.001 ms (0.03%), well inside run-to-run spread. Both neighbours survived all 5 freeze/thaw cycles (`native_exit=0`, `browser_exit=0`, `browser_ok=true`, 1,615 WebGPU frames, 0 errors).

### Systemd primitives verified

- `RuntimeMaxSec` counts frozen wall time and cannot be raised via `systemctl --user set-property` on a running scope (`Cannot set property RuntimeMaxUSec`). Fix: set `RuntimeMaxSec = minutes * 60 + pause_budget + KILL_AFTER` as kernel backstop and enforce active time (`now - started - paused`) in `Run.follow()`.
- `systemctl --user stop` refuses a frozen scope (`Cannot perform operation on frozen unit`). Fix: `end_scope()` calls `thaw` before `stop`.
- Transient `systemd-run --user --collect --quiet` guard watching `os.pidfd_open(quiet_pid)` arms in ~81 ms and wakes in 5.4 ms on `SIGKILL`.

## R9 pre-change baseline (read-only `~/.local/state/telperion-heavy/log.jsonl`)

Measured before install on 26 Dec 2026:

- **Trailing 2 h** (`16:54:18 .. 18:54:18`, 141 jobs: 5 alone, 55 shared): 113.3 min with a card job waiting; **83.9 min** waiting while card <50% busy.
- **Trailing 8 h** (`10:54:18 .. 18:54:18`, 346 jobs: 40 alone, 137 shared): 333.1 min with a card job waiting; **258.5 min** waiting while card <50% busy (32/40 alone jobs averaged <50% GPU use).

## Scope of PR 1 vs remaining work

- **PR 1 (this PR):** R1, R2, R3, R4, R5, R7, R8 (`scripts/telperion_heavy.py`, `scripts/test_telperion_heavy.py`, `docs/heavy-queue.md`, `docs/gpu-tests.md`, R1 evidence). Keeps all edits beside `serve_order`, `refusal`, `look`, `status`, and `replay` for clean merge with `short-jobs-use-the-card-while-a-long-one-holds-it`.
- **Open (PR 2):** R6 (updating timing harnesses to use `--share` + `telperion-heavy quiet --seconds N`). Note `bench-landscape.mjs` runs a 26 s fly-through, which exceeds `MAX_QUIET = 20` s and will need chapter-split timing or an explicit decision.
- **Open (post-install):** R9 (2+ hours of desk measurement after install).
