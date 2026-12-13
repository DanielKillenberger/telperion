# Mature crown and posture

## Reproduction

The reproducer at 6716026be runs on efa323d19 production code. A separate
archive and Cargo target gave `test result: FAILED. 1 passed; 3 failed`
with `cargo test --profile ci -p telperion-core --lib old_tree -- --nocapture`.
Spruce at age 250 had the following summer poses. A primary counts when it
carries live foliage and its axis is at least one metre long. Crown height
is the highest such insertion. Pitch measures the chord to its end.

| Seed | Height (m) | Crown (m) | Median pitch | Below −60° | Pooled tips |
|---|---:|---:|---:|---:|---:|
| 1 | 42.617 | 31.607 | −71.53° | 213/270 | 12 |
| 42 | 43.133 | 32.673 | −68.91° | 206/266 | 11 |

The baseline counts centre lines at or below 0.251 m. The revised check
counts the lower wood surface at the same threshold and checks both ends
of every live lateral for ground intersection. The baseline palm fell
from 29.416 m at age 80 to 16.821 m at 160, where the test stopped.

## Rejected trials

The operating-cost-only trial in e97643ca7 kept the tips alive but left a
wide lower skirt and thin upper foliage. Crediting the entire common
path in 46697845b brought the seed-42 spruce crown to 39.344 m at 39.554 m
total height, but cut age-80 oak height from 15.753 to 12.048 m.
Its RTX 3080 render also showed long branches close to the top and a
broad, nearly cylindrical crown. The original bare spire disappeared,
but this trial failed the requested silhouette. All six runner_accept
tests passed, including the exact Date palm catalogue identity.
At age 250, oak and birch retained 44 and 59 leafy primary axes with
heights 23.693 m and 23.952 m respectively. Both guards and the
incremental seasonal unfolding test passed on this trial.

## Apical control trials

The host approved scaling the shared credit by apical control. An isolated
probe compared powers of the same continuous trait on seed 42. Radius is
the largest horizontal distance from the trunk origin to a live woody tip
in each fifth of the summer pose, from the bottom to the top.

| Power | Oak height at 80 (m) | Spruce height at 250 (m) | Spruce radii at 250 (m) |
|---|---:|---:|---|
| 1 | 13.356 | 38.915 | 21.01, 19.12, 16.73, 14.10, 11.53 |
| 2 | 14.559 | 40.994 | 22.22, 20.00, 17.44, 14.04, 10.92 |
| 3 | 15.282 | 40.688 | 23.64, 20.92, 18.19, 14.72, 11.27 |
| 4 | 15.677 | 40.651 | 24.55, 21.75, 18.73, 14.98, 10.52 |

Linear credit failed oak height. Quadratic credit was the lowest power
tested that preserved oak height, and the narrowest of the passing
curves. The 900×1200 native still shows a taper, but at 22.22 m lower
radius the skirt remains too wide. The upper tiers are still thin. Raising
the power to four reduced upper-fifth foliage from 506 to 320 m² and
widened the skirt. The shared portion of a low bough's path is short.

## Hydraulic response

The host approved reducing potential elongation by unshared reach.
The first response, inverse quadratic in distance measured in maximum
annual flush lengths, left the seed-42 upper fifth at 7.18 m radius
against 8.66 m at the base. Adding hydraulic head and a fourth power
produced taper, but even the strongest tested setting left an 8.63 m
base radius and put age-80 height only 15 mm below the upper tolerance.
A steeper eighth-power response reduces interference with short flushes.
Giving the common path a linear as well as quadratic contribution to
head still put seed 1 over the height tolerance when seed 42 narrowed.

The resulting model uses a smooth rise in dominance from 0.60 to 0.80
in the first trials, then 0.55 to 0.72 to avoid amplifying small seed
differences in strongly dominant trees. The penalty increases with
the square of the junction path relative to half the hydraulic height
scale. The exponent and coefficients are empirical. Only potential
shoot length sees this additional resistance. The carbon solver still
charges the actual shoot and wood costs.

At coefficients 0.28, 0.29, 0.30 and 0.31, woody radii were 6.29, 6.12,
5.92 and 5.73 m on seed 42 at 250. The 0.29 candidate kept 240 m²
of foliage in the upper fifth versus 183 m² at 0.30. I selected 0.29
after inspecting both. The upper tiers are more open than the base and
the tip still looks blunt. The hanging curtain, long bare stem and broad
lower skirt are gone. The top fifth reaches 2.83 m from the trunk.

The fn9 `species_measure` profile at the shipped age of 40 passed height,
needle length and crown width on all three Norway spruce cases. Retained
foliage widths were 8.735, 8.919 and 9.136 m on seeds 1, 7 and 42. The last
is close to the unchanged 9.144 m ceiling.

The native still used the `telperion-render` example `headless` with
`--preset norway-spruce --seed 42 --size 900x1200` and a family overlay
of `{"age":250}` on the RTX 3080. The generator proof does not cover
browser streaming or interactive motion.

## Final longitudinal checks

`old_tree` gave `test result: ok. 10 passed; 0 failed`. Both spruce
seeds retained carbon balance within 1e−11, with no pooled primary tips
or primary slopes below −60° at either age. The seasonal unfolding test
passed. All six runner_accept tests passed including the exact palm pins.

| Preset, seed | Height 80 / 250 (m) | Crown 80 / 250 (m) | Median pitch 80 / 250 |
|---|---:|---:|---:|
| Norway spruce 1 | 30.421 / 39.125 | 28.634 / 39.048 | −8.08° / −13.68° |
| Norway spruce 42 | 27.869 / 39.861 | 26.136 / 39.711 | −7.59° / −13.89° |
| Oregon white oak 42 | 14.583 / 24.402 | 12.821 / 21.711 | 10.65° / −5.28° |
| Silver birch 42 | 23.353 / 23.928 | 21.140 / 21.143 | 10.67° / 6.07° |
| European beech 42 | 16.683 / 29.909 | 15.105 / 27.737 | 4.76° / −9.43° |
| Date palm 42 | 29.500 / 60.424 | terminal rosette | no primary axes |

The palm tip was 0.48 m off vertical at age 250. Ordinary at 80 was
16.896 m with a 13.903 m crown insertion. Telperion and Laurelin matched
the beech at 80. At 250 spruce seed 1 had radius 6.007 m and upper
radius 2.927 m. Seed 42 measured 6.122 and 2.835 m respectively.
