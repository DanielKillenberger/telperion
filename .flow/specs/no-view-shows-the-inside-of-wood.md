---
id: no-view-shows-the-inside-of-wood
title: No view shows the inside of wood
---

## Goal

Wherever the camera stands, wood looks solid: no view shows the hollow inside of a limb.

Who asked: the host, 29 Dec 2026, after a black hexagon stood in the Studio beside a beech that was growing.

## Background, measured on 30 Dec 2026

- The hexagon was the inside of a twig about ten centimetres before the camera, cut open by the near plane at 0.1 m. In one stopped scene of the Studio (European beech, seed 7, played from 20 to 25 years) only the near plane was changed: at 0.1 m the hexagon stands there, at 0.02 and 0.002 m the same twig runs whole through the picture, and at 1.5 m, the control, everything near is gone.
- Nothing kept the inside from being drawn: both faces of all wood were. Tubes went round one way and the flat ribbons of far twigs the other, so neither could be left out.
- A limb is drawn in pieces, and each piece had a lid at both ends, which an eye within the limb looked at.

## Acceptance Criteria

- **R1** An eye within a limb sees none of it, in the Studio's renderer and in the forest's, and a limb is as whole as before from outside: beside it, at its ends, and as a ribbon far off. A test that fails without the change.
- **R2** A limb six centimetres before the camera stays whole with the near plane a whole tree is looked at with. A test that fails at the old plane.
- **R3** Sawn, chopped and torn ends look closed from above, beside and below.
- **R4** Shadows are the same, and a far tree does not flicker more.

## Boundaries

- Where a limb passes within two centimetres of the camera, or half a metre in the landscape, whose own near plane stays, it still ends at the plane: one sees past it, not into it.
- Open: a stump in the forest is closed in bark, because the forest gives the colour of cut wood only to the face of a tree it fells itself.
- Depth keeps its direction. A reversed one would tell far surfaces apart better, but every pass would change.

## Decision Context

**Built, 30 Dec 2026.**
- Wood's back faces are not drawn. Ribbons, the near lids and the butt of a felled tree go round as the tubes do now, in the shaders and in the core's own reference. The shadow passes still draw both faces.
- A limb has lids at its own two ends, and where a tube goes on as a flat ribbon. Where that happens between two pieces the ribbon's piece draws the lid, since it alone knows its first stretch is flat (review rounds 1 and 2). The exported and far steps keep theirs, because two of their pieces may be coarse to different degrees.
- The lid at a tube's foot faced inward in every coarse mesh made from the curve: the wood levels of the C interface, which Unreal draws, and the far wood of our own forest. It faces out now. The full surface, which exports and three.js use, had its lids right. That broke the cut test of the C interface, whose bound compared the size of a half's opening with the whole's and was loose only because of the inward lids. Each half is now held, by direction, to what the whole tree leaves open on its side of the saw (host, 30 Dec 2026).
- The forest had never drawn an end on stout wood, and without back faces one saw through it: a sawn trunk or limb, a date palm's old leaf bases, and the tips of the two fantasy trees that are wider than any shoot. Each now closes in one more packed point just past its end, in bark, not in the colour of cut wood, which the forest gives only to a tree it fells itself. That point stays one under the ribs of the roots, which held a stump open that was sawn below their height, and the strip to it has the sides of the span it closes (review round 5). A palm's bases look like overlapping scales there, where they were open rings; the Studio draws them narrower, as before.
- A run whose frame is mirrored would show its far wall from within. No grown tree has one, whole or sawn: a core test asks the twelve trees of the catalogue at 1, 4 and 25 years and sawn at three heights. The bare bole of the drawing tests had one (+X by +Z is -Y, up a trunk that runs to +Y) and is put right; its values, view and shape stay.
- At a few hard bends one ring faces back along the span beside it: two twigs of a spruce of 25 years, ten frond stalks of a date palm. With and without back faces both look the same from outside, close up and at 1.2 and 3 m.
- The near plane of a whole tree is 0.02 m. The shaders already take two centimetres as the least distance.

**Measured.** Twelve views of a beech, an oak and a birch: pictures with and without back faces differ by less than half a pixel's worth of light in all. Nine of ten views of standing and felled forest trees likewise; in the tenth a limb is cut by the near plane. Over twelve frames of a slow glide at 15, 40 and 90 metres, as many pixels turn at 0.02 m as at 0.1 m, on the bare oak and on its stump. Through a lens of two degrees, which no page has, the stump at 90 m turns 8 % more.

**In the browser.** The Studio's scene of the hexagon, glided through in 110 frames with the built engine: the two twigs that pass right before the camera pass whole, and no black end shows. The landscape's live check passes with 256 trees, no errors and 16.7 ms between frames at the 95th percentile while it moves.
