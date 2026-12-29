---
id: a-cone-s-scales-stand-along-its-axis-and-stay-for-years
title: "A cone's scales stand along its axis and stay for years"
---

## Goal

A pine, spruce, larch, cypress or alder bears woody cones: scales in a spiral along an axis, green and closed when young, brown when ripe, then open, with cones of several years on one branch. Today these trees bear smooth berries that are gone within the year.

About 41 of the 200 species: 37 of the 39 conifers (all but yew and juniper), common alder, silver banksia, and the cone-like fruit of the tulip tree and two magnolias. Counted from the sheets.

## Acceptance Criteria

- **R1** A flower's inner petals can stand along its fruit in one spiral instead of at one point, by degree. At nought every shipped tree and start is the same to the byte.
- **R2** The inner petals can stay after the flower, by degree: for part of the fruit's time, for all of it, and with the fruit for several years. The outer petals fall after the flower as today. No step at one year or at two.
- **R3** A limb that has grown on keeps the cones it bore at each earlier year's end, each as old as that wood. A test draws one tree at ages n, n+1 and n+2 and follows the same cones: each keeps its piece of limb, size and turn until it falls. No cone moves from a twig to a limb, and none vanishes at the year's turn before its time. The test runs at `persistence` 0.5, 1, 1.3, 2, 2.3 and 5.
- **R4** Green and closed, brown and closed, open: all follow from the cone's age alone. A walk through one cone's life in small steps shows no jump in shape or colour.
- **R5** Near by, the dearest cone costs at most 3,297 triangles, and from afar no more than a flower does today. Crossing between levels shows no jump in cover or colour, for a closed and for an open cone.
- **R6** The flower store of a 100-year pine with cones of several years stays under 1 MB. Measured.
- **R7** The look, judged on the engine's own pictures beside photographs, near and from 2 m, from parameters alone:
  - A Scots pine (closed and open cones on one branch), a larch (3 cm, upright), a Norway spruce (hanging) and a common alder. Also a 40 cm cone, to prove the range. Sizes have sources.
  - An open cone seen from the side shows almost none of its axis: its scales are broad enough, or overlap enough, to cover it.
  - Spruce and larch scales are thin and rounded.
  - A pine's cone is less even than the trial's: its scales differ a little in size and lean.
  - The pine is built with flat scales first. If the picture falls short, the host decides about thickness.
- **R8** The tulip tree and a magnolia show flower and cone: petals fall, scales grow on. A hornbeam's nut keeps its bract until both fall.
- **R9** The Studio and three.js show the cones, checked live. A model file shows them in the posture they have at the chosen time.
- **R10** Run-time cost, measured with `frames` on a quiet machine at the whole, mid and close views of a 100-year Scots pine, three ways: without cones, with cones whose scales stand still, with cones that turn. All three are reported. Turning adds at most 2 % to the frame over standing still. A shipped flowering tree without scales draws as fast as before, within the spread of repeated runs.

## The law

1. Place. A twig is shed with its leaves, so a cone that stays longer than a year needs a limb. Each limb is a chain of pieces, one a year, and the grower keeps each piece's birth year for life (`Segment::birth_year`). The end of every piece, this year's included, is a seat with `years` = the tree's age less the piece's birth year. Seats are made when the tree is converted for drawing, and are not saved.
2. Twig or limb. With `persistence` up to 1, flowers stand as today and limb ends bear none. Between 1 and 2, the share `persistence` - 1 of the limb ends bears cones, and the same share of the twig flowers is gone, one by one by their own keys. From 2 on, limb ends bear them all.
3. Date. A cone's age is `years` plus the time since this year's flowering began. It replaces the `rem_euclid(1.)` in `Ovary::develop` for seats on limbs. A cone falls at the age `persistence`.
4. A tip that has stopped growing would flower again under its old cone. It stays occupied for a whole number of years: with `persistence` 2.3, 30 % of such tips take 3 years and the rest 2, by their own key. A cone there falls no later than the next one comes.
5. Growing on. A seat's key is its piece's own lineage key, so size and turn carry over when next year's piece grows.
6. Ripening is `fruitRipening`, read as a share of the fruit's whole time: one year or `persistence`, whichever is longer.
7. Scales. As `persistence` goes from 0 to 1, an inner petal's growth passes from the flower's timing to the fruit's, and its size from the outer petal's toward `stamenLength` and `stamenWidth`. At 1 and above it grows with the fruit and is as large as those rows say.

### A species just between

At `persistence` 1.3 about 70 % of today's twig flowers remain; their cones are gone within the year. About 30 % of the limb ends bear a cone of their own, which hangs until it is 1.3 years old. For the first part of the year the tree therefore shows this year's cones on twigs and limbs and a few of last year's on limbs; later only this year's. A tree at 1.0 and one at 1.05 differ by one flower in twenty.

The number of cones is not the same on both sides: a 100-year Scots pine has 3,503 tip flowers, all on twigs, and about 1,000 limb ends a year. `florets` makes up for it, and pine cones do sit in groups.

## The rows

- New, nought by default: `axisGrowth`, 0 to 1, the share of the fruit's length its inner petals stand along. A share, because the fruit already has a length.
- New, nought by default: `persistence`, 0 to 30 years.
- Widened: `stamenWidth` from 1 cm to 5 cm. A spruce's scale is about 2 cm wide, a hornbeam's bract wider. The maker's readings go stale and are not retaken here.
- `stamens` stays at 64: `stamens` 64 and `petalody` 1 give 64 scales.
- Existing rows do the rest: `open` is the angle of an open scale, the eye colour darkens a scale's foot, `droop` and `pedicel` turn a cone up or down.

## The hinge

- Closed, a scale lies against the cone. Open, it leans out by `open`. It turns about its own foot. Opening begins when ripening ends and follows from the age.
- Rejected on a picture: letting the fruit's body shrink inside scales that stand still. Closed, the body stuck out as a smooth egg.
- Each flower needs two more bytes: the scales' size, since they no longer fall with the petals, and how far they are open. In the native renderer the word beside the sky light has three bytes free, so its buffer does not grow. In the core and the package it is 2 bytes a flower.
- Each corner needs its scale's foot and the axis and angle it turns by: 6 numbers, the angle as the axis's length. A vertex already has room (`COORD`, 13 floats). These places are NOT empty for a flower: `frame::sheets` fills them from how the triangles join, and fails for a petal whose coarse level has two tips. The core therefore writes the hinge itself, over the foot's xyz and the face's xyz, which a flower does not read. The fourth number of the foot and of the frame stay: a flower's shading reads both. A petal that is no scale gets an axis of length nought.
- Places to change: the native vertex shader and every pass that uses it, the forest's far flowers, both three.js materials, the core's reference `organ_vertex`, bounds, and the model export. A WebGPU mesh in three.js may have eight vertex buffers, so the new attributes must share one.
- The export places copies of one mesh and cannot turn scales copy by copy. It writes a few meshes by degree of opening.

## Proof so far

A trial with hand-made meshes in the engine's light, beside photographs: hinge against shrinking body, green to open, near and at 2 m, and a spruce with 64 and with 130 scales. The hinge read clearly for all three kinds. 64 scales are enough at 2 m and still read as a spruce near by; 130 look better near by. The trial's cones cost 960 to 1,616 triangles. It proved the look, not the engine, and its pine had 80 scales.

Counted on built trees (seed 1): all tip flowers stand on twigs, on a Scots pine of 30, 60 and 100 years (619, 2,579, 3,503) and a Norway spruce of the same ages (4,192, 10,003, 12,940). A 100-year Scots pine has 971 to 1,040 limb pieces of each of the last seven years, a Norway spruce 1,695 to 1,792.

## How long cones stay

The sentence itself was read in each species' saved page, not the whole page.
- European larch: old cones commonly remain for many years, turning grey-black (Wikipedia).
- Aleppo pine: 3 years to mature, then remain long after (Gymnosperm Database).
- Japanese red pine: 2 to 3 years (Utah State University); several years (Gymnosperm Database).
- Italian cypress: several years after shedding seed (Gymnosperm Database).
- Monterey cypress: two seasons to mature; then "several years" on one page, "a couple of years" on another.
- Japanese white pine: 6 years or more (University of Connecticut).
- Cedar of Lebanon: ripe after 2 years, 2 to 3 years on the tree, then breaks up on the branch.
- Great Basin bristlecone pine: matures in 2 years, falls soon after (Gymnosperm Database).
- Norway spruce: ripe 5 to 7 months after pollination.
- Common alder: old cones on the tree all year round (Woodland Trust).
- No source yet: the size of a 40 cm cone (sugar pine). It needs one before R7 is met.

## Boundaries

- No species branch and no cone type to choose.
- No juniper or yew. No pollen cones: a catkin is a flower that exists.
- No cone that opens in a fire, and none on the ground.
- A fir's or cedar's cone that breaks up scale by scale just goes, leaving no spike.
- Unreal is not part of this; `trees-in-unreal-bear-their-fruit` does that.
- Presets do not get cones here beyond what R7 and R8 need as examples.

## Decision Context

- Considered and dropped: a cone as an inflorescence with a flower for each scale. One cone would be about 64 instances, so 10,000 cones 640,000.
- Outer petals fall and only inner ones stay (host, 29 Dec 2026), so that the tulip tree and the magnolias get flower and cone.
- `stamens` stays at 64 and the pine starts flat (host, 29 Dec 2026).
- `Request::full_bloom_phenology` hands out cones with their age and refuses none (host, 29 Dec 2026).
- The 2 % in R10 and the 1 MB in R6 were proposed by the builder and confirmed by the host, 29 Dec 2026.

### Known limits

- Spruce and larch flower on last year's wood. The law puts a cone on the wood of its own year, one year's growth too far out. Accepted, judged on the pictures.
- An alder bears its cones on fine twigs. Its old cones stand on limb ends only.
- A hornbeam's bract has two lobes at most, a real one three. A known gap.
- How much light a tip had when it flowered is not kept; today's light decides. A cone in a part of the crown that darkens can fall early.
- A limb end that is shed takes its cones with it.
- The fruit shader draws an apple's skin with glands and streaks. A cone's core is mostly hidden; the pictures decide.

## Open Questions

- Does a far level sized for an open cone cover a closed one well enough, or does it need the opening too? R5 answers it.
- A flat scale for the pine: enough? R7 answers it.
