---
id: plants-near-the-eye-are-drawn-from-curves
title: Plants near the eye are drawn from curves
---

## Goal

Grass, reeds and ferns near the eye show straight pieces and flat fronds, because each kind is one fixed mesh: a blade has three pieces at any distance, a frond four flat lappets. The owner's goal: one rule for all parts, detail made only where a view needs it, no separate path per organ. A blade or a frond becomes a curve with a width along it and a fold across it. Its points come from the error in pixels on screen and slide, as the trunks' corners do.

## Acceptance Criteria

- **R1** [host] In every picture the drawn middle line of a blade, a frond or a leaflet lies within half a pixel of its curve at 2560x1440, checked on the points the card made.
- **R2** [host] As the eye comes nearer no point jumps: a new one starts on the line that was drawn and slides to its place. Tested as the trunks' corners are, with steps of the eye.
- **R3** [host] A frond gets leaflets as it comes near, each growing out of the midrib from length zero, and far away it is one blade as wide as its leaflets reach. A fern at 0.5 m, 1 m, 3 m and 10 m, before and after, looked at; the creek camera passes plants that close.
- **R4** [host] The frond's outline and its pairs of leaflets come from the engine's own male fern, read once as points, not from numbers in a mesh file.
- **R5** [host] One code counts, places and writes the points of wood and of plants. A blade is another cross-section of it, not another chain. The three plant meshes and their pipeline's fixed vertices are deleted.
- **R6** [host] Plants out of view or past their reach cost no triangle.
- **R7** [host] Triangles and frame time on the creek at 2560x1440, before and after on the same MacBook, no worse than before, and the card's memory with them.
- **R8** [host] In still air no plant changes by itself while the eye walks, in the creek walk's pictures; in wind plants sway as before.
- **R9** [host] No plant stands on bare stone, and every foot is at or just below the ground (asked for on 30 Dec 2026, from the pictures).

## Boundaries

- Where plants stand, their colours, light and sway stay, but for R9.
- Stones stay a mesh. Plants cast no more shadow than today.
- The engine's own ground ferns are other specs: `ferns-are-tree-ferns-without-a-trunk`, `far-leaflets-of-a-ground-fern-merge`.

## Decision Context

### Today, counted

The page's own floor of 1,024 trees has 105,000 tufts, 13,487 ferns and 11,000 reeds. On paper, over 19 places of the creek walk at 2560x1440, all in view and within the distance they fade at:

| | Mean | Most |
|---|---|---|
| Plants in view and in reach | 7,000 | 10,400 |
| Their triangles as they are | 0.19 M | 0.29 M |
| Triangles sent to the card, wherever the eye looks | 3.55 M | 3.55 M |
| Plants whose drawn line is off by more than half a pixel | 3,600 | 4,100 |
| The most it is off | 25 px | 60 px |
| Triangles from curves, half a pixel, with leaflets | 0.48 M | 0.59 M |

So the finer plants should take about a seventh of the triangles the page sends now, because it sends all 129,000 whatever is seen. Not measured: what these cost in milliseconds now. The unseen ones cost corners, not pixels.

The estimate takes one middling curve a kind, a fold from four pixels of width on, and one pair of leaflets for each six pixels of a frond, 18 at most. The build counts it on the card.

### Can the code that draws wood from curves serve?

Read in `curve_arena` and `forest_curve.wgsl`, not tried.

Serves as it is:
- Points once in a page, and jobs that name a run of them and a row to place it by. Two rows can name one run.
- Count, scan, write: every piece says how many corners it needs, a sum gives it its place, one indirect draw follows. Room that grows by what the card reports.
- Leaving out what the view does not hold.
- Another kind of job beside the wood's: the gathered twigs (`twigs.rs`) are one already.

Does not serve yet:
- **The section** is a closed ring, or for thin wood a strip that turns to the eye. A blade has a side of its own and a fold: an open section of two or three corners. A point already carries the two directions it needs.
- **Rings between two points lie on the straight line between them**, so more of them make no curve rounder. They must lie on the curve through the neighbours. That would help limbs too, but changes their look and is left out here.
- **The row that places a tree** is 240 bytes. For 129,000 plants that is 31 MB; the plants' own 32 bytes do.
- **The written corner speaks of bark.** A plant's needs how far up it is, its shade and its plant. The same 44 bytes hold that; plants get an output of their own, as near trees and standing groups have, drawn by the floor's shading.

So: yes, with a new section and points on the curve, and no second chain.

### How a blade gets its points

The curve goes through three knots or more, by the same rule at any distance. The pieces of a blade have one length, by how much the curve bends and how many pixels a metre spans, and a last short one closes on the tip. As the eye nears, the points slide down the curve and a new one leaves the tip. Doubling the pieces, as the trunks' sides do, was built first and took 1.02 M triangles for grass and reeds where this takes 0.34 to 0.54 M.

- The drawn middle line may lie 0.35 pixels off in the middle of the view, which is half a pixel in its corners. An edge counts a third as much.
- A metre's pixels go by the nearest the curve itself can come to the eye, not by its two ends, and by where the wind may carry it. A blade takes 16,384 pieces at most, for a count holds no more triangles; only a long lens against a leaf comes there.
- The wind's bend is added to the blade's own, for the wind may bend it the way it bends. It counts by the strongest gust, so that a gust changes no count. What hangs below the plant's foot sways the other way, by up to 2.2 cm: a stop at the foot's height put a corner into the frond (review, 30 Dec 2026).
- The fold comes in from one pixel of depth on.
- Every choice is by distance alone, so standing still changes nothing and turning the head changes nothing but which blades are left out.

### The frond and its leaflets

The fern is the engine's male fern at its smaller growth (`male-fern.json`, the parameters), grown and read once as points (`male-fern.bin`, 15 KB). A test grows it again and refuses a file that differs. The dead fronds are left out, and a midrib is a curve through five of its points, within 3 cm of the grown one. The fold of a far frond is a guess, not read from the grown fern.

Far away a frond is one blade as wide as its leaflets reach. Once every second pair would stand 8 pixels from the next, some 9 m off, those pairs grow out of the midrib along that blade, each leaflet as wide as two, and then the blade draws in to the midrib and leaves them standing; then the pairs between grow from no length while the others narrow. A step before these, with a fourth of the pairs, was built and taken out: its leaflets were as wide as long, and the fern read as a round-leaved plant. The whole plant goes by one distance.

### Beds

Plants stand in beds of 8 m, and a picture draws the beds it holds, those side by side as one run. A run of neighbouring plants is one job of the curve code too: thousands of jobs a picture, each piece searching for its own, are the likeliest thing to go wrong (host).

### Order of the build

1. Leaving out unseen plants, measured by itself.
2. The curve's points, for tufts and reeds, with the count on the card against the table above.
3. The frond and its leaflets.
4. The old meshes deleted; creek measurement; films.

Stop after 2 and tell the host if the triangles are over 0.6 M or the frame is slower.

### Measured

The creek walk on the MacBook at 2560x1440, two walks of 660 pictures each:

| | Time a picture | Triangles sent | Card's memory |
|---|---|---|---|
| Before | 87.9 to 88.1 ms | 28.02 M | 3,924 to 3,926 MB |
| Unseen plants left out | 85.3 to 85.5 ms | 23.87 M | 3,899 to 3,957 MB |
| Grass and reeds from curves | 85.7 to 85.9 ms | 24.04 M | 3,940 to 3,983 MB |
| Ferns too | 85.9 to 86.0 ms | 24.10 M | 3,976 to 3,986 MB |

The card holds some 50 to 80 MB more, up to 2 %: the points of the blades in view, which the old plants had no need of, each being one mesh drawn many times.

The card's own count of the floor's triangles at 12 places of the walk, on another machine at the same size: grass 0.23 to 0.36 M, ferns 0.10 to 0.50 M, reeds up to 0.05 M, together 0.61 M in the mean and 0.85 M at most. The old floor sent 3.55 M in every picture. The most is over the stop of 0.6 M, where some ten ferns stand close with all their leaflets; it stands because the frame is faster than before (host, 30 Dec 2026).

The creek walk was filmed at 30 pictures a second, before and after, for 255 pictures in still air and 5 seconds in wind. No picture differs from the one before it by more than its neighbours do, but for 2 %, along the near plants and along the far bank. The jump test also runs with the strongest gust, where it found a fault: a leaflet that had just come was pulled long by the wind. The wind now bends as much of a leaflet as has come.

The new fern is lower than the old one, which stood on tall stalks, so the far bank shows more light grass between its ferns.

### Feet in the air

Blades by the creek seemed to end in a cut foot before a big stone. Counted over the whole floor: 3,193 tufts, 456 ferns and 1,608 reeds stood where a stone lies, so that their blades came up through it. Stones and plants were scattered without knowing of each other. Two thirds of the new fern's fronds also began above the ground, by up to 10 cm, for they leave the stock some way up; the old fern had stood 5 cm deep. Now no plant is set where a stone lies over the ground at one of its blades' feet; all others keep their place. A plant goes as deep as the lowest ground about its foot, as the stones did, and the fern stands 5 cm deep again.

A fern stood upright on a slope, so its low fronds dipped into the hill and 6,199 of 169,403 came out again away from their plant, where the shallower fern had 2,513. A fern now leans with the ground under it (host, 30 Dec 2026): 725 do. A plant's lean is a tilt by its angle, as it was always written down, where the shader had only sheared it; the slope across a fern may be up to 15 %, so that ferns on one hill do not all face one way (at 8 % it was 254, and they looked alike). Two things follow. What hangs downhill of its foot sways the other way by more, at the page's strongest wind by up to 3 cm for half the ferns and 17 cm for the steepest one. And grass and reeds lean as a whole, their feet too, by up to 10 degrees, and stand up to 3 cm deeper for it.

## Open Questions

None. Whether limbs get points on their curve is a spec of its own, `limbs-lie-on-their-curve`, a draft.
