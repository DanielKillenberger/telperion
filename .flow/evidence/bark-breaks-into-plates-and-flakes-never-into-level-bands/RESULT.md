# Bark breaks into plates and flakes: what was measured

28 Dec 2026, trees without a crown. "Before" is master at f002b7381, "after" this branch before it joined later masters.

## Bands (R1, R2)

How far the cracks at one height agree with themselves around the stem, between lines a few plates apart (`cpu/levels.rs`): 0.077 to 0.129 before, 0.012 to 0.022 after, on seven cracked barks. Photographs read 0.02 at most, 0.03 is the test's bar. No plate is pressed to less than 1/1.4 of its length or drawn out past 1/0.56 of it.

## Looks (R4)

Seven barks beside a photograph at noon and under a low sun, and the twelve shipped trunks, each viewed at full size.

- Western hemlock, black walnut, Scots pine, Oregon white oak, weeping willow: the level rows are gone; plates break at heights of their own.
- London plane: equal to the picture the owner accepted (mean difference below 2 in a million).
- Birch, beech, cherry, maple, date palm, Ordinary: the same bark, single marks elsewhere. Birch bark bends less in waves.
- Norway spruce: the same grey bark and ridges, straighter: the waves that bent them all at one height are gone.
- Redwood: the same strips, colours and torn ends, each strip elsewhere (accepted by the host).
- English oak: the bark is mended, but a straight level edge crosses its lower trunk, before and after at the same place. It is an edge in the wood's surface with a smear under it, not the bark's pattern. The London plane shows the same edge 1.9 m up, before and after: at a small bend the trunk's surface folds over itself. Its own spec, `a-trunk-s-bark-never-folds-over-itself-at-a-bend`.
- Laurelin and Telperion: smeared arcs on the ridges of the root foot, before and after. Open, with the ridged bark spec.

## Distance and motion (R5)

Pairs of stills a five-hundredth of the distance apart, the nearer one shrunk back onto the other. Left over is shimmer.

| | 1 m | 2 m | 4 m | 8 m | 16 m |
|---|---|---|---|---|---|
| hemlock, before | 0.0027 | 0.0024 | 0.0021 | 0.0021 | 0.0020 |
| hemlock, after | 0.0028 | 0.0024 | 0.0022 | 0.0023 | 0.0023 |
| plane, before (it shed nothing) | 0.0025 | 0.0023 | 0.0021 | 0.0026 | 0.0024 |
| plane, after | 0.0026 | 0.0026 | 0.0025 | 0.0033 | 0.0027 |

The mean colour of the middle of the trunk moves from 0.258 to 0.273 on the hemlock and from 0.613 to 0.617 on the plane between 1 and 8 m: no jump. At 16 m the window also holds sky and limbs.

- **three.js:** plane and hemlock bark drawn near and far in WebGL, the plane near in WebGPU too: the same plates and flakes, no seam. In motion, WebGL on a software renderer, distances from the bark, the same measure:

| three.js | 1 m | 2 m | 4 m | 8 m | 16 m |
|---|---|---|---|---|---|
| hemlock, before | 0.0024 | 0.0023 | 0.0032 | 0.0018 | 0.0025 |
| hemlock, after | 0.0022 | 0.0021 | 0.0025 | 0.0019 | 0.0027 |
| plane, before (it shed nothing) | 0.0024 | 0.0021 | 0.0021 | 0.0022 | 0.0020 |
| plane, after | 0.0023 | 0.0022 | 0.0022 | 0.0022 | 0.0024 |

  Between 1 and 8 m the mean colour moves from 0.100 to 0.093 on the hemlock and from 0.668 to 0.674 on the plane. Motion in WebGPU was not measured.

- **Exported model (GLB):** carries one plain bark colour and roughness and no pattern, so nothing changes there.
- **Unreal:** source changed (graph 6.0), not recooked and not looked at.

## A seam the drawing tests found

On the card the map did not close at its edge: the height jumped by 0.13 there, because a card may divide 10 by 10 to just under 1 and the first column past the edge was taken for one of the map before. In whole numbers the jump is 0.00001. The stills were drawn again: a narrow upright strip changes on each trunk, at most 0.5 % of a picture, and nothing on the accepted plane. The times and the motion above were taken before this repair, which changes only how the map is baked. The CPU's map, which three.js draws, never had the seam.

## Cost at 1440p, trunk filling the picture (R6)

Median of three rounds in turn, ms a frame.

| | before | after |
|---|---|---|
| western hemlock | 9.63 | 9.67 (+0.5 %) |
| London plane, flakes | 4.48, shed nothing | 6.54 (+46 %) |
| the same plane with curl 1, paper | 7.95 | 7.79 (-2 %) |

Bark that sheds costs what shedding cost before; the plane now sheds, so it pays it. A tree without shedding pays nothing.
