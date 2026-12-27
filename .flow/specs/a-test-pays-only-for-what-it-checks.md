---
id: a-test-pays-only-for-what-it-checks
title: A test pays only for what it checks
---

## Goal

The renderer draws a tree from its wood's curve and never reads the wood's mesh; `mesh::drawn` leaves the mesh out for that reason (fn-351). Most of its tests and examples still made it and threw it away. Five of the renderer's exports to a page had no caller. The audit of work nobody needs found both (branch `work-nobody-needs`, `AUDIT.md`, 5, 8 and 10); the parent chat ordered it on 27 Dec 2026.

## Acceptance Criteria

- **R1:** Every renderer test and example that does not read the wood's mesh builds without it. A build that is read for its wood keeps it, call by call. No assertion changes. The headless film path and `leaf_share` are left as they are (Decision Context).
- **R2:** What the mesh costs such a build is stated, and the drawing half of the gate passes with the smaller builds.
- **R3:** `updateTreeMeshBytes`, `clearTerrain`, `clearTreeTrunkCarving`, `compactIfFragmented` and `memoryJson` leave the page's renderer. Nothing in the repository calls them.

## Boundaries

- No change to a tree, a picture's code or the npm package.
- The methods behind the five exports stay: tests, examples or the Studio's exporter use them.
- Kept exports without a caller on a page: felling's, which the 1.0 entry asks for, `addTreeStreaming`, which the repository's rules name, and `advanceTreeCoarse`, `takeCrownJson` and `setMaxHeroes`, which a test or script uses.

## Decision Context

- **The yearly carbon check stays in every build.** The plan was to compile it for tests alone. Built and measured, that saved 0.0 to 0.3 % of a model's instructions, not the 0.3 to 0.7 % the audit named. A growth engine that differs between its suite and what ships is not worth that.
- **`catalogue` and `preset` stay in the package's module.** Moving what the build script and a test read from them would cost more than the 2 KB they take.
- **The box moves a little.** Without the mesh the tree's box comes from the curve, as it does in the forest and in headless stills, so a camera fitted to the box moves with it: under a millimetre for most trees, 5 mm for an oak of 60, 12 cm for a date palm.
- **Films keep the mesh.** That move would shift the camera of a headless walk or film, and no picture anyone keeps may change here. Moving them is a decision of its own; the headless still made it before.
- **`leaf_share` keeps the mesh.** It reads the grown tree beside its mesh, and the core hands out only the whole mesh there. A new core function for one measuring tool is not worth it.
- Figures: `.flow/evidence/a-test-pays-only-for-what-it-checks/RESULT.md`.

## Open Questions

None.
