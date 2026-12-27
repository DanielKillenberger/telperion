---
id: the-gate-names-a-failed-build-and-a-build-s-cost-can-be
title: "The gate names a failed build, and a build's cost can be counted"
---

## Goal

Two hindrances met while building `a-tree-that-stores-water-is-sampled-once` (its FRICTION.md, 27 Dec 2026) are removed. The drawing tests reported a compile error as "the graphics card, which did not answer", which cost a gate run and two builds. And no command in the repository could show that a change makes no tree slower on a machine other work is using, because clock times there spread by up to 8 %.

## Acceptance Criteria

- **R1:** When a build inside `python3 scripts/gate.py` fails, the gate says that the build failed, names the crate or example, and shows the compiler's first error. It speaks of the card only when the card did not answer. A test covers both cases, and the build case is red before the change.
- **R2:** One documented command counts the instructions of building named trees and prints the count per tree, and with two binaries the difference in percent. Repeated runs of one binary agree to 0.05 % on a busy machine; the runs that show it are recorded.
- **R3:** Where the kernel refuses the counter, the command says so by name and exits with an error. It never falls back to clock times.

## Boundaries

- No new step in the gate or on GitHub, and no budget changes.
- No new dependency: the kernel's `perf_event_open` is enough. Linux only is fine.
- The third entry of that FRICTION.md (keep the rows of a tree a spec names) needs no code; the rows are kept in `slow-tree.json`.

## Decision Context

- Host, 27 Dec 2026: written under the owner's rule that the host specs and builds an obvious fix whose cause the friction entry names (AGENTS.md, "Friction reports").

## Open Questions

None.
