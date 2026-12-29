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

- Tried 29 Dec 2026 and taken out again: the joined sheet (`Fan::new` in `joined.rs`) measured each blade from its notch in place of its base. The finest level was right. A far level then reached 1.85 m on a leaf of 0.19 m, at a join of 0.06 and `cordation` 0.3.
- The cause was not looked for. What is known: the sheet takes each blade's rows from its base upward, and with the notch as origin the rows behind it lie at negative heights.

## Open Questions

- What the join means for the lobes: whether neighbours grow together behind the stalk too, or only from the notch on.
