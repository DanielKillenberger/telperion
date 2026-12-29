---
id: the-engine-s-download-is-smaller
title: "The engine's download is smaller"
---

# The engine's download is smaller

## Goal

`dist/telperion.wasm` may hold 2,000,000 bytes, the owner's number, and held 1,988,480 on master on 29 Dec 2026. Lobed leaves, woody cones, heart-shaped leaf bases and stronger twigs need more than the 11,520 left. The engine does the same work in at least 60 KB less.

## Acceptance Criteria

- **R1:** `npm run build` writes a `dist/telperion.wasm` at least 60,000 bytes smaller than master's (host, 29 Dec 2026). The ceiling stays at 2,000,000.
- **R2:** Results are the same to the byte: every shipped preset at two seeds, in all outputs, with motion, baked maps, two fields and three cuts one after another. Error texts and exported functions are the same.
- **R3:** Growing and meshing is no more than 2 % slower, on two presets in Node, before and after.
- **R4:** Where the bytes are is written down, by crate and by function, 40 rows at most.
- **R5:** No parameter row, wire number or compiler flag changes, and no file moves.

## Boundaries

- Only the core's module. Not the renderer's, the Studio export's or the maker's.
- No entry point is taken out.

## Decision Context

- **Sorting first.** The standard library writes its sort out anew for each type and each order: 98 KB in 73 pieces, the largest repeated thing in the module. Lists that are short go to `math::sort_by`, which was made for this and stands in most places already. Long ones go to one of the sorts that stay.
- **Maps too.** `collect` into a `BTreeMap` or `BTreeSet` sorts its pairs first, with a sort of its own for each type. `math::mapped` puts them in one by one instead. Of two pairs with one key the later stays, as with `collect`.
- **What was not taken** is in RESULT.md with what each would save and cost.

## Evidence

[RESULT.md](../evidence/the-engine-s-download-is-smaller/RESULT.md)
