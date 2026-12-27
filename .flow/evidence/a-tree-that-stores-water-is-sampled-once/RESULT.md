# A tree that stores water is sampled once: result

27 Dec 2026, native release builds, before (`407167269`) against after, on a shared machine (load 7 to 15).

| Criterion | Result |
|---|---|
| R1 | Met. On a tree of 40 runs, 13 of which bear others, placing and sampling every run took 142 samplings; it takes 53 now, one a run and one more a bearer. `fork_tests/feet.rs`, seen red before the change. |
| R2 | Met. 12 known trees and 26 that store water, the slow one among them, are the same to the byte. |
| R3 | Met. The slow tree's curves take 0.26 s, its growing 1.2 s. No other tree got slower; memory is level. |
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

Clock times could not tell: the spread was wider than the difference. A first comparison put the spruce about 8 % slower, a later one level. So the instructions of a whole build were counted, which repeat to 0.01 %. The first version ran 0.2 % more on the spruce because one function was no longer inlined; with that restored, all 12 known trees run 0.01 % to 0.40 % fewer than before.

Peak memory of the largest known tree, the Norway spruce at 185,986 nodes, was 92 to 93 MB before and after, five runs each. A tree that stores water keeps 24 bytes a run more.

## The slow fillets, looked at but not touched

`Curve::prepare_fillets` was slow on random trees 299 and 930 as drawn at `5047b72f2`. Both numbers draw other trees today and take 0.02 s, so nothing was measured. In the code it is not this fault: it samples no path, and it already keeps one index a bearer. It does put each finished table, about 2 kB, into the middle of a sorted list, so its cost there grows with the square of the tables. Whether that is what was slow is unknown.
