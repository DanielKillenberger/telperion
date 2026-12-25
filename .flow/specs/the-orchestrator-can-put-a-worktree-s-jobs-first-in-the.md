---
id: the-orchestrator-can-put-a-worktree-s-jobs-first-in-the
title: "The orchestrator can put a worktree's jobs first in the queue"
---

## Goal

The desk's queue (`scripts/telperion_heavy.py`, `docs/heavy-queue.md`) starts the oldest job first. On 25 Dec 2026 nine jobs waited for the card, and measurements for 1.0 stood before the ones that 0.6.0 waited for; the host had to cancel jobs by hand. Owner, the same day: "can we make the job queue add priority that you can manage as orchestrator?"

## Acceptance Criteria

- **R1:** `telperion-heavy first <worktree> [--hours N]` puts every job of that worktree, waiting now or queued later, before all others. `last <worktree>` puts them after all others. `normal <worktree>` takes either back. A worktree is named by its path or by any part of its path that fits one worktree only; none or several fitting is refused by name, with the ones that fit. A path outside a git checkout, such as a scratch folder a job runs in, works the same way, since that is what the ticket records.
- **R2:** `first <number>`, `last <number>` and `normal <number>` do the same for the one waiting job with that number in `status`.
- **R3:** Within the same rank the oldest goes first, as today. A job's own rank goes before its worktree's.
- **R4:** A rank ends by itself after 4 hours, or `--hours N`, at most 24, so that no job waits forever because somebody forgot. Setting it again starts the time anew.
- **R5:** No running job is stopped. The rule that keeps room for the oldest job once it has waited 10 minutes goes to the job at the head of the new order. While a first job waits for something others hold, jobs that take nothing it needs may still pass.
- **R6:** `status` shows the waiting jobs in the order they will be served, each with its rank when it has one, and lists the ranks in force with the time they have left.
- **R7:** A changed rank reaches jobs already waiting within a few seconds. Jobs that wait on the script installed before this one keep their old order and break nothing.
- **R8:** Tests as in `scripts/test_telperion_heavy.py`: order with ranks, a first job that arrives late, the end of a rank, a damaged or missing rank file (read as no ranks), and names that fit none or several. The page `docs/heavy-queue.md` describes it, with the sentence that the orchestrating chat sets ranks and a builder does not raise its own.

## Boundaries

- No service, no new dependency, one file as today. No numbers for priority beyond first, normal and last.
- No change to memory, the card's sharing or the time limits.
- The builder does not install the script on this machine; the host does that after the merge.

## Decision Context

- Ranks go by worktree because each builder has one, so the host sets it once for a piece of work and not for each job.
- The queue's own waiting processes work out the order together from the tickets, so ranks belong in the state folder beside them.
- `normal <number>` takes back the job's own rank only. A job whose worktree has a rank then has that one, and the command says so.
- The 10 minutes of R5 count from when the first job was queued, as for the oldest job today. Until then a job that fits may pass it, as today.
- The rank file lies beside the ticket folder and not in it, because the script installed before this one reads every `.json` in that folder as a job.
- The worktrees a part of a path can fit are those `git worktree list` gives where the command is called, those with a job in the queue and those with a rank. A part that a fresh scratch folder alone would fit is refused; its path works.
- A ticket says whether its script knows ranks. A job on the older script gives way to every older job, so the new script places it behind all of them. Otherwise a younger old-script job in a `first` worktree and an older new-script job would each wait for the other until the rank ended (review, round 1).
