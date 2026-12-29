---
id: a-slender-leaf-keeps-its-proportion
title: A slender leaf keeps its proportion through a fit
---

## Goal

When the tree maker fits a species, a leaf that gets shorter in one round and longer in the next comes back as slender as it was.

## What is known

`whole_blades` (`crates/telperion-maker/src/free.rs`) moves a blade's width with its length. A shortened blade kept its width up to half its new length. That is meant for needles, which become scales that way, but it held for every blade. A slender leaf therefore broadened each time it was shortened and never narrowed back. The refit of ghost gum in #513 took its leaf from 0.23 to 0.30 of its length and had to be mended by hand (29 Dec 2026).

## Acceptance Criteria

- **R1** Only a blade drawn as a needle (`section_roundness` at `NEEDLE` or above, the maker's own line for one) keeps its width when it is shortened. Every other blade keeps its proportion.
- **R2** `a_needle_is_never_made_a_thread_and_a_leaf_keeps_its_proportion` shortens a leaf of 11 by 2.5 cm to 6 cm and lengthens it again. It is red on master and green after, and the needle's three widths stay as they were.

## Boundaries

- No start is fitted again here. The refits before the series run with it.

## Decision Context

- The host named the cause right and asked for its own small pull request after #516 (29 Dec 2026).
