---
id: a-leaf-is-drawn-at-the-length-its-species-gives-it
title: A leaf is drawn at the length its species gives it
---

## Goal

`element.length` says how long a species' leaf is, and the tree carries leaves of that length. Today most are drawn much shorter: a whole leafy shoot is scaled down to fit the piece of twig it sits on, and its leaves shrink with it. A real plant does the opposite. A short piece of twig carries fewer leaves; the leaf keeps its size.

## Background, measured and read on 23 Dec 2026

- The quality check compared set and drawn length on 164 species: the median drawn leaf is under three quarters of the set length in 112, under half in 61, under a quarter in 23. Japanese black pine is set to 11.6 cm and drawn at 3.2 cm (sources: 7 to 13 cm); flowering dogwood 6.3 cm and 1.2 cm. It stands behind at least 19 refusals and doubts. The list is `leaf-length.txt` in that check's raw output.
- The cause as read in the code by the host, not yet proven by a run: `crates/telperion-core/src/pipeline/grow/foliage_pack.rs`, `fitted_scale`. It takes the length of twig a shoot gets (`cap / span_slots`) as the upper limit of the shoot's scale, and that one scale applies to axis and leaves alike.
- Raising `element.length` per species until the drawn length is right works on black pine, sage and dogwood, not in proportion, and it makes the parameter say something false.

## Acceptance Criteria

- **R1** A run proves the cause on three species before anything is changed.
- **R2** The median drawn length of mature leaves is within 10 % of the set length for every shipped preset and every library species, apart from what the model gives on purpose: sun and shade leaves, young leaves in spring, juvenile foliage. The existing metric `foliage_length_m` measures it.
- **R3** A short piece of twig carries fewer leaves or a shorter axis, never smaller leaves. The change is continuous: no jump when a twig passes a threshold length.
- **R4** Total leaf area stays what the model computes. Stated and measured before and after per preset: leaf area, leaves, placements, triangles, build time, memory.
- **R5** Shoots stay on their twig: none hangs past the end of its span further than a real shoot would, none floats.
- **R6** Before and after stills of all shipped presets and twelve library species (conifers with long and short needles, broad leaves, shrubs with tiny leaves, a compound leaf), whole tree and close up. The owner sees them before the merge.
- **R7** A test measures drawn against set length and fails on today's code.
- **R8** Renderers, three.js, Unreal and exports take it without changes of their own, or their changes are in the same pull request.

## Boundaries

- No species branch, no correction factor hidden in the presets.
- Preset values fitted by eye to the shrunken leaves may need a new value; each such change is listed with its reason.
- Out of scope: new leaf forms.

## Decision Context

- 23 Dec 2026, host: belongs before 1.0, because it changes nearly every tree and a later change would alter everyone's trees. AGENTS.md, "Generator evolution", allows such a change with evidence. The owner decides on the pictures.
- The builder first proves the cause and sends the host a design page with trial numbers; no full build before the answer.

## Open Questions

- How a shared shoot mesh carries fewer leaves on a short span: a cut axis per placement, a few meshes of different length, or shoots placed so that they need no scaling.
- How many library species need their other rows refitted afterwards.
