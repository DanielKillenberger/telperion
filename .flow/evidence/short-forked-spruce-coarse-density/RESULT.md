# Short, forked spruce at the coarse wood floor

All readings are Norway spruce, seed 101, built with the `ci` profile on
13 Dec 2026. "Before" is `3cc8b1823`; "after" is the fix commit
`0545179ed`. Each number below was run and read unless marked computed.

## Red, then green

`twig_reach_m = 0.05`, `twig_fork_prob = 0.94` (the preset's value).
Coarse is the 14 mm floor. Implied is the 0.3-prefix count divided by
`source_prefix`.

| Age | Full | Coarse before | Coarse after | Implied after | Gap at 0 / 14 mm |
|---:|---:|---:|---:|---:|---|
| 8 | 3,071 | 53 | 3,071 | 3,071.0000 | 0.00000 / 0.00000 mm |
| 25 | 73,512 | 2,926 | 73,512 | 73,512.0018 | 0.00000 / 0.00000 mm |
| 50 | 423,037 | 23,343 | 423,037 | 423,036.9902 | 0.00000 / 0.00000 mm |

Before the fix the coarse crown was 1.7%, 4.0% and 5.5% of the full one,
equal to the unforked count. The extended test failed on the unchanged
code with `reach 0.05 fork 0.94 age 8: 53.00000200072932 vs 3071`.

The same reach with no forks was already right and is unchanged: 53,
2,926 and 23,343 sprays at both floors, gap 0.00000 mm.

Gaps cover every base of every spray (12 per spray at this reach), so
5,076,444 bases at age 50, none outside the wood.

The age-50 implied count differs from the coarse count by 0.0098, inside
the 0.01 limit. `source_prefix` is an `f32`, which resolves a count of
423,037 only to about 0.02 (computed), so this reading has no margin.

## Wood cost

Tree nodes, twig nodes included.

| Age | Full | Coarse before | Coarse after | Added forks |
|---:|---:|---:|---:|---:|
| 8 | 704 | 461 | 704 | 243 |
| 25 | 17,951 | 11,860 | 17,951 | 6,091 |
| 50 | 105,342 | 70,003 | 105,342 | 35,339 |

The added nodes equal the added bearing spans (511 - 268, 12,799 - 6,708
and 74,013 - 38,674), so each retained fork costs one node. A twig node
takes 132 bytes across the four node stores, so age 50 adds 4.7 MB
(computed). The age-50 coarse draw takes 0.5 s against 0.3 s before and
0.5 s at full detail.

The preset spruce is unchanged at the 14 mm floor: 193, 5,152 and 31,329
nodes for 331, 12,050 and 84,200 sprays.

## Shipped presets

A hash of every node position and radius and every foliage matrix was
taken for all eight presets at ages 8 and 25 and floors 0, 1.5 and 14 mm.
The 32 hashes at floors 0 and 14 mm are identical before and after. The
date palm has no twig layer and is identical at all three.

At 1.5 mm the other seven changed, as R4 intends. Broadleaf counts stay
the same and their nodes rise towards the full tree. The spruce:

| Age | Full | 1.5 mm before | 1.5 mm after |
|---:|---:|---:|---:|
| 8 | 310 sprays, 731 nodes | 190, 386 | 307, 568 |
| 25 | 11,193, 19,373 | 9,266, 9,294 | 11,325, 13,675 |

Contact at 1.5, 2.5 and 3.5 mm read 0.00000 mm for spruce, birch and
oak at ages 8 and 25, except birch at age 25 and 1.5 mm: 0.02783 mm on
two bases. Full detail gives the same 0.02783 mm on the same tree before
and after, so the floor now reproduces the full twig there. The bound is
0.5 mm.

Laurelin with flowering on kept the same bloom count before and after at
floors 0, 0.5, 1.5, 2.5, 3.5, 14 and 20 mm, for reaches 0.05, 0.359,
0.36 and 0.82 at ages 8 and 25. At reach 0.82 and age 25 that is 1,375
blooms at 0 and 0.5 mm, then 1,321, 710, 454, 0 and 0.

## Across twig reach

Coarse count over full count at age 25 and the 14 mm floor.

| Reach | Forks 0 | Forks 0.5 | Forks 0.94 | Before, forks 0.94 |
|---:|---:|---:|---:|---:|
| 0.05 | 1.000 | 1.000 | 1.000 | 0.040 |
| 0.15 | 1.000 | 1.000 | 1.000 | 0.139 |
| 0.30 | 1.000 | 1.000 | 1.000 | 0.258 |
| 0.359 | 1.000 | 1.000 | 1.000 | 0.296 |
| 0.36 | 1.435 | 0.720 | 0.427 | 0.427 |
| 0.45 | 1.423 | 0.810 | 0.514 | 0.514 |
| 0.60 | 1.409 | 1.092 | 0.833 | 0.833 |
| 0.82 (preset) | 1.241 | 1.196 | 1.077 | 1.077 |

Below 36 cm the coarse twig is the full twig and the counts are equal,
also at 1.5 and 2.5 mm. Birch and oak place by leaf area and read 1.000
in every cell before and after.

## Not covered: long primaries off the preset

From 36 cm a primary below the floor collapses to one edge and this
change does not touch it. Two things move its count. The merged edge
passes the packer's length ramp where its two natural internodes do not,
which adds sprays. The weight `1 + fork_prob * (len - 0.36) / len`
carries less than the dropped forks held, which removes them. They
balance near the preset's reach and nowhere else.

Recommendation, not built: let a collapsed edge record the internodes
and forks it stands for, each with its natural length and weight, and
let the packer judge capacity and fit on that length while seating on
the real edge. The span list then equals the full twig's, and so does
the count. It needs a field on `CarriedSpan`, changes in
`foliage_pack.rs`, and it changes the shipped 14 mm spruce from 12,050
to about 11,193 sprays at age 25, so it is the host's decision.

## Checks

The indexed contact helper was checked by moving every spray 2.8 mm off
its seat: `packed_bases_touch_emitted_wood` then failed with
`worst gap 0.0026641059550440277 m`.
