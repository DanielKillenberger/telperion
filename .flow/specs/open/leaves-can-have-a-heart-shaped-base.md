---
id: leaves-can-have-a-heart-shaped-base
title: Leaves can have a heart-shaped base
---

## Goal
A leaf's blade can grow back past the point where its stalk joins, on both sides, and leave a notch there, as on lime and redbud. It is one row by degree, for simple and palmate leaves alike. On palmate leaves it also takes away the round knob at the stalk.

## Acceptance Criteria
- **R1.** One new leaf row, `cordation`: the share of the blade's whole length that lies behind the stalk's attachment. Bounds 0 to 0.3, default 0, wire number 526.
- **R2.** At 0 every leaf is today's to the byte: mesh, mask, baked picture, wire apart from the new value. Shown by comparing two builds in a test, no digest.
- **R3.** At 0.15 a simple leaf and a palmate leaf each have a notch 0.12 to 0.17 deep, measured on the drawn outline, with the stalk ending at its top. The test fails without the change.
- **R4.** On a palmate leaf the knob is gone from 0.03 on, and shrinks by degree before that, so a nearly straight base without a knob can be reached.
- **R5.** The leaf changes by degree along the row: no step of 0.002 changes more than 2 % of its area. The drawn notch opens from the first hundredths of the row, not only from 0.06.
- **R6.** The mask in the shader and the CPU law agree on notched leaves, in the existing comparison.
- **R7.** No extra triangles at any value, and no larger baked picture or uniform.
- **R8.** The stalk meets the blade at the notch's top on flat and on curled leaves.
- **R9.** An appressed scale fades the notch as it fades lobes and teeth; needles and cards have none.
- **R10.** The leaf's width stays within 3 % of its own along the row, simple and palmate.
- **R11.** Far levels: the leaf area lost at the coarsest level is no more than 2 points above the same leaf's at 0, measured in the engine; if that cannot hold without triangles, the number is written down and brought to the host.

## Boundaries
- No shipped start or library tree gets a value here. No species branch.
- Out: blades grown together behind the stalk (peltate), overlapping basal lobes, unequal halves (elm, and lime by a little), a second row for how wide the notch opens.
- The knob stays on palmate leaves whose value is 0.

## Decision Context
**Cause.** The margin beside the stalk goes on growing backwards after the stalk's attachment is set. The row is how far, not a notch cut to a drawn shape. Existing rows cannot make it: of 180,000 random leaves drawn with the outline law, none has blade beside and below the stalk's end. The knob is a fixed disc in `boundary` that bridges the stalk's end to where the main veins meet.

**Where it sits.**
- The blade keeps its grid from 0 to 1 and slides down the stalk by `cordation * length`; the stalk reaches up to the attachment. Today the blade starts exactly where the stalk ends (`Lamina.base`, `build_element`), so nothing can lie behind it.
- The notch is cut in the outline law, `margin.rs` and its copy `leaf_bake.wgsl`. On a simple leaf, below the attachment each half has an inner and an outer edge. On a palmate leaf the veins' meeting point moves to the attachment, the edge behind the last vein stays out, then falls to nothing at the stalk, and the disc fades.
- It must also switch the mask on (`carrier`, `cuts`, `cut_blade`): a leaf without lobes, rays or teeth has no mask today.
- The mask does not cut the stalk: its vertices keep coordinate 0, which is never cut.
- The outline goes from 10 to 11 values (12 with roundness). The bake's input has 24 floats and uses 22, so it does not grow. The value passes through the materials' inputs, both forest wires, the studio wire, wasm and the browser core.

**Tried on a standalone copy of the law** (numbers from that copy, not the engine):
- At 0: 0 of 2,000,000 random places differ, to the bit.
- Six leaves (two simple, redbud, plane, sweetgum, fig) from 0 to 0.3: hearts on the simple ones and redbud, and the knob goes on plane, sweetgum and fig. The largest change in a 0.002 step is 1.6 % of the leaf.
- The mesh starts in a point, so its first strip clips the lobes' lowest corners: at most 3.3 % of the leaf with 4 sections, 0.9 % with 6, 0.4 % with 8, for values from 0.1.

**Known weak spots of that trial, to settle in the build:**
- On an entire leaf the mask itself fades in up to 0.1, so the notch hardly opens before about 0.06 to 0.1. It needs a steeper fade-in for this row, still within R5.
- The redbud grows broader as its veins' meeting point moves down (area +25 % at 0.1) and touches the mesh's side. The width has to be held (R10).
- Palmate lobes end above the blade's end at large values (0.10 above it at 0.3 on redbud, 0.17 to 0.21 on plane, sweetgum and fig), so the notch is shallower than the row says. R3 pins 0.15 only.
- Far meshes keep few sections. With the first one at a quarter of the length the leaf loses 4 to 7 % at 0.1, against 0.2 to 2.4 % today on palmate leaves. Not looked at in the engine.

**Photographs.** Depth is the lowest point of each basal lobe behind the attachment, along the midrib, as a share of the whole blade. Read by eye, about 0.01 either way on the flat scans. All from Wikimedia Commons.

| Leaf | Left / right | Source |
|---|---|---|
| Lime, flat scan | 0.16 / 0.17 | 2020 year. Herbarium. Tilia cordata. img-001.jpg, CC BY-SA 4.0 |
| Lime, flat scan | 0.13 / 0.12 | same series, img-005 |
| Lime, flat scan | 0.14 / 0.15 | same series, img-009 |
| Lime, flat scan | 0.15 / 0.17 | same series, img-013 |
| Redbud, flat scan | 0.09 / 0.09 | Cercis Canadensis Leaf.png, CC BY-SA 3.0 |
| Plane, flat leaf | 0.16 / 0.15 | Ahornblaettrige platane.jpg, CC BY-SA 3.0 |
| Plane, on the tree | 0.02 / 0.00 | London Plane leaf July.jpg, CC BY-SA 4.0 |

The plane varies from straight to clearly notched. Lime rests on four sheets of one series, redbud on one flat leaf. Sycamore, katsura and catalpa are not measured.

**Decided by the host, 29 Dec 2026.** `length` includes the basal lobes. The maximum is 0.3. A notch deeper than its stalk is long is allowed. The knob stays at 0, so R2 holds, and is gone by 0.03. The width is held while the veins' meeting point moves down.

## Open Questions
None.
