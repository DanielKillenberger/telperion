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

## Boundaries

- Where plants stand, their colours, light and sway stay.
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

- The number of pieces is a real number, `sqrt(bend · pixels a metre / (8 · half a pixel))`, and doubles as the trunks' sides do. New points start on the drawn line and slide to the curve.
- The fold comes in by its depth in pixels, from none.
- A frond's leaflet is the same kind of curve, starting on the midrib. Pairs double too, and a new pair grows from zero length while its neighbours narrow, so that the frond keeps the area it covers.
- Every choice is by distance alone, so standing still changes nothing and turning the head changes nothing.

### Beds

Plants stand in beds of 8 m, and a picture draws the beds it holds, those side by side as one run. A run of neighbouring plants is one job of the curve code too: thousands of jobs a picture, each piece searching for its own, are the likeliest thing to go wrong (host).

### Order of the build

1. Leaving out unseen plants, measured by itself.
2. The curve's points, for tufts and reeds, with the count on the card against the table above.
3. The frond and its leaflets.
4. The old meshes deleted; creek measurement; films.

Stop after 2 and tell the host if the triangles are over 0.6 M or the frame is slower.

## Open Questions

- **Do limbs get points on their curve too?** A spec of its own, a draft first, with how far a limb's line is off today in pixels (host).
