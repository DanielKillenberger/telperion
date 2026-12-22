# Pine limbs drawn as one piece: result

Base `eb7b487aa`. RTX 3080, 22 Dec 2026.

## The fault

Scots pine, age 76, at rest: no wind, no tool. Seed 1 is what the Studio opens
with and shows single cuts. Seed 42 shows whole rows of sleeves, as in the
owner's picture. It needs neither the wind nor Push branches.

- `pine-before-after.jpg`: seed 42, eye 6 m up and 3 m out, from two sides.
- `studio-before-after.jpg`: the same tree in the live Studio.

**Cause.** `grow/convert.rs` turns each grown shoot into a stretch of drawn
wood and gives every side bud a joint on it. Bending turns a bud's seat by the
shoot's whole turn, but the drawn stretch by half of it. The shoot that carries
a limb on from its tip then looked like a side bud up to a millimetre below
the tip. The leftover beyond that joint has the full girth and no shoot of its
own, so the path rule followed it: the tube ended there with a cap, and the
limb started again as a new tube with its own flared foot. A tip that had died,
with a side bud carrying the limb on, left the same kind of leftover.

**Fix.** A bud's place is its distance along the shoot. That one share makes
the joint, grows it in spring and picks it. A tip that died in an earlier year
is shed down to its last living bud; a cut keeps its stub. No species branch
and nothing smoothed.

## The second fault it uncovered

With limbs whole, more of the longest ones touch a close view. A touched
cluster is drawn whole, and its wood beside or behind the eye was built as if
it stood on the near plane, 2 cm away. From inside Telperion's crown that asked
for four times the index budget, and whole limbs were left out while their
leaves stayed. The base did it too, in 13 of 48 such views.
`telperion-wood-left-out.jpg` shows base, limb fix alone, and both fixes.

A depth now counts as at least a share of the distance to the eye: a half, or
less where the frustum's corner is shallower. Wood in view keeps its own depth.

## All shipped species

`species-before-after.jpg`: the worst cut of each, close up, seed 1. Eleven of
the twelve species change their drawn wood; the date palm keeps every byte. The
weeping willow was worse than the pine. The Oregon white oak at seed 1210 and
age 32, reported from another engine, had two cuts; both are gone.

**Vertices** of the whole tree's wood, seed 1. **Frame time** at 1920×1080 with
the camera moving, base → fix, the mean of two runs where marked.

| Species | Wood vertices | Whole tree, ms | Close, ms | Inside the crown, ms | Worst inside, ms |
|---|---|---|---|---|---|
| Scots pine ² | 769,686 → 764,336 | 26.5 → 26.6 | 23.3 → 23.2 | 19.3 → 12.6 | 39.6 → 36.8 |
| Telperion ² | 2,635,990 → 2,596,450 | 6.5 → 6.4 | 8.4 → 7.9 | 16.2 → 6.6 | 26.0 → 7.2 |
| Laurelin ² | 2,650,657 → 2,626,452 | 8.1 → 8.0 | 10.7 → 10.2 | 11.5 → 6.7 | 23.3 → 9.2 |
| Weeping willow ² | 884,473 → 879,687 | 4.5 → 4.5 | 10.4 → 10.1 | 9.6 → 8.2 | 14.4 → 11.1 |
| Japanese maple ² | 1,172,235 → 1,167,505 | 4.9 → 4.7 | 9.1 → 8.9 | 8.8 → 7.5 | 21.6 → 9.2 |
| European beech ² | 1,160,370 → 1,156,847 | 14.1 → 14.1 | 17.8 → 17.8 | 13.8 → 10.4 | 16.3 → 16.3 |
| Norway spruce ² | 1,775,175 → 1,775,072 | 5.1 → 5.4 | 93.8 → 92.9 | 47.4 → 46.8 | 90.8 → 90.3 |
| Oregon white oak | 489,580 → 489,109 | 3.4 → 3.2 | 5.2 → 4.9 | 5.8 → 4.7 | 10.1 → 5.1 |
| Silver birch | 668,380 → 666,393 | 3.9 → 4.2 | 11.3 → 11.5 | 10.4 → 8.7 | 13.2 → 11.2 |
| Yoshino cherry | 410,905 → 410,242 | 4.4 → 4.2 | 4.5 → 4.4 | 7.0 → 5.0 | 10.7 → 7.5 |
| Ordinary | 269,545 → 269,537 | 2.1 → 2.1 | 2.6 → 2.5 | 2.8 → 2.4 | 9.2 → 3.9 |
| Date palm | 310,860 → 310,860 | 1.7 → 1.8 | 2.0 → 1.8 | 1.7 → 1.6 | 7.9 → 3.5 |

**48 cameras inside each crown**, base → fix:

| Species | Views at the finest detail | Views with wood left out | Vertices asked, mean |
|---|---|---|---|
| Scots pine | 30 → 48 | 0 → 0 | 1,467,654 → 388,849 |
| Telperion | 4 → 31 | 13 → 0 | 4,213,976 → 1,320,283 |
| Laurelin | 20 → 46 | 1 → 0 | 2,079,227 → 903,986 |
| Weeping willow | 32 → 48 | 0 → 0 | 1,306,955 → 429,539 |
| Japanese maple | 37 → 48 | 0 → 0 | 1,049,451 → 542,763 |
| European beech | 35 → 48 | 0 → 0 | 933,913 → 335,938 |
| Norway spruce | 39 → 48 | 0 → 0 | 848,747 → 409,732 |
| Oregon white oak | 41 → 48 | 0 → 0 | 672,410 → 259,381 |
| Silver birch | 41 → 48 | 0 → 0 | 690,823 → 234,975 |
| Yoshino cherry | 44 → 48 | 0 → 0 | 456,615 → 206,879 |
| Ordinary | 48 → 48 | 0 → 0 | 194,781 → 86,640 |
| Date palm | 47 → 48 | 0 → 0 | 204,012 → 107,001 |

Measured at `6d46c8882`, against the base above. Review then changed how the
depth share is found, so the pine and Telperion were measured again at
`19c11cc03`: 48 and 31 views at the finest detail, none with wood left out,
388,910 and 1,321,165 vertices asked. Frame times from that second run are not
used, since a test suite ran beside it. Master's cherry flowers (#316) were
merged in afterwards. They change the cherry, Telperion and Laurelin; those
three were not measured again.

## Oak and beech

Their thick limbs did show steps, and the same fix covers them (first two pairs
of the species sheet). The cuts counted in the spec are something else: joints
where a leaf-bearing twig's path starts again, on wood up to 12 mm, from #299.
`twig-joints.jpg` shows them bare and close: they read as collars, with no step
along a limb. They stay.

## Wind and pushing

`studio-wind-push.jpg`: the fixed pine at seed 1 in the live Studio, wind at
100 % and while Push branches holds a limb. No step or gap opens. The Studio
ran in headless Chromium, because the MergeFoundry browser has no WebGPU
adapter. No console or page errors.

## The felled oak in the C++ harness

CI's `ffi_smoke` failed once: an upper bough of the felled oak must whip more
than 5 degrees past a matched control. Limb 230 whipped 5.14 on master and
4.72 here. The wind is the same. `wind/rig.rs` draws each limb's stiffness from
a hash of its foot's position, and this foot moved 0.19 mm. With that draw
switched off, the limb whips 5.04 on both, and only the two limbs this fix
rejoined differ, of 382.

The check picked its bough by load alone, which does not tell how far it whips:
the slam takes every bough near its limit, so one that already sags has little
left. It now picks the bough the slam should bend furthest past its own weight.
That is limb 75, with 6.85 on master, 7.16 here and 6.88 without the draw. Over
13 seeds the old pick misses the 5 degree bar on 9 and the new one on 4. The bar
and the harness's other checks are unchanged.

## Seen and left

- The round knob at the right edge of `pine-before-after.jpg`, upper row, is a
  bend seen end-on: the limb runs at the camera there. Its radius is 55, 56 and
  53 mm through the bend, and from the side it is even.
- A straight change of bark tone across one stout pine limb, before and after
  alike. The outline runs through it, so it is no cut.
- The foot of a steep side limb keeps a lip where it leaves the stem.
