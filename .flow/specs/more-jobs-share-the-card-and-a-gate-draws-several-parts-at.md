---
id: more-jobs-share-the-card-and-a-gate-draws-several-parts-at
title: More jobs share the card, and a gate draws several parts at once
---

# More jobs share the card, and a gate draws several parts at once

> **Withdrawn by the owner, 26 Dec 2026:** "just delete every part of this dreaded queue". The job queue is gone (`the-job-queue-is-deleted`), and what R1 and R2 built went with it. Of R3 only the gate drawing two parts side by side remains, without a queue; the rest is dropped.

## Goal

While jobs that share the graphics card wait, the card is filled with as many as it can really carry, instead of two to four that leave it mostly idle.

Owner, 26 Dec 2026: "do not rest until this problem is solved i don't want an idle gpu while a job is waiting for the gpu".

## What is known

Measured on 26 Dec 2026, 19:44 to 19:48, just after `short-jobs-use-the-card-while-a-long-one-holds-it` was installed:

- One to three sharing jobs waited all the time "for the card: 3.0 GB free of the 3.3 it needs", while the card's memory in use was 2.0 to 4.1 GB of 10, desktop included, and its use was 21 % on average with two to four jobs on it.
- 166 sharing jobs in the log used 0.8 GB at their median, 1.58 GB at the 90th percentile and 6.08 GB at most. The 67 parts of drawing gates used 0.98 GB at their median and 1.85 GB at most.
- All parts of a gate share one history, so each is counted for the largest part's peak plus 25 %, about 2.3 GB, and must leave 1 GB free besides.
- A gate queues its 14 drawing parts one after the other. Each runs half a minute to three minutes at 6 to 29 % card use, so a gate alone can never fill the card.

## Acceptance Criteria

- **R1:** A part of a gate is counted for its own past peak, not for the largest part's. Parts without a history of their own keep today's estimate.
- **R2:** A running sharing job's unused share of video memory is given to others sooner than today, as far as the log's peaks show it is safe. The replay shows how often a job would have gone past what was left; the bar is no more often than today.
- **R3:** `gate.py --device` queues several parts at once, as many as the queue lets in, and still reports, counts its budget, keeps receipts and reruns failed parts as before. A failing part does not hide the others' results. No bar, test or budget is loosened.
- **R4:** Parts that time something still get the card to themselves, or a quiet window once `a-job-has-the-card-alone-only-while-it-times` is in.
- **R5:** Tests stay inside their 120 s and their memory limit when four parts run beside each other. Shown by a whole run of the drawing half.
- **R6:** Measured before and after on the desk: how long the drawing half takes with nothing else on the card, the card's use while it runs, and how many jobs share the card when several wait.

## Boundaries

- `scripts/telperion_heavy.py`, `scripts/gate.py`, their tests and docs. No service.
- Memory of the desk is counted as before.

## Decision Context

- 26 Dec 2026, host: built by Neon, reviewed by Astra, merged and installed at once, on the owner's word for the queue.
- Lands after or before the quiet windows, whichever is ready first; they touch different parts of the script.

## Open Questions

None.
