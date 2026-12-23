---
id: one-queue-hands-out-memory-and-the-graphics-card-together
title: One queue hands out memory and the graphics card together
---

## Goal
Builds that share the desk never block each other by waiting. One queue gives a job its memory and the graphics card in one step, ends a job that outstays its time, and says who holds what and who waits. (Owner, 23 Dec 2026: "we need a system solution to this orchestration problem".)

## What is wrong today
Measured on the desk, 23 Dec 2026:
- `telperion-heavy <GB> -- flock -o /tmp/telperion-gpu.lock <cmd>` claims memory first and then waits for the card. At 14:33 three jobs that only waited for the card held 17 GB of claims (8, 3 and 6), while compile jobs that need no card waited for memory.
- An Unreal check (`ue-visual-qa.sh --tree-checks --only=Blossoms`) held the card for 21 minutes with one CPU thread at 100 % and the card at 5 %. Four builders waited. Nothing limited it and nobody was told.
- `ue-visual-qa.sh` uses `flock` without `-o`: zenserver and UnrealTraceServer inherited the lock and held it too.
- Order is by luck: every waiter polls every 30 s, and small jobs keep passing large ones.
- FRICTION.md files have reported this since 17 Dec at least eight times; one asks for "an atomic scheduler for GPU and memory reservations".

## Acceptance Criteria
- **R1** `telperion-heavy` lives in the repository with its tests and is installed to `~/.local/bin` by one documented command. `--card` asks for the card. A job starts only when its memory and, if asked for, the card are free at the same moment; a waiting job holds neither. A test shows a waiting card job leaves its memory to a job that needs no card, and is red on today's script.
- **R2** Oldest first. A younger job may pass only while the oldest has waited under 10 minutes; after that, what the oldest needs is kept free for it. Tested with a stream of small jobs against one large one.
- **R3** A card job ends after 10 minutes unless it declared more with `--minutes N`, at most 30. The whole scope ends, helpers included, also when the process ignores TERM. The exit message says it was the time limit. Tested with a process that ignores TERM and leaves a helper behind.
- **R4** Running builders need no new instructions: the old form with `flock [-o] /tmp/telperion-gpu.lock` after `--` is understood as `--card`, and a job that takes that lock directly still excludes, and is excluded by, card jobs of the queue. No child ever inherits the lock. `ue-visual-qa.sh` works inside `--card` without taking the lock twice, and alone with `flock -o`.
- **R5** `telperion-heavy status` prints, in under a second, who holds memory and the card (worktree, command, minutes, card use) and who waits, for how long and for what. `telperion-heavy watch` prints one line only when something needs a person or the orchestrator: a wait over 10 minutes, a card holder under 10 % card use for 3 minutes, a job ended by its limit.
- **R6** Each finished job leaves one line in a local log: worktree, command, waited, ran, memory asked and peak, mean card use, exit. `status --today` sums waiting and running time per worktree.
- **R7** AGENTS.md and the docs that show the old form show the new one.

## Boundaries
- One script, standard library only, no service that must be kept running. No change to what the gate runs or to its limits.
- The desktop's reserve and the rule that the queue steps back when the owner uses the card stay.
- The switch replaces the installed file by rename, so scripts already running finish on the old one; old and new count each other's memory.
- No priorities, no accounts, no second machine.

## Decision Context
- Host, 23 Dec 2026: a low card use is reported, not killed, because loading and shader compiling use the CPU first; the 10-minute limit is what ends a stuck job.
- systemd's `RuntimeMaxSec` on the scope is the likely means for R3. Unchecked: whether it ends helpers that left the process tree.

## Open Questions
None.
