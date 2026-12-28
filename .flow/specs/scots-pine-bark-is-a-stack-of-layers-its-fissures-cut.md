---
id: scots-pine-bark-is-a-stack-of-layers-its-fissures-cut
title: "Scots pine bark is a stack of layers its fissures cut"
after: [bark-breaks-into-plates-and-flakes-never-into-level-bands]
---

# Scots pine bark is a stack of layers its fissures cut

## Goal

The first bark of `ridged-bark-is-as-convincing-as-the-plane-s-flakes`, which stays open for the hemlock, the spruce, the oak and the walnut. The owner on 28 Dec 2026: "Scots pine reference feeels close to pane tree in away but the relief we implemented doesn't look good."

Dead bark is a stack of thin layers. Flakes fall from its faces, each in a year of its own, and a fissure cuts through the whole stack, so its walls show the layers' edges one under another. The old bark drew both as one rounded cushion.

## Acceptance Criteria

- **R1** On a trunk that both sheds and furrows, flakes with curved edges overlap on the faces and end at the fissures. The walls are the cut edges of layers, greyer and darker the deeper they lie, never ochre.
- **R2** Breaks across a plate are few and shallow, never level slots with square ends.
- **R3** Fresh ochre is rare on every seed: about a tenth of the faces near the ground. The upper trunk is orange by the rows that already age bark by height.
- **R4** Faces carry a fine grain with its true slope, seen at 0.9 m and gone at 2.5 m.
- **R5** The look comes in by degree with furrow, shedding and curl, on every tree alike. A tree at a furrow of 0.19 is a real bark. London plane, dawn redwood, silver birch and European beech draw the same bytes as before.
- **R6** The Studio's tree, the forest's farther trees and the three.js material draw it from one source. A trunk too far off for its flakes to be told apart keeps their mean colour.
- **R7** The cost of a trunk that fills 2560 × 1440 is measured beside the old pine and the plane, and so is a wood of pines with most trunks far away. The host decides on the number.

## Boundaries

- No image textures, no species branch, no new row.
- The way furrows narrow shut where the map's two sides meet acts on layered bark alone. Whether other barks take it is decided bark by bark.
- Unreal draws the pine's old shedding over the new map until its materials are baked again for 0.7.0. The sampler on the CPU that lifts its mesh joins the charts as that material does, so it learns the new join then too.

## Decision Context

- **Two causes of depth (host, 28 Dec 2026).** On a face the flakes say which lies on top; on a wall the fissure's depth cuts through the same stack.
- **The map holds fissures alone** for layered bark, and the shader draws layers and flakes over it. In between, the map is the mix of both.
- **A pipeline of its own.** Carrying the layers made the plane's shader slower though it drew none of them, so in the Studio only layered bark compiles them. A forest draws all its wood by the layered shader as soon as one tree in it sheds, as it did with the shedding one: one more variant would add a compile for a cost nobody has measured.
- **One skin a pixel where limbs meet.** Two copies of the layered skin passed the limit on inlined shader size and added about four seconds to a first start. Each pixel now shows the limb or its bearer, and they meet along a wandering edge. Mixed, their layers would ghost.
- **How rare the ochre is follows `barkShedding`**: the more a bark sheds, the more of it is fresh.
