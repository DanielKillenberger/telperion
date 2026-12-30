# What rows alone give the scale-leaved conifers

29 December 2026, engine a2cceca09. Hinoki, red cedar and sugi at 10 years, sequoia at 14, seed 1, looked at from 1.1 m and 5 m; the whole trees at 40 years from 20 m. Fitted by eye, one tree each.

## Rows that do it

- Cord width: `/element/width`, with `/element/length`. A longer scale also closes branches of the pattern, so cords are fewer. Hinoki 5 by 4.5 mm; a real scale is about half as long, so scale length stands in for the fork count.
- Flat fans: `/traits/form/lateralPlanarity` 0.95. `/canopy/upward` and `/canopy/outward` changed nothing.
- Fans with gaps between them: `/traits/form/twigReachM` 0.5 to 0.9.
- Hanging: the limb's angle, `/traits/form/insertionRad`, and droop. Mean tilt of hinoki's shoots, plus is up: 16 degrees at droop 0, 8 at droop 5 (the bound), -6 with the cedar's limb angles as well, all at a reach of 0.45 to 0.5. The cedar's own is -26 at a reach of 0.9.
- Colour: a pressed scale shows its back, so `/material/leafBack*` decides. The sequoia's was grey.

## The dark sticks

Living limbs. A limb bears shoots only on its side twigs, and its own end is 5 to 6 mm thick (hinoki); the shipped Norway spruce and Scots pine end some limbs over 6 mm thick at the same age. `primaryRadiusM` did not change it. They were dark because `/material/shootRadius` gives all wood under 5 to 10 mm radius the colour of green shoots. At 1.5 mm they are bark-coloured, and still bare. The 5 to 6 mm are the few stoutest ends, not the usual one: see LIMB-ENDS.md.

## What rows do not give

How many branches a shoot opened, until the row `/canopy/sideBudBreak` (#565). The pattern has 21, and only a leaf too long for a branch keeps one shut. Sugi's awls are long and its shoots carry few, well separate ropes; ours run together at 1 m.

## Triangles of the nearest shoot

Hinoki 5,948 (was 9,132), red cedar 15,968, sugi 2,096, sequoia 4,084; Norway spruce 1,600. Frame times not measured.

## With `/canopy/sideBudBreak` (#565), real leaf sizes

| | buds open | leaf | triangles of the nearest shoot |
|---|---|---|---|
| hinoki | 1 | 3 mm | 9,132 |
| red cedar | 0.4 | 4 mm, tip blunt (0.02) | 4,588 |
| sugi | 0.15 | 10 by 2 mm, round, curved in by 0.35 | 2,272 |
| giant sequoia | 0.35 | 6 by 2.2 mm | 2,808 |

Narrow awls did more for the sugi's ropes than closed buds alone. With fewer buds open the hinoki's fans turn stringy.
