---
id: a-growing-forest-never-copies-itself-whole
title: A growing forest never copies itself whole
---

## Goal

Planting a tree in our own renderer's forest costs by the size of that tree, not by the size of the forest that already stands. Today a planted tree that outgrows a forest array makes the page copy the whole array, and the card's buffer is written again in full. The picture stands still for that moment, and longer in a bigger forest.

## What is known, and how

Measured on 25 Dec 2026 by the builder of the near trees' work, in the browser at 1,024 trees, 1920x1080, with the card alone, while 20 trees were planted from the ground.

- In 3 of 12 runs one picture held more than 33 ms of script: 34, 40 and 55 ms, each inside a single `addPackedTree`.
- One of the three was caught in a profile: 32 ms in one Wasm `realloc`. The renderer keeps a page-side copy of each forest array in one `Vec` (`crates/telperion-render/src/forest/arena/stream.rs`), and growing it copies it whole. The other two are taken for the same and were not caught.
- When the card's buffer is outgrown, the whole array is written again: up to 17 ms seen in one `writeBuffer`.

Unknown: what reads the page-side copy, and whether it is needed at all once the card has the data; how much of the browser's memory it is at 1,000 unique trees.

## Acceptance Criteria

- **R1:** First it is settled, from the code, what the page-side copy is for. If nothing needs it after the upload, it goes; if something does, that reader is named here and the copy is held so that growing never moves what is already there.
- **R2:** A test plants trees until every forest array has grown at least twice, and fails if the bytes copied or written for one tree exceed that tree's own bytes by more than a fixed small amount. It is red on master.
- **R3:** In the browser at 1,024 trees, 20 trees planted from the ground in 12 runs: no picture holds more than 33 ms of script.
- **R4:** The browser's memory at 1,000 unique trees is measured before and after and is not higher.
- **R5:** The pictures do not change, checked by the existing golden pictures; frame times do not rise.

## Boundaries

- Our own renderer only, page and native; the three.js forest is untouched.
- No limit on how large a forest may become; a device that cannot hold it is refused by name, as today.

## Decision Context

- 25 Dec 2026, host: kept out of the near trees' work, which has its review and whose cause it is not; master has this code unchanged.
- 25 Dec 2026, host: serves the 1.0 bars of `our-renderer-draws-unique-trees-inside-a-three-js-game` (1.5 GB in the browser), so removing the copy is preferred to cutting it into pieces.
- Start after the near trees' work, #383 and #384 have merged; they touch the same files.

## Open Questions

None.
