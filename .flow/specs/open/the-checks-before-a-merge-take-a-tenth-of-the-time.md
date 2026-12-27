---
id: the-checks-before-a-merge-take-a-tenth-of-the-time
title: The checks before a merge take a tenth of the time
---

## Goal

A finished change is merged minutes after it is finished, not an hour. Owner, 27 Dec 2026: "have a subagent audit these gates. Delete wherever possible and consolidate then optimize at the end. Let's target these to be 90% faster."

Measured on 27 Dec 2026 on pull request 418: GitHub's Tests took over 35 minutes from push to the last job. Longest jobs: `three-newest` 2/4 31.6 min, `render` 21.8, `bindings` 1/4 14.9, `three-newest` 3/4 13.5, `bindings` 3/4 13.3, `node` 10.6, each after 1 to 8 minutes of waiting for a machine. The local drawing half (`scripts/gate.py --device --full`) took 757 to 1,154 processor seconds in 14 parts.

## Acceptance Criteria

- **R1 Inventory.** Every job, suite and test of GitHub's workflows and of `scripts/gate.py` is listed with its measured time, what fault only it catches, when it last caught one (from the runs and the commit history), and who set it. A check nobody can name a fault for is a candidate to delete.
- **R2 Delete first.** What catches nothing that a neighbour does not catch is deleted, with the reason in one line. The owner's word above is the authority for it. A test is never loosened to be faster, and a fault class that only one check catches keeps one check.
- **R3 Consolidate second.** The same trees are grown, the same crates built and the same pictures drawn once, and read by every test that needs them. GitHub and the local gate do not both run the same proof.
- **R4 Optimise last.** Only what is left after R2 and R3 is made faster: smaller trees and pictures where the fault shows on them too, warm builds, less software drawing.
- **R5 Target.** From push to green on GitHub: at most 4 minutes for a change of the core, 2 for one of the site or docs. Local drawing half: at most 2 minutes on the RTX 3080. Measured on three real changes each, with the waiting for machines shown apart.
- **R6 Nothing lost.** At least ten real faults from the history of 2026 are put back one at a time. Every one the old checks caught is caught by the new ones, or named as given up on purpose.
- **R7** What is too slow for every change and still worth having runs once before a release, by one command.

## Boundaries

- No paid machines and no self-hosted runner: the repository is public.
- Branch protection, secrets and permissions of the workflows are not changed without the owner.
- No job queue.

## Decision Context

- Until this lands, a merge still needs GitHub's green result on the exact head, a review and the drawing half where its inputs changed.
- Reached so far: 77 % less time, not the 90 % asked for. The owner takes that for this release of the checks (27 Dec 2026: "that's good enough make sure that ships asap to accelerate everyone"), and "we can keep pushing it down after these improvements ship at lower prio". So the criteria that ask for a tenth, 4 minutes on GitHub or 2 on the card stay unmet, and a follow-up spec takes them on; #457 waits for no unfinished cut.

## Follow-ups

Both faults change the full tree that `far_cover` compares with as well, so its tests stay green (put back on 27 Dec 2026).

- No test of `far_cover` notices a near tree whose detail opens only 80 % of the way; the old glide tests did not either.
- No test of `far_cover` notices leaves drawn 5 % too large.

## Open Questions

None.
