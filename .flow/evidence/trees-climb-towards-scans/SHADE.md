# Why real low shoots hang and ours do not

29 Dec 2026. No engine change. The beech's half is `TILT.md` on `beech-open-tree`.

**The scans speak for light. In our trees nothing turns a shoot by it, and the shoots measured are almost all drawn by the twig rule, not kept from growth. That is where I would try the cure first.**

## What the scans say

Middle rise in degrees of shoots of 1 to 2.5 m, and of the wood they stand on, by height in the tree:

| | .2 to .4 | .4 to .6 | .6 to .8 | top fifth |
|---|---|---|---|---|
| Plane, 21 scans: shoot / its bearer | -12 / -4 | 1 / 12 | 17 / 32 | 41 / 51 |
| Lime, 20 scans | -11 / 4 | 2 / 18 | 12 / 33 | 23 / 48 |
| Lombardy poplar, 22 scans | 46 / 66 | 62 / 68 | 68 / 68 | 72 / 70 |
| Our plane, climbed | 11 / 37 | 15 / 42 | 17 / 47 | 21 / 51 |

Not only the shoots fall: the limbs under them fall as far. The poplar's limbs do not.

The three causes, beside each other, against shoots at the same height of the same tree:

| Cause | If true | Plane | Lime | Poplar |
|---|---|---|---|---|
| a) Light: less wood above, steeper | falls with wood above | **-6 degrees a spread, 21 of 21 trees** | -2, 16 of 20 | 0, 11 of 22 |
| b) Weight: a longer limb hangs lower | falls with the limb's length | +5, falls in 2 of 21 | +4, 2 of 20 | +3, 7 of 22 |
| c) Tired axes: later orders lie flatter | falls with order | -2, 16 of 21 | -1, 13 of 20 | 0, 10 of 22 |

- In the plane's top fifth the least shaded third stands at 54 degrees, the most shaded at 27; at half height 10 and -6. In the lime 27 and 17, 7 and -1.
- **Weight by length is refuted for all three.** Longer limbs carry steeper shoots.
- **Order is weak.** Age itself cannot be read from a scan.
- **Light is the best of the three, not proof.** Shade and height go together, so how much of the fall from top to bottom is light and how much is age stays open, for the lime above all. "Wood above" stands in for shade; the scans have no leaves.

## What the sources say

- [Sone, Noguchi and Terashima 2006](https://doi.org/10.1093/treephys/26.12.1549), 49 branches of two ten-year-old maples, abstract only: lower branches lie flatter and are more stressed, because less wood goes into their thickness; upper ones have thicker rings. The lower ones lie less flat than their weight alone would lay them, "probably" by tension wood or shoots growing upward. So shade and weight are one chain: shade, thin rings, a limb that sinks.
- [Fleck and others 2003](https://doi.org/10.1093/treephys/23.9.577), beech, abstract only: branch angle rises with light.
- [Wilson 2000](https://doi.org/10.2307/2656846), abstract only: the leader holds branches down.
- No measured angle against light was found for any of our three species.

## What the grower does

- **Twigs** (`twig_steer.rs:411`): the aim comes from age in development and place along the shoot. The light at the bearer is known there (`light_level`) and only scales how hard the twig seeks brighter air. Of our shoots of 1 to 2.5 m these are 99 to 100 % on the plane, 89 % on the lime and none on the poplar (one seed each).
- **Growing tips** (`propose.rs`, `apex_pull`): the aim comes from age in development, distance from the trunk and vigour. No light.
- **Old wood** (`sag.rs`, `bend_year`): already does what Sone describes. A starving limb sinks, a widening one rights itself. Yet our low limbs stand at 37 degrees where real ones lie at -4. Why was not looked into.

The beech's two trials changed the growing tips and the old wood. On a tree whose shoots are drawn by the twig rule neither can reach them directly. I have not counted the beech's share.

## The smallest rule

One row, "how far shade lowers a shoot's aim", used in one function, `bough_pitch_at`, which twigs and growing tips both call:

`aim = today's aim - row x (1 - light at the bearer)`

At 0 nothing changes. The poplar wants about 0, the plane the most. It is a tendency, not an outcome: a limb that comes into light lifts its new shoots again.

**Try twigs first**: they are redrawn from the light of today, so the fault the beech's trial met, shoots set in good light and shaded later, does not arise. **It will not lower the limbs**, and about as much is missing there. Before a row for them, find out why `bend_year` leaves shaded limbs standing: whether they are shed before they sink, or righted too strongly.

Read with [shade.py](shade.py). Our own trees read from points show no light effect either (0 degrees), so the reader does not make one up.
