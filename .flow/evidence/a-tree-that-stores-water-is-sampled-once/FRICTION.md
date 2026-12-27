# Friction

## 2026-12-27: the tree the spec names was not kept

Doing: recording the baseline.

Hindered by: the spec named the slow tree by its node count alone, and the script that drew it had been removed as scratch. It was rebuilt from the session's log.

Cost: about 5 minutes and five calls.

Would have removed it: the tree's rows beside the spec. They are kept now (`slow-tree.json`).

## 2026-12-27: clock times on a shared machine cannot show "no other tree gets slower"

Doing: comparing twelve trees before and after.

Hindered by: medians of 40 pinned, interleaved runs still differed by 8 % one way and then not at all. `perf` is not installed.

Cost: about 12 minutes and four rounds of runs.

Would have removed it: a small command in the repository that counts a build's instructions, which repeat to 0.01 % under any load. A 40-line script did it here, through the kernel's `perf_event_open`.

## 2026-12-27: an example compiles a file of the core under a root of its own

Doing: the drawing tests before the merge.

Hindered by: `examples/occupancy_audit.rs` takes in `surface/paths.rs` by path, so a new `crate::math` there does not compile. Neither the narrow tests nor the two guards build it; the gate did, after eight minutes of building the workspace, and said "the graphics card, which did not answer".

Cost: about 10 minutes and one gate run.

Would have removed it: the gate telling a failed build from a card that is silent.
