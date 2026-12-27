---
id: a-tree-that-stores-water-is-sampled-once
title: A tree that stores water is sampled once
after: the-explorer-shows-trees-no-known-tree-resembles-and-soon
---

# A tree that stores water is sampled once

## Goal

A tree whose stem stores water is ready to draw about as soon after it has grown as any other tree of its size. Today its curves can take ten times as long as its growing, and in the explorer that decides whether such a tree is seen at all.

## What is known, and how

Run on 27 Dec 2026 on `b78e4fcf0`, natively. One tree with `/traits/wood/storageParenchyma` above 0 and 237,612 nodes grew in 1.5 s; its curves took 21 s more. Of 120 trees made for the explorer, two passed three seconds only because of this.

Read in the code and seen in a debugger: to place a branch's foot, `sample_unshaped` (`crates/telperion-core/src/pipeline/surface/samples.rs`) samples the branch's whole parent again when the tree stores water, and that parent its own, back to the ground. `rings::widths` asks for every branch, so a stem with many branches is sampled once for each. No clock covers it: `rings_ms` and `wood_ms` read zero for a tree that is drawn from its curves.

Not tried: keeping each path's samples while its branches are walked.

## Acceptance Criteria

- **R1:** No path is sampled again to place a branch that stands on it. A test counts the samples of a water-storing tree with branches on branches: red today, green after.
- **R2:** Every tree is the same, byte for byte: all known trees, and at least six that store water, among them the slow one above.
- **R3:** The slow tree's curves take less time than its growing, measured before and after on the same machine. No other tree gets slower, shown by the instructions each build runs, with clock times beside them as support; and the peak memory of the largest known tree does not rise by more than a twentieth.
- **R4:** The time the curves take is reported beside the other stages, for a tree drawn from its curves too.

## Boundaries

- No change to how a tree grows or looks.
- No limit on branches or nodes.

## Decision Context

- 27 Dec 2026, host: found while the explorer's new trees were compared; the generator was outside that work. "Its own small spec and its own pull request, after this one. Same bytes, shown."
- Host, 27 Dec 2026: instruction counts replace the quiet-machine timing, because the machine is shared all evening. The work runs on one core, the output is the same to the byte, and the counts repeat to 0.01 % at any load. No time was taken on a quiet machine.

## Open Questions

None.

## Outcome

27 Dec 2026: all four criteria are met, measured in `.flow/evidence/a-tree-that-stores-water-is-sampled-once/RESULT.md`. The slow tree's curves take 0.26 s after 1.2 s of growing; they took 14 s.

## Friction

What the builder reported, and what became of each.

- The slow tree was named by its node count and its rows were not kept, so it was rebuilt from a log. No code: the rows are in `slow-tree.json` now.
- Clock times on a shared machine could not show that no tree got slower. Built in `the-gate-names-a-failed-build-and-a-build-s-cost-can-be`: `scripts/count_instructions.py`.
- An example that did not compile was reported as "the graphics card, which did not answer". Built in the same spec: the gate names the failed build and shows its first error.
