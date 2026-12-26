---
id: short-jobs-use-the-card-while-a-long-one-holds-it
title: Short jobs use the card while a long one holds it
---

# Short jobs use the card while a long one holds it

## Goal

A short job that shares the graphics card does not wait hours beside a card that is mostly idle.

Owner, 26 Dec 2026: "we should have as little waiting as possible", and on this afternoon: "is smth working on the gpu for three hours at least? why would it wait for three hours?"

## What is known

From `log.jsonl`, 26 Dec 2026, 14:55 to 18:03, with the queue of #395:

- Some job held the card for 182 of 188 minutes. Weighted by run time, the card was 32 % busy.
- #396's drawing half of the gate has 14 parts that ran about 15 minutes together. Three of them waited 17, 48 and 88 minutes and then ran about 1.5 minutes each.
- From 15:39 to 17:45 one checkout, ranked first by the host, ran sharing jobs back to back (26, 30, 4, 23, 24 and 30 minutes, at 23 to 31 % use, under 1 GB of video memory), with one 13 minute job alone in between. Three of its jobs that day ended at the 30 minute limit.
- Meanwhile a job that wants the card alone had waited longest. Everything behind it was held back so that the card could drain for it, but the card did not drain, because the ranked jobs went ahead. So neither the alone job nor the short ones ran.
- Each part of a gate queues as a new job and goes to the back.
- Some timed runs hold the card alone at 5 to 14 % use: they grow their forest on the processor first.

## Acceptance Criteria

- **R1:** While a running job keeps the card shared, a sharing job may start ahead of a waiting alone job if it is expected to end before the running one does. Expected times come from past runs of the same work; without history it does not pass. It never makes the alone job start later than it would have, apart from an error in the estimate, and the replay says how large that is.
- **R2:** Ranked jobs do not keep an alone job out for ever: once it has waited a set time, no new sharing job starts that would outlast the running one, whatever its rank. The time comes from the replay.
- **R3:** A job started from inside another queued job (a part of a gate) counts its waiting from when the gate began, so it does not go to the back each time.
- **R4:** The replay of today's log, 11:26 to 18:03, through the queue's own code shows the waiting before and after, the total and the longest wait of a job that ran under 3 minutes. Aim: card waiting halved.
- **R5:** What #395 promised stays: alone is alone, no memory overshoot in the replay, cancel, limits, exit codes and existing tests.
- **R6:** `status` says in plain words what a job waits for and behind whom, instead of "the card: in use".
- **R7:** `docs/heavy-queue.md` tells callers to grow or build before they ask for the card alone.
- **R8:** While the card is free, or shared with room left, and a waiting card job lacks only memory, a job that does not use the card does not start on that memory ahead of it. Keep the existing patience for CPU jobs so that they cannot starve, and show in the replay what the rule costs them.

## Boundaries

- One file, standard library, no service, no change to what callers type.

## Decision Context

- 26 Dec 2026, host: #395's review took out letting short jobs pass an overdue one, to keep the 10 minutes of patience. This brings back only the part that cannot delay the overdue job.
- Built by Neon, reviewed by Astra, merged and installed by the host at once, on the owner's word for the queue.

## Open Questions

None.
