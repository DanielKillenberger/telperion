---
id: exported-legendary-trees-keep-their-leaf-colours
title: Exported legendary trees keep their leaf colours
after: [exported-models-have-flower-stalks]
---

# Exported legendary trees keep their leaf colours

## Goal

A GLB of Laurelin or Telperion shows the leaves in the colours the tree has in Studio. Today they come out dark brown.

Cause, read in the code at 1ed4ee77c: `crates/telperion-export/src/lib.rs` fills the scene with `material: family.material`, the natural rows, and `materials()` writes `leaf_front_*` from it. The colours that Studio draws stand in the `/supernatural/material` rows, which lie over the natural ones while the group is on. For Laurelin the file gets 0.021, 0.0158, 0.0067 (brown) where Studio draws 0.031, 0.16, 0.013 (green); for Telperion the same brown where Studio draws 0.003, 0.032, 0.016 (dark green). The flower stalks had the same fault and read the laid-over rows since `exported-models-have-flower-stalks`.

Found by the builder of that spec, 24 Dec 2026; named for 1.0 by the host the same day.

## Acceptance Criteria

- **R1:** Every colour and roughness the export writes comes from the rows as the tree is drawn, with the legendary group laid over the natural rows. A test exports Laurelin and Telperion and compares each material with those rows; it fails on the base.
- **R2:** The export and the renderer read the laid-over rows through the same function in the core, not a second copy of the rule.
- **R3:** A tree with the legendary group off exports byte for byte as before, shown for every shipped preset without it.
- **R4:** A picture of both trees loaded in three.js beside Studio's picture, looked at by the builder.

## Boundaries

- The mirror under Telperion's leaf and along Laurelin's leaf edge (`backReflectance`, `marginReflectance`) and the glow of the flowers are not part of this. A two-sided glTF material has one colour for both faces, so the mirror needs a design of its own. Name what is still missing in the pull request.
- An exported fruit scales its petals and its skin by the same number. That is a separate finding and is not repaired here.

## Decision Context

- One material per leaf stays: splitting the leaf into two one-sided faces would double the leaf triangles of every export.

## Open Questions

- None.
