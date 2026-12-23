---
id: the-gate-takes-the-card-in-parts
title: The local gate takes the graphics card in parts of a few minutes
after: [two-devices-closing-at-once-hang-the-driver]
---

## Goal

The local gate runs on a desk whose card several workers share. Today it either draws without asking for the card, beside whoever holds it, or it would have to hold the card for its whole run of over half an hour. It must be able to run everything that needs no card by itself, and the tests that draw in short parts, so others get the card in between.

## Acceptance Criteria

- **R1:** `gate.py` runs everything but the tests that draw, and takes no card.
- **R2:** `gate.py --device` runs the tests that draw, in parts of a few minutes. Each part is a job of its own in the desk's queue and holds memory and card only while it runs.
- **R3:** The gate is green only when both halves passed on the same commit. A part that did not run is named in the summary, and the gate is then not green.
- **R4:** `[inferred]` On a machine where no card answers, the drawing tests would skip and pass. No part runs there, all are named and the gate fails; a card that is gone after the parts voids them.
- **R5:** `[inferred]` A part that failed runs again alone. The parts that passed keep their receipts.
- **R6:** `AGENTS.md` declares both commands with their measured times.

## Boundaries

- No test is dropped, ignored or retried, and no budget grows.
- CI is unchanged: its runners have no card.
- The two CI checks the gate does not run yet belong to `the-local-gate-runs-the-two-ci-checks-that-stopped-317-and`.

## Decision Context

- R1 to R3 and R6 were set by the chat that runs this work (23 Dec 2026). It asked for each part to take the card's lock. The queue that landed the same day (#334) forbids a job to take that lock itself, so each part is a `--card` job instead.
- **Every test of the render crate counts as drawing,** though some do not: a list of the ones that draw would go stale unseen. The pictures of the tuning harness are the one other program that draws.
- **No flag means the first half.** A command that ran both would sit in the queue with 8 GB while its parts wait for the card, and every document already names the plain command.
- **A receipt per part** is what makes "the same commit" checkable: it carries the suite's key, which changes with any input of the suite.

## Open Questions

None.
