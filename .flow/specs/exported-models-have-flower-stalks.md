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
- One stalk mesh scaled along its length does not keep the swelling below the flower: the cup is as long as the stalk is thick, not as the stalk is long. So there are two meshes, a straight piece and a cup, both drawn as instances (24 Dec 2026).
- A stalk bent by fruit is four straight pieces and an axis eight, between the points Studio lays its rings round. That avoids a mesh for each stalk.
- In a skinned file a flower, its stalk and its axis hang on the joint nearest the seat of their cluster, so a moving joint never parts them. Flowers used to take the joint nearest to themselves.
- The core gives no new output, but it now names the points of a stalk and of an axis (`pedicel_line`, `rachis_line`), so the export does not repeat its formulas.
- Sizes, times and the picture: `.flow/evidence/exported-models-have-flower-stalks/RESULT.md`.

## Open Questions

None.
