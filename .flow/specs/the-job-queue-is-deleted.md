---
id: the-job-queue-is-deleted
title: The job queue is deleted
---

## Goal

No job on the desk waits in a queue. Owner, 26 Dec 2026: "just delete every part of this dreaded queue".

## Acceptance Criteria

- **R1:** Every part of the job queue is gone: the script, its tests, its workflow, its page and every instruction to use it. Finished specs and evidence keep their history.
- **R2:** Nothing takes its place: no lock on memory or the card, no slot counter, no waiting for either.
- **R3:** What the queue set for the gate, the gate sets itself: four threads for rayon, cargo and the tests. No budget and no assertion is loosened.
- **R4:** `gate.py --device` draws two parts side by side, the part that times frames alone after them, each with its own report, times and receipt. A failing part does not hide the others' results.
- **R5:** `AGENTS.md` says in one short paragraph how heavy work is shared out without a queue.
- **R6:** The two open specs about the queue are closed as withdrawn, and other open specs no longer tell a builder to use it.

## Boundaries

- The copy of the command installed on a machine is not touched here.
- Finished specs and evidence are not rewritten.

## Decision Context

- Two parts and not three (host, 26 Dec 2026): the card's 256 MiB mapping window ran full that day with many card jobs at once.
- `scripts/gpu-row.mjs` waited until the card was quiet. It now stops and names what is on the card, so a row is still never measured beside another Telperion job.
- `scripts/ue-visual-qa.sh` keeps the lock on its one staging folder, which protects files and not the card. A second run is refused at once.
- The 8 GB cap around the gate's first half went with the queue. Each test's own 4 GiB limit stays (`scripts/gate_test.py`), and so does the one turn the largest tests share.
- Of the closed #406 only the side by side drawing is taken; its process groups and output files are more than two parts need.
- The gate's test stand-in for nextest ended its caller's parent by a computed process id. The queue had stood between them; without it that id could be the desktop's service manager, and the test ended the whole session twice. The stand-in now signals only an ancestor that runs `scripts/gate.py` in the test's own repository, and a test holds it to that.

## Friction

- `.flow/evidence/the-job-queue-is-deleted/FRICTION.md`, one entry: fixed in this change.
