---
id: joined-leaflets-stand-on-their-notch
title: Joined leaflets stand on their notch
after: [leaves-can-have-a-heart-shaped-base]
---

## Goal

A leaflet with a heart-shaped base stands on its stalk by its notch, also where the leaflets are joined at their bases (`leafletJoin` above 0). Today joined leaflets stand on the bottom of their lobes, and separate ones on their notch. So a leaf changes at once, by up to 0.3 of a leaflet's length, as the join begins.

Who asked: the host, 29 Dec 2026, as a known gap of the heart-shaped base.

## Acceptance Criteria

- **R1** With `cordation` from 0 to 0.3 a joined leaflet's notch stands on its station, as a separate one's does, on flat and on curled leaves.
- **R2** Between no join and the least join no place on the leaf moves by a visible step. The build says how much is left.
- **R3** At no level does a corner stand outside the reach of the finest level by more than that level's own deviation. A test covers joins from 0.002 up and `cordation` up to 0.3.
- **R4** At `cordation` 0 a joined leaf stays as it is, to the byte.

## Boundaries

- No shipped tree has joined leaflets with a notch. None gets one here.

## Decision Context

**Decided by the host, 30 Dec 2026:** neighbours are joined only from the notch on. "Each lobe stays free behind its station; the join keeps its meaning and only the origin moves."

**Built, 30 Dec 2026.**
- The sheet measures each blade from its notch, and has a row there and at the fork. The join is still a share of the whole blade from its base, so one that ends before the notch joins nothing: the leaf is then its separate leaflets.
- The seam closes by degree past the notch, over as much of the blade as lies behind the stalk, a tenth of it at most. Closed at once, the full-width blades of a fan would be drawn in to a point there the moment the join passes the notch. The builder's choice, confirmed by the host.
- The notch stays cut at every join, where it had faded over the first tenth. Teeth and lobes of the margin fade as before, counted from the notch.
- The cut that makes the notch would also cut holes in the closed part: a seam was said to lie at 0.75 across the blade, and the outline is narrower than that near the notch and the tip. A seam now lies at 0.75 of the outline's own width there.
- The leaf's area is what the notch leaves of the sheet itself.
- A far sector starts at the stations.

**R1.** At `cordation` 0, 0.04, 0.15 and 0.3, joins of 0.002, 0.1 and 0.5, flat and curled: every notch within a thousandth of a leaflet's length of its station.

**R2, what is left of the step.** With a notch nothing: no corner moves. Without one 0.0008 of a leaflet's length, as before. Later, a hundredth of either row moves no corner by more than 0.045 of a leaflet's length, as much as it does for separate leaflets.

**No holes.** Drawn by the native renderer at notches of 0, 0.15 and 0.3 and joins from 0.05 to 0.85, the closed part is whole. A test asks the same of the CPU's outline.

**R3.** 400 random leaves with joins from 0.002 and a notch up to 0.3 on every third, as built and as drawn, and the windmill palm: none strays, and none states more than its own reach. The old jump to 1.85 m came from the sectors, which the far-levels change cured.

**R4.** 1,200 random leaves without a notch, in fronds and on petioles, with entire, toothed and lobed margins, are the same to the byte with and without the notch's code.

**Known weak spots.**
- Joined far past the notch, the free lobes stand round the stalk as a ruffle in front of the sheet. That follows from the decision; no plant was looked at for it.
- The renderer lets each separate blade droop and stir on its own and holds a joined leaf stiff. Without a notch that changes at the least join, as before. With one it changes where the blades first touch: at twice the notch, or a tenth past it if that is less. No leaf corner of the built leaf moves there, but the drawn one does.
- Where `scatter` or `sizeVariation` is above 0, joined leaflets hang by draws that separate ones do not have. That step is as old as the join and stays.
- A drip tip fades over the join's first tenth past the notch, as it does without one. Half faded, the leaf is counted up to 1.5 % smaller than it is drawn, for the count goes straight from whole to gone.
- `joined.rs` is about 510 lines long, past the 400 the repository asks for; it was 454.

**Follow-up:** split `joined.rs`, by a change that only moves code: the fan (`Row`, `Fan`, `Finger`) into a file of its own (host, 30 Dec 2026: not in this change).

**With the drip tip, 30 Dec 2026.** Joined with master's `acumination`: the sheet fades the tip and never the notch, and the area sets the tip aside beside lobes, rays and teeth, since the blade it starts from has counted it. Counted twice, a leaf with both comes out 4 to 36 % too small, which a test now refuses.
