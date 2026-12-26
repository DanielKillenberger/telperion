---
id: the-desk-s-queue-wastes-no-memory-and-no-card-time
title: "The desk's queue wastes no memory and no card time"
---

# The desk's queue wastes no memory and no card time

## Goal

Jobs wait only when the desk is really full. Today they often wait while most of the memory they queue for is reserved and unused, and while the graphics card is mostly idle.

Owner, 26 Dec 2026: "we should have as little waiting as possible", and on this work: "have a neon worker optimize this worker have it reviewed by astra and ship it as soon as it's ready and use it immediately."

## What is known

From `~/.local/state/telperion-heavy/log.jsonl`, the 24 hours up to 26 Dec 2026, 10:25 (1,411 jobs):

- Jobs asked for 313 GB-hours of memory and at their peaks used 114.
- They waited 44 hours in all, 38 of them jobs that use the card. Card jobs asked for 67 GB-hours of video memory and at their peaks used 33. The card's mean use while such jobs ran was 14 to 34 %, by kind of job.
- About 32 of the 44 hours were waited by one-off scripts, whose exact command often has little or no history.
- `room()` keeps a running job's whole cap free for it until it ends. `advice()` already knows a command's past peaks and only prints them.
- The log does not say whether a card job shared the card, nor what a job waited for.

Not known: how much of the waiting was for memory, for video memory, or behind a job that has the card alone.

## Acceptance Criteria

- **R1:** A replay of the log through the queue's own admission code (a script or a test helper, no copy of the rules) gives the waiting before and after on the same jobs. Where the log lacks a field, the assumption is written down. Total waiting falls by at least half, or the result says what is reached and what holds the rest.
- **R2:** Admission counts what a job will need, learned from past runs of the same work, not its cap. The cap stays what it is: the limit past which the job is killed. A job without history counts in full at first; once it runs, what it is counted for may come down by a rule that the log supports.
- **R3:** The same holds for video memory of jobs that share the card.
- **R4:** Safe for the owner's desktop: in the replay, the sum of the jobs' real peaks never passes the memory there was, less the 2 GB reserve. If a job grows past what it was counted for, no new job starts until there is room. No job is killed or paused to make room.
- **R5:** A job that has the card alone still has it alone. While it waits for sharing jobs to end, the card is not left idle longer than needed: jobs that want it alone run one after another, and short sharing jobs may pass where the order rules allow.
- **R6:** The order rules (`first`, `last`, 10 minutes of patience), time limits, `--detach`, `cancel` and exit codes work as before; the existing tests pass unchanged except where they fix the old counting.
- **R7:** The log gains whether the card was shared and the seconds waited for memory, for the card and for the order. `status --today` shows the total waiting split by these.
- **R8:** `docs/heavy-queue.md` says how memory is counted. After the merge the script is installed as the doc says, and the first day's waiting is compared with 26 Dec.

## Boundaries

- One file, standard library only, no service, as today.
- No change to what callers type.
- Timed measurements stay trustworthy: a job alone on the card is alone.
- Jobs started by the old script and by the new one must respect each other while both run.

## Decision Context

- Built by Neon, reviewed by Astra, on the owner's word above. The host merges once review and CI are green and installs it at once.
- Counting less than the cap is overcommitment. It is accepted because the log shows peaks at about a third of what is asked, and R4 bounds it.
- **Same-work key (settled from log):** `work_key(command, worktree)` replaces worktree paths (`<WT>`), `cargo-nextest` `slice:N/M` (`slice:*/M`), 16-hex Rust dep hashes (`-<HASH>`), path/numeric `env VAR=...` values, and trailing path/data-file arguments to scripts (`<ARG>`), while preserving subcommands and `cargo test` test-name filters so light unit tests and heavy forest tests stay separate. Non-zero exits shorter than 30 s are ignored when learning estimates so fast crashes do not under-estimate; longer non-zero runs (e.g. a 20-minute test suite that failed an assertion) are kept because they still reflect real peak memory.
- **Running-job count lowering (settled from replay):** A running job counts for its learned estimate (or full cap without history) until it has run >= 60 s and its peak has held steady for >= 30 s (and for VRAM, only after `gpu_peak > 0`), at which point it counts for `1.35 * peak` (floors 0.5 GB RAM, 0.25 GB VRAM). The 30 s steady requirement prevents mid-ramp overshoots (0 RAM and 0 VRAM overshoots across `const`, `ramp`, and `late60` replay profiles).

## Open Questions

None (settled from the log above).
