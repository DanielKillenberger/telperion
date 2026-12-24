---
id: jobs-share-the-graphics-card-and-survive-a-restart
title: Jobs share the graphics card and survive a restart
---

# Jobs share the graphics card and survive a restart

## Goal

The desk's queue (`docs/heavy-queue.md`) stops being the slowest part of every pull request. Jobs that only draw or test share the card; only a job that measures time has it alone. A job goes on when the program that started it restarts.

Asked by the owner, 24 Dec 2026: "make sure these things now just work and if they don't flag it and fix it with the proper system solution".

Measured from `~/.local/state/telperion-heavy/log.jsonl` on 24 Dec 2026, 12:09:

| Last 12 hours | |
|---|--:|
| Jobs | 783 |
| Hours waited, all jobs together | 55.5 |
| Hours run, all jobs together | 19.8 |
| Hours the card was held | 10.9 |
| Mean use of the card while held | 13 % |
| GB-hours asked, and really used at the peak | 141, 57 |

- Of the last 300 card jobs over 20 s, 178 used the card under 10 % and 9 over 50 %.
- A part of the drawing gate asks 7 GB; over 109 runs its peak was 0.5 GB in the median, 1.9 at the 95th percentile, 3.0 at most.
- At 12:00 the oldest job had waited over 10 minutes for the card. The queue kept its 7 GB free although it could not start, so jobs of 2 to 8 GB without the card also stood still ("0 GB free of 2").
- At 12:00 MergeFoundry restarted for an update. All twelve waiting jobs and the running ones that belonged to a session died. The two gate halves started through `systemd-run` went on.

## Acceptance Criteria

- **R1:** `--card --share` lets several jobs hold the card together. Each names its video memory with `--gpu`, or gets a default taken from a measurement; a job starts when that much and a margin are free, counting what running shared jobs have asked for but not yet taken. `--card` alone keeps its meaning: nobody else holds the card. The lock file is held shared or exclusive to match, so older scripts and direct users of the lock still exclude correctly.
- **R2:** A job that needs the card alone is not starved: once it is the oldest and has waited 10 minutes, no new shared job starts.
- **R3:** An overdue job that is held up only by the card does not keep memory from jobs without the card. It still gets its memory within one card job's time limit; a test shows both.
- **R4:** The gate's drawing parts ask for what they need, with a margin over the highest measured peak, and share the card, unless a part contains a test of time. Two whole drawing halves at once pass; the time for each and for one alone are written down. The time budget of the parts still catches a slower test, not a busy neighbour.
- **R5:** The log keeps each card job's peak of video memory. When a command has asked for more than twice its highest peak in its last five runs, the queue says so in one line with the figure to ask for.
- **R6:** `--detach` starts the job as a unit of the user's service manager with a log file, prints the unit, and returns. `status` lists it. It outlives the shell and the session. A command waits for it and gives its exit code. `gate.py`'s documented detached start uses it.
- **R7:** `cancel` ends one waiting or running job by its number in `status`, and no other.
- **R8:** `docs/heavy-queue.md`, `docs/gpu-tests.md` and the queue lines in `AGENTS.md` say which kind of job uses which form, in a few lines each.
- **R9:** `gate.py` takes a lock per checkout and half. A second run of the same half stops at once with one line that names the first: pid, unit, start time. It neither waits nor takes over.
- **R10:** A green receipt of the gate counts for every checkout on this machine. The key holds everything two checkouts can differ in, or the suite stays local. The receipt names the checkout, commit and time it came from, and the gate prints that when it skips. `--full` ignores receipts, and a failure is never kept. A second checkout at the same commit skips what the first has proven; one with a changed crate file does not.

## Boundaries

- One file, standard library only, no service, as today.
- Jobs that measure time, the film and the browser frame times stay alone on the card. Default stays alone, so a forgotten flag costs waiting and never a wrong number.
- No change to what the gate tests.
- The queue runs live on the desk. Try the change with `TELPERION_HEAVY_STATE` in an empty folder; the installed script is replaced only after the pull request is merged, by the documented rename.

## Decision Context

- Sharing the card (host, 24 Dec 2026): 10 GB of video memory, about 1.8 used by the desktop. Memory is the limit, not computing time.
- The gate's 7 GB dates from before the parts were split and measured.
- `AGENTS.md`, "One queue for memory and the card" (owner, 23 Dec 2026) stays: there is one queue, and it still decides alone.

- Two pull requests (host, 24 Dec 2026): R1 to R4 first, the rest after it.
- Measured, `.flow/evidence/jobs-share-the-graphics-card-and-survive-a-restart/RESULT.md`: a gate part takes at most 2.4 GB of video memory, a still or a page 1.2. Parts ask for 3 GB, the default is 2.
- R3, how the loan ends (builder, 24 Dec 2026): the oldest job lends its memory only while the card is all it lacks. When a loan leaves it short of memory too, memory that comes free is kept for it again. It cannot be promised a moment, because jobs without the card have no time limit.
- R4, the time budget (builder, 24 Dec 2026): it counts the processor seconds of the parts, not the clock. A part used the same alone and beside a second run, to within 2 s of 40.
- R4, tests of time (review, 24 Dec 2026): two tests in `timing` check more when their frame times are undisturbed. They are a part of their own, alone on the card.
- R4, "pass": three drawing tests fail on master, with the card alone and shared alike. #357 owns `thinning` and `prefix_lod`; `element_steps` has a fix on `needle-steps-take-the-same-light`.
- R9 (host, 24 Dec 2026): a gate left over from a killed worker and its successor's ran the drawing half in one checkout at the same time, and both write the same JUnit file and receipts.
- R10 (host, 24 Dec 2026): #363 changed only `scripts/tree-check`, `workers/mcp` and documents, and its checkout queued all 13 card parts, because receipts lay in each checkout.
- R10, what the key was missing (builder, 24 Dec 2026): three inputs of `rust-core`, `docs/generation-limits-inventory.json`, `.flow/evidence/fn19/references.json` and the wasm crate's sources; one of `rust-render`, `apps/studio/scenarios.json`; six of `rust-wasm`, the generated Three.js shaders; `gate.py` itself with its limits and the nextest version; the settings that change a build and those the crates read by name; cargo's own configuration files; and for the card parts the card and its driver. All are in the key now. `node` and `package` stay local: they read `node_modules` and built Wasm, which Git ignores.
- R10, files changed during a run (builder, 24 Dec 2026): the key reads the commit and the tests read the folder. A pass is not kept when a file a key reads changed since the start, because it now speaks for other checkouts.
- R5, the figure to ask for (builder, 24 Dec 2026): the highest peak of the last five runs plus a quarter, in whole GB. Nothing is said before a command has five runs.
- R6, the gate (builder, 24 Dec 2026): the detached gate is a job of 1 GB without the card, so `status` lists it; its parts queue for themselves as before.
- R6, the scorecard rows (review, 24 Dec 2026): `scripts/gpu-row.mjs` times frames only when no other job of the queue runs. The detached gate marks itself as only waiting, as a waiting row does; else a row between two parts and the gate would wait for each other.
- R7, the number (builder, 24 Dec 2026): it is the queue process's pid, because a line's place in `status` moves while one reads it. That the number could go to another queue process between `status` and `cancel` is accepted: this desk hands out 4,194,304 pids before one comes again.

## Open Questions

None.
