---
id: the-wasm-module-has-room-for-more-kinds-of-tree
title: "The Wasm module has room for more kinds of tree"
---

# The Wasm module has room for more kinds of tree

## Goal

`dist/telperion.wasm` may hold 2,000,000 bytes and held 1,988,754 on 29 Dec 2026. Thorns, palm flowers and winged fruit do not fit into the 11 KB left. The same module, rewritten by binaryen's `wasm-opt` after Cargo, does the same work in fewer bytes.

## Acceptance Criteria

- **R1:** `npm run build` writes a `dist/telperion.wasm` at least 60 KB smaller than before. CI and a local build of one commit write the same file: the version of binaryen is pinned, and the module names no folder of whoever built it. The ceiling of 2,000,000 stays.
- **R2:** Trees are the same to the byte: every shipped preset at two seeds, a redwood and a fern, in all outputs, with their bark's map and their motion. CI's package job holds two presets to that on every build, and fails on a module that differs.
- **R3:** Growing a tree takes no longer: a silver birch, an oak of 60 years, a dawn redwood of 30, a Scots pine, a date palm and a male fern, in Node and in headless Chrome, within what the old module shows against itself.
- **R4:** Memory grows as before, and the module still runs on one thread.
- **R5:** A second build that changed no Rust does not wait for binaryen.
- **R6:** What fills the module, and what in it nobody needs, is written down. Nothing of it is changed here.

## Boundaries

- Only the core's module. The renderer's, the Studio export's and the maker's stay as they are.
- The website's own build takes Cargo's module as before.
- No Rust changes.

## Decisions

- `-Oz` without `remove-unused-brs` (host, 29 Dec 2026). That pass turns branches into selects that work out both sides, and costs the grower 1 to 2 % more instructions; `-Oz`, `-Os` and `-O3` all run it. Leaving it out gives back 30 KB of the saving.
- A CI job that is handed modules built beforehand only places them. The package job rewrites the module that ships, and checks it against Cargo's own.

## Evidence

[RESULT.md](../evidence/the-wasm-module-has-room-for-more-kinds-of-tree/RESULT.md)
