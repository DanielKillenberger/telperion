---
id: one-sort-for-the-whole-core
title: One sort for the whole core
---

## Goal

The standard library's sort is built anew for each type and order it sorts by, about six kilobytes each time in the package's Wasm module, which every page downloads. `math.rs` said so and sent rankings through one function; some thirty other sorts in 24 files did not follow. The audit of work nobody needs measured 193 KB of sorts (branch `work-nobody-needs`, `AUDIT.md`, 2); the parent chat ordered it on 27 Dec 2026.

## Acceptance Criteria

- **R1:** Every sort of the core outside its tests goes through one shared sort, except lists that grow with the tree, which keep the standard library's: what `ranked` ranks, a crown's leaves, the light and the flowers of its limbs, and the field's overflowing cells.
- **R2:** The trees of every shipped preset are the same to the byte.
- **R3:** Growing and building a tree takes at most 0.5 % more instructions, and the module is at least 100 KB smaller.

## Boundaries

- No parameter, output or public name changes.

## Decision Context

- **`math::sort_by`** sorts places, not things, so the merging is built once and each caller adds a comparison and a short loop. It keeps equals in order. Some of the replaced sorts left that order open, for wounds of one node and burls of one run among others; now it is settled without completing their keys.
- **It takes two words more an item.** The standard library's unstable sort takes none, and a list as long as the tree must not ask for memory it cannot refuse by name. The review found three such lists; they keep it, for 14 KB of the module.
- **Two hot places were written differently.** The steps sort three widths for every piece of a crown, 53,000 times in a spruce: three comparisons do it without a list. The wood ranks all its runs by width, 36,000 at once: that goes through `ranked`, which keeps the standard sort. With both, a tree takes slightly fewer instructions than before, where the plain replacement took up to 0.8 % more.
- **Insertion for short lists was tried and left out.** It saved 0.2 to 0.4 % before the two places above were changed and needed a constant and a loop more.
- Figures: `.flow/evidence/one-sort-for-the-whole-core/RESULT.md`.

## Open Questions

None.
