---
id: moss-on-bark-follows-the-species-and-its-site
title: Moss on bark follows the species and its site
---

## Goal

Every species gets green moss on the foot of its trunk, a savanna acacia included, because the bark shader draws it with no species value. Moss becomes a parameter: how readily moss grows on this bark where the plant lives, from none (dry, sunny sites; bark that sheds) to a thick cover (damp, shaded sites).

Checked: `bark_weathering_eval` in `crates/telperion-materials/src/shaders/material_math.wgsl` computes `moss_mask` from height, shade, upward facing, valleys, noise and bark roughness; no moss strength enters it. The trial on `trial/shared-causes` (4f95bd2cb) saw moss on an acacia whose shared bark weathering values are all 0, and found that only `barkRoughness` 0 removes it.

## Acceptance Criteria

- **R1:** One surface parameter sets how much moss the bark carries. At 0 no moss is drawn at any height, on any side, and the bark keeps its roughness and its other weathering.
- **R2:** The change is by degree: a test shows moss cover rising with the value.
- **R3:** Every place that draws the bark takes the parameter: Studio and render package, three.js, exported models and Unreal. A place that cannot yet is named in the pull request, never silently left out. An existing related value in the FFI (`bark_moss_strength`) is reused or replaced, not doubled.
- **R4:** The built-in presets keep today's look unless a still shows the moss was wrong for the species; each such change is shown before and after.
- **R5:** The parameter is described for the MCP server and the README with the same words.
- **R6:** Stills of the umbrella thorn acacia (no moss) and of one woodland tree (moss kept), trunk foot near.

## Boundaries

No change to lichen, soil splash or runoff beyond what R1 needs. No change of species values in `species/two-hundred`; the species builder sets them afterwards. No climate model: the value stands for the species at its usual site.

## Decision Context

The owner judged six species on 23 Dec 2026 and refused five, bark, trunk and roots among the reasons. Species cannot be repaired one by one while the shader paints the same green foot on all of them. The generator reaches a goal through parameters, never through a species branch.

Settled with the host on 23 Dec 2026, before the build:

- The scale is 0 to 1 with today's look at 0.5, not at 1, so a damp woodland tree can be mossier than any is today. One law without a branch.
- A family that does not state the row has 0.5, saved library trees included. The species builder sets the row where a species needs another value.
- `bark_weathering_eval` keeps its arguments, so Unreal's cooked bark still compiles. `M_TelperionDefaultBark.uasset` needs one recook before a release; the desktop does it.
- The FFI's `bark_moss_strength` carries this value instead of the larger of the orientation and lichen strengths, which no material read.

## Open Questions

None.
