---
id: a-job-has-the-card-alone-only-while-it-times
title: A job has the card alone only while it times
---

# A job has the card alone only while it times

> **Withdrawn by the owner, 26 Dec 2026:** "just delete every part of this dreaded queue". The job queue is gone (`the-job-queue-is-deleted`), and the quiet windows built for R1 to R5, R7 and R8 went with it; R6 and R9 were never built.

## Goal

The graphics card is never idle while a job waits for it only because another job reserved it and is busy with something else.

Owner, 26 Dec 2026: "do not rest until this problem is solved i don't want an idle gpu while a job is waiting for the gpu" and "that this worker queue is working as efficiently as possible is absolutely imperative first priority".

## What is known

From the queue's log, 26 Dec 2026, 11:26 to 18:03:

- 20 jobs held the card alone for 85 minutes and used about 46 minutes of it. Some used 5 to 14 %: they grew a forest on the processor first.
- While one job waits to be alone, the jobs behind it are held back so the card can drain. A sharing job may run 30 minutes, so the drain is long and mostly idle.
- A queued job runs in its own systemd scope. `systemctl --user freeze` on such a scope stopped a test process within 9 ms, and `thaw` let it go on after 3.05 s as if nothing had happened (run by the host, 26 Dec 2026, on a Python loop that did not use the card).

Unknown, to be measured before anything is built on it: whether a frozen job that uses the card (a native wgpu test, headless Chrome with WebGPU) goes on correctly, whether its own time limits fire, and whether a timing taken beside frozen jobs equals one taken alone.

## Acceptance Criteria

- **R1:** A probe answers the unknowns first, with real jobs: a native render test and a browser page paused for 5, 20 and 60 s, each at least five times, and one timing taken alone and beside paused jobs, at least five runs each way. Bar: no paused job fails or changes its result, and the two timings agree within their own run to run spread. If a pause length fails, the longest that passes becomes the limit. If none passes, the build stops and says so.
- **R2:** A job started with `--card --share` can ask, from inside, for the card to itself for a stated number of seconds. The other running queue jobs are paused, the call returns when they are, and they go on when it lets go. Only one job has this at a time; the next one waits its turn.
- **R3:** Paused jobs always go on: when the asking job ends, crashes, is killed or cancelled, or its seconds are up. A test kills it each way.
- **R4:** No job is paused longer in total than its own limits allow, and time spent paused is not counted as the job's own in its 30 minute limit or in the log.
- **R5:** A timing that was cut short by the limit, or that a job outside the queue disturbed, says so and is not reported as a result.
- **R6:** The harnesses that time frames use it, and no longer ask for the card alone while they grow or build: `scripts/bench-landscape.mjs`, `scripts/gpu-row.mjs`, the timed grove examples, the timed browser tests, and the timing part of the gate's drawing half. Each keeps its bars and its number of runs.
- **R7:** `--card` without `--share` works as before, for callers not yet changed.
- **R8:** `docs/heavy-queue.md` and `docs/gpu-tests.md` say how to time something, in a few lines.
- **R9:** Measured on the desk after the install, over at least two hours of ordinary work: minutes in which a job waited for the card while the card was under 50 % busy, beside the same number from before.

## Boundaries

- One script, standard library, no service. Small helpers for the Rust and Node harnesses are allowed.
- Only queue jobs are ever paused, never another program on the desk.

## Decision Context

- 26 Dec 2026, host: pausing was chosen over draining. Draining makes every timing wait for the longest sharing job, up to 30 minutes, with the card emptying meanwhile; pausing costs the others only the seconds that are timed.
- 26 Dec 2026, R1 probe: 5 s and 20 s passed 5/5 for native wgpu and headless Chrome WebGPU (freeze 5–17 ms, thaw 8–13 ms; `frames` timing beside 2 paused GPU neighbours matched warm alone within 0.001 ms). At 60 s, 1/5 browser trial hit Playwright's 30 s monotonic timeout (`devices=1`, WebGPU healthy). Single-pause limit set to `MAX_QUIET = 20` s with a 2 s gap between freezes (host accepted, 26 Dec 2026).
- 26 Dec 2026, host: `bench-landscape.mjs`'s 26 s fly-through will be timed by chapter (each under 20 s, letting others go between chapters, with an untimed lead-in if first frames differ) in the follow-up harness PR, verified once both ways before switching. Script PR lands first, alone.
- `short-jobs-use-the-card-while-a-long-one-holds-it` is built at the same time in the same file and lands first; this one merges it.
- Built by Neon, reviewed by Astra, merged and installed by the host at once, on the owner's word for the queue.

## Open Questions

None.
