---
id: a-fan-palm-s-leaf-is-one-blade-that-splits-part-of-the-way
title: "A fan palm's leaf is one blade that splits part of the way"
---

## Goal

A fan palm's leaf looks like one pleated blade, split into fingers only toward its edge, because that is how the leaf develops. Today the generator gathers separate leaflets at the stalk's end, so every fan palm reads as a spray of loose straps, some like a cordyline.

Who asked: the owner wants 200 audited species in 1.0 (23 Dec 2026). The quality check refused Mexican fan palm (173) and Chinese windmill palm (174) for blades that separate to the base, and saw the same in species 177; the library's other fan palms use the same rows.

## Background, checked in the code on 23 Dec 2026

- `leafletFanSpread` gathers the leaflets, `leafletFanArc` fans them (`crates/telperion-core/src/pipeline/foliage/leaflet.rs`, `canopy/params.rs`). No parameter joins neighbours over part of their length (searched, not tried in `tune`).
- Cause in the plant: a palm leaf forms as one folded blade, and the segments come apart along the folds during growth. How deep the split goes is a property of the species. So the parameter is the depth of the split, or equally the share that stays joined.

## Acceptance Criteria

- **R1** One continuous parameter says how far neighbouring segments of a gathered leaf stay joined, from 0 (separate, as today) to nearly the whole length. At 0 every shipped preset's output is unchanged, byte for byte.
- **R2** The joined part is one closed surface: no gaps, no overlapping sheets, no flicker between neighbours, folded where the segments meet. It works for a fan of any arc and for a costapalmate leaf, whose stalk runs on into the blade.
- **R3** It holds at every detail level the renderers use, in the Studio, in three.js, in Unreal and in exported models, through the one pipeline. Far levels keep the blade's covered area.
- **R4** A palmate compound leaf (horse chestnut) stays separate at 0 and is unaffected.
- **R5** The parameter is described where the others are (`params.rs`, parameter docs, MCP), as a developmental property with its published range and sources.
- **R6** Species 173, 174 and 177 and the library's other fan palms get a sourced value. Stills beside photographs of the same part and season show one split blade; the quality check judges them again.
- **R7** Cost is measured: triangles and build time of a grown fan palm before and after.

## Boundaries

- No species branch and no separate palm leaf generator.
- Not here: skirts of dead leaves, fibre on the trunk, spines.
- The rows of the library species live on the branch `species/two-hundred`; the value is handed to the builder there.

## Decision Context

- 23 Dec 2026, host: built before 1.0, because one missing parameter stops every fan palm of the 200.
- The builder sends the host a one-page design (law, geometry, levels) before writing code, as AGENTS.md asks for a rule's design.

## Open Questions

- Whether the pleats (folds along the segments) already come from the leaf form's own fold, or need the same parameter to carry them.
