# A tree that stores water is sampled once: result

27 Dec 2026, native release builds, before (`407167269`) against after, on a shared machine (load 7 to 15).

| Criterion | Result |
|---|---|
| R1 | Met. On a tree of 40 runs, 13 of which bear others, placing and sampling every run took 142 samplings; it takes 53 now, one a run and one more a bearer. The test has since gained a boot at a run's end, which asks for no second sample: 41 runs, 54 samplings. `fork_tests/feet.rs`, seen red before the change. |
| R2 | Met. 12 known trees and 26 that store water, the slow one among them, are the same to the byte. |
| R3 | Met. The slow tree's curves take 0.26 s, its growing 1.2 s. No other tree runs more instructions, the host's measure for it; memory is level. No time was taken on a quiet machine. |
| R4 | Met. `Stages::curve_ms`, and `curveMs` in the package's `diagnostics.timings`. |

## The slow tree

`slow-tree.json` holds its rows. It is the spec's tree drawn again by the script that first drew it. On `b78e4fcf0` it had 237,612 nodes; the known trees it is mixed from changed since, and it now has 249,867.

| | Before | After |
|---|---|---|
| Growing | 1,324 ms (1,214 to 1,408) | 1,160 ms (1,159 to 1,181) |
| Curves | 14,182 ms (14,179 to 38,414) | 265 ms (245 to 273) |
| Instructions, whole build | 140,182 M | 12,955 M |

Three builds each, median and range. "Curves" is everything after growing in a build asked for its curves alone. Others gained as much: explorer tree 31 (939,183 nodes) went from 28.8 s to 0.7 s and tree 214 from 11.6 s to 0.1 s, one build each.

## The same bytes

Each tree was built four ways: curves with leaves and structure; wood with leaves and a field; wood drawn from its curves with bark ages; and curves over a wood floor with the motion rig. The debug text of every artifact was hashed. All 152 lines agree. Explorer tree 31 refuses its leaves before and after alike (`foliage connector length`), so for it two of the four ways compare only the refusal.

## No other tree slower

The instructions of a whole build were counted; they repeat to 0.01 % under any load. The first version ran 0.2 % more on the spruce because one function was no longer inlined. With that restored, none of the 12 known trees runs more than before. As support, the least processor time of nine builds each, before and after in turn on one core, at load 6 to 10:

| Tree | Instructions | Processor time |
|---|---|---|
| ordinary | -0.24 % | 55 to 51 ms |
| oregon-white-oak | -0.34 % | 53 to 52 ms |
| norway-spruce | -0.03 % | 556 to 556 ms |
| scots-pine | -0.01 % | 431 to 427 ms |
| japanese-maple | -0.14 % | 178 to 174 ms |
| european-beech | -0.40 % | 163 to 163 ms |
| silver-birch | -0.24 % | 112 to 110 ms |
| weeping-willow | -0.24 % | 175 to 176 ms |
| date-palm | -0.24 % | 50 to 50 ms |
| yoshino-cherry | -0.29 % | 96 to 97 ms |
| telperion | -0.06 % | 734 to 740 ms |
| laurelin | -0.10 % | 609 to 610 ms |

The largest rise is 1.2 %, under the 5 % the host set as worth looking into.

These builds were asked for their curves alone, linked as a release. Counted later on 27 Dec 2026, a build asked for the mesh and its leaves runs less too: Norway spruce -0.01 %, silver birch -0.11 %, date palm -0.13 %, European beech -0.18 %. In the `ci` profile, which ships nowhere, the same four run 0.7 to 0.9 % more.

Peak memory of the largest known tree, the Norway spruce at 185,986 nodes, was 92 to 93 MB before and after, five runs each. A tree that stores water keeps 24 bytes a run more.

## The slow fillets, looked at but not touched

`Curve::prepare_fillets` was slow on random trees 299 and 930 as drawn at `5047b72f2`. Both numbers draw other trees today and take 0.02 s, so nothing was measured. In the code it is not this fault: it samples no path, and it already keeps one index a bearer. It does put each finished table, about 2 kB, into the middle of a sorted list, so its cost there grows with the square of the tables. Whether that is what was slow is unknown.
