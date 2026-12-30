# A beech crown that closes

30 Dec 2026. Follows `THIN-CROWN.md`. Spec: `a-side-branch-is-held-back-for-life`.

**The crown closes, but the tree is not yet a beech.** With one new row the forest beech at 100 years is 29 m tall and carries .84 m² of leaf in a cubic metre of crown. Real ones have .76 to 1.05; ours had .24. To the eye it is a young spruce: straight trunk, short limbs, pointed top. The one that stands alone is a cone 28 m tall and 15 m wide, with no dome. No preset has moved.

## Rows alone

Climbed with `branchReadiness`, `apicalControl` and `paStepBranch` free, then with five more. Seeds 71 to 79 were never grown in a climb. Forest, 100 years, medians.

| Tree | Tall, m | Leaf over ground | In a cubic metre | In the top 3 m |
|---|---|---|---|---|
| Before | 32.3 | 1.9 | .23 | .38 |
| Three rows free | 25.3 | 5.4 | .68 | 1.18 |
| Eight rows free | 25.9 | 5.3 | .70 | 1.39 |
| Eight, height insisted on | 30.0 | 5.1 | .55 | .84 |

Rows close the crown or keep the height, not both. The host's bar was .70 at 30 m, so the row was built.

## The row

`/traits/form/sideAxisReach`: how far a side axis grows in a year, as a share of what it could were nothing above it. 1 is today, to the byte.

- **It acts from the second year on.** With the birth-year ratio free (1.23 times today's half) or held, the tree is the same: .65 at 30.8 m. The later years make the crown.
- **Forms tried and left** (`closed-crown-trial.diff`): the share raised to the axis' order was no better. Halving its weight in the carbon sharing too gave 36 m and half the leaf.
- **It also counts when a tip is asked whether it can still grow.** With or without that the beech is the same. It stayed, so that a tip lives by the length it really grows.
- **It is not `apicalControl`.** Forest, 100 years, seeds 41 to 46; the other rows are the candidate's:

| `apicalControl` | Row at 1: tall / in a cubic metre | Row at .31 |
|---|---|---|
| .05 | 17.2 / .80 | 28.1 / .81 |
| .25 | 18.8 / .74 | 29.1 / .78 |
| .48 | 20.7 / .64 | 30.0 / .77 |
| .80 | 23.3 / .54 | 31.8 / .68 |
| .95 | 24.6 / .50 | 32.3 / .67 |

| Row, with `apicalControl` at .05 | Tall, m | In a cubic metre |
|---|---|---|
| .2 | 32.8 | .73 |
| .45 | 24.3 | .84 |
| .6 | 21.6 | .86 |
| .8 | 19.2 | .79 |

## The candidate

`closed-beech.json`, chosen on seeds 41 to 46. Judged once on seeds 81 to 89, never grown before; the lone tree at 100 on three of them. Medians.

| Tree | Place, years | Tall, m | First limb | Leaf over ground | In a cubic metre | Top 3 m | Crown wide, m |
|---|---|---|---|---|---|---|---|
| Candidate | forest, 100 | 29.0 | .30 | 5.8 | .84 | 1.33 | 7.9 |
| | forest, 40 | 14.6 | .34 | 6.8 | 1.42 | 1.22 | 3.8 |
| | alone, 40 | 15.1 | .02 | 11.5 | 1.64 | 1.35 | 7.2 |
| | alone, 100 | 28.4 | .01 | 12.0 | .94 | 1.37 | 15.0 |
| Rows only | forest, 100 | 29.7 | .26 | 5.0 | .52 | .97 | 8.9 |
| Before | forest, 100 | 31.5 | .25 | 2.1 | .24 | .38 | 16.5 |
| Preset | forest, 100 | 15.0 | .21 | 2.3 | .60 | .52 | 9.0 |
| | alone, 40 | 9.7 | .02 | 4.9 | .90 | .73 | 10.0 |
| Real | forest, 120 | 23 to 25.5 | .41 (scans) | 4.2 to 5.6 | .76 to 1.05 | | |

"Before" is the tree of `THIN-CROWN.md`. "Rows only" is the best without the new row at that height.

- **Seeds matter.** Two neighbours of this candidate, on seeds 71 to 79, gave .68 at 30.0 m and .66 at 31.0 m. The six fitting seeds gave this one .77 at 30.0 m. So .7 to .8 near 30 m is the honest reading, not .84.
- **The first limb is not bought.** It stands at .30 of the height; scanned trees have .41. Letting side axes grow at .40 instead of .31 lifts it from .33 to .36 on the fitting seeds and costs .77 to .64 in density.
- **Limbs are now too short.** 4.3 m low in the crown; scanned trees have about 9.
- **Shape against the scans** is .96, where scans against each other have .92 and the tree before had .84. So by that figure the new one is slightly worse.

## By eye, in leaf

- **Better:** one no longer looks through it. The forest tree has a clean trunk and a crown of its own.
- **Still off, forest:** a conifer's outline. The crown narrows to a point where a beech at 100 years is round, and no limb rises to carry the roof.
- **Still off, alone:** a Christmas tree, in leaf to the ground, 12 of leaf over ground. Today's lone beech at least spreads wide, though the one drawn stops at 8 m.
- **Why a cone:** the row slows every side axis alike, so a limb is as long as it is old and the lowest are longest. A round roof needs the leader to give way with age. That is the open question of the roof, and until it is answered this candidate should not become the beech.

## Weak points

- The value is fitted. No source for a beech's ratio was found, and Wilson (2000) was read only as an abstract.
- The real crowns are three felled trees at 23 to 25.5 m; ours is measured at 29.
- Some grids that led to the candidate were chosen after seeing seeds 71 to 79. That is why 81 to 89 were used for the last word.
- Leaf in the forest at 40 years, 1.42 in a cubic metre, was not compared with a real tree of that age.

`closed_climb.py` climbs and makes the tables; `leaf_place.rs` is the example it runs.
