---
id: exported-models-have-flower-stalks
title: Exported models have flower stalks
---

## Goal

A tree exported as GLB has its flowers but not their stalks: each flower floats where the renderers draw a stalk. The export leaves stalks and cluster axes out (`crates/telperion-export/src/foliage.rs`). Since stalks can fork (`/bloom/stalkBranching`, #358), a cluster without them also loses the forks.

## Acceptance Criteria

- **R1:** A GLB of a tree in bloom has the stalk of every flower and the axis of every cluster. A test reads the file back and finds each stalk's foot on what bears it.
- **R2:** The forks of a cluster with `/bloom/stalkBranching` above 0 stand where Studio draws them, compared from the same tree.
- **R3:** Stalks keep the colour the material rows give them.
- **R4:** The export's estimate counts the stalks, and the size of a tree in full bloom is measured before and after.
- **R5:** A tree without flowers exports byte for byte as before.

## Boundaries

- No wind on the exported stalks.
- Unreal and three.js draw stalks from the packed flowers already and do not change.

## Decision Context

- Found while building #358 (24 Dec 2026).
- A flower's placement already holds its stalk's length and direction, so the export needs no new output of the core.
- One stalk mesh drawn as instances, scaled along its length, would keep the file small. Not checked: whether the swelling below the flower survives that scale.

## Open Questions

None.
