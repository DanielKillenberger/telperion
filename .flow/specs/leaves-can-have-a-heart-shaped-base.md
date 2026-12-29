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
- **R5.** The leaf changes by degree along the row: no step of 0.002 changes more than 2 % of its area; in the first hundredth, where the notch opens, leaves of very little area may reach 2.9 % (host, 29 Dec 2026). The drawn notch opens from the first hundredths of the row, not only from 0.06.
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

**The first hundredth, decided by the host, 29 Dec 2026.** The notch goes on opening at 0.01. On leaves of very little area that alone changes 2.0 to 2.5 % in one step, and with the base growing broad 2.9 % at worst (`widestAt` 0.95, `baseFullness` 8, `tipSharpness` 8). Opened over two hundredths it would be 2.0 % at most, and the notch would come at 0.02. The 2 % of R5 was meant for leaves a tree could bear.

**Built, 29 Dec 2026.**
- At 0 all 30 shipped leaves keep their mesh, picture, area and triangles (R2).
- The coarsest level needs no triangles. A notched leaf keeps the one middle section whose mesh draws the most leaf. The test holds R11 at 8 sections on an entire leaf, a toothed lime, a redbud and a plane (host, 29 Dec 2026). Measured from 3 to 14 sections, as points lost beyond the leaf at 0:
  - Toothed and palmate leaves lose at most 1.5, but for the plane at 4 sections (2.1).
  - An entire leaf loses up to 4.3 with 3 to 7 sections, 5.8 with a full base (`baseFullness` 0.25) at 4, and 9.7 with its widest place at 0.3 at 4. At 8 sections one with a full base loses 2.9, at 9 2.1, and from 10 on all are under 2.
  - A leaf with a pointed base grows broad and then loses what a broad leaf does, about 24 to 26 % in all. That is 8 points more than its pointed self at `baseFullness` 1.3 and 21 at 2.5. A second test holds it to a broad leaf without a notch, within 2 points.
- A pointed base grows broad with the notch (host, 29 Dec 2026): below its widest place the leaf goes from its own fullness to one of 0.5, all the way at 0.06, later on a leaf that gains much area by it, and runs on into the lobes without a corner. A base fuller than 0.5 stays as it is. From 0.01 on no step of 0.002 changes a leaf by 2 %, the most pointed the rows take among them.
- The module for the web has a ceiling of 2,000,000 bytes. The row brings it from 1,992,248 to 1,998,362, and to 1,912,191 on master with the smaller engine; one part of the outline law is kept as a single copy for that.
- The comparison of shader and CPU never looked at the base of a leaf. A grid of 128 places over the base now does (R6).
- The edge of a leaf without teeth or lobes is not cut at all; the row turns the cut on within its first hundredth. A lime with teeth of 0.03 stands half way, and that half state draws it a small drip tip. The row takes the tip away, as deeper teeth or none do.

- The stalk ends on the mesh, which runs straight between its sections, not on the curve they stand for. A leaflet of a compound leaf stands on its stalk by its notch. On a curled leaf that end lies out of the stalk's plane, and the rachis and the leaflets' stalks start from there.
- Where a palmate leaf is cut to its stalk, a neck no wider than a vein holds its veins on it, from the first value on.

**Known weak spots.**
- Leaflets joined to each other (`leafletJoin` above 0) still stand on the bottom of their lobes. Moved to the notch, their far levels break. A known gap with a spec of its own (host, 29 Dec 2026).
- At 0.3 the notch of a palmate leaf is about 0.16 to 0.20 deep, less than the row says.
- How far apart the two lobes hang, and how open the notch is, follow from the leaf's width. No row sets them.
- With a `baseFullness` near its most, 8, the base is a neck before it is broad: up to 0.04 with the widest place at 0.4, up to about 0.2 with it at 0.95.
- With few sections the first strip of the mesh clips the lobes' lowest corners.
- A drip tip needs a row of its own. The lime's was never one (host, 29 Dec 2026: filed apart).
- The renderer tilts and stretches each leaf a little by itself, about the blade's lowest place, which was the stalk's end. On a notched leaf that is the bottom of the lobes, so the notch moves off the stalk's end. The mesh is right (R8). Drawn, it was not seen on the leaves looked at up to 0.15, and was about a twentieth of the leaf's length at 0.3.
- A single leaf seen close may be drawn at a level without its stalk, since the choice of level weighs only the blade. It was so before.

## Open Questions
None.
