---
id: the-renderer-ships-no-shader-comments
title: The renderer ships no shader comments
after: a-first-visit-never-holds-the-browser
---

## Goal

The renderer's Wasm module holds its shaders as they are written, reasons included: 2,527 lines of comment, 179 KB, which every visitor of a page downloads. Since #422 the renderer cuts them out of each shader before the browser sees it, so nobody reads them. They can stay out of the module. The audit of work nobody needs measured it (branch `work-nobody-needs`, `AUDIT.md`, 3); the parent chat ordered it on 27 Dec 2026.

## Acceptance Criteria

- **R1:** No whole line of comment from a WGSL file is in the renderer's module, but for those that code reads.
- **R2:** The text the device is handed for each of the renderer's shaders is the same, blank space aside.
- **R3:** The module is at least 150 KB smaller.
- **R4:** A single tree and the 8-tree grove are drawn the same to the byte before and after.

## Boundaries

- The shader files keep their comments. No shader's code changes.
- Comments behind code stay, 6 KB: some are marks that code reads (`// PEEL`, `// FRUIT`, `// BURL`).

## Decision Context

- **Cut while compiling, by a macro.** `wgsl!` takes the place of `include_str!` and leaves the comment lines out in a constant, so there is no build script, no generated file and no second copy to keep in step.
- **One comment line is a mark.** `// INSPECT` marks a line that the inspection's shaders switch on, so it stays; every other is for the reader and goes. Three tests that cut a shader's text at a comment now cut at the next function.
- **#422's cut stays.** It takes out the comments behind code and, above all, the functions a pass never calls.
- Figures: `.flow/evidence/the-renderer-ships-no-shader-comments/RESULT.md`.

## Open Questions

None.
