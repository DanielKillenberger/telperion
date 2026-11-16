# The website's tree: the route and its checks, 16 Nov 2026

Host's plan (Fable), written 16 Nov 2026 at 18:25, before any reading or run. Nothing here is built. Nothing enters the candidate before the owner has seen stage 3's result.

## The owner's bar

16 Nov 2026: "so my main concern now is that the website integration regressed in terms of performance. I think i can accept beating that and we move towards a forest in later releases." and "i really don't want .2 to regress. I want it to be able to serve the website.."

Where the candidate stands: `RELEASE-CHECKS.md`, "Per-tree time in Wasm through the package entry, against 0.1.4": 2.7 to 325 times 0.1.4's time (14 Nov, loaded machine).

## The route

A coarse tree grown by the one grower with less to do: fewer, longer shoots, each carrying stand-in leaf and wood for the side shoots it does not grow. It is the only route in the records that met 0.1.4's time (fn-329: oak 164 ms, birch 219 ms in Wasm; spruce 726 ms, 3.4 times over), and it held the full tree's six medians within 3 to 5% (fn-334 RESULT.md, the "tuned" rows). It was deleted in fn-367 because its values were tuned per species by hand and search (owner, 3 and 9 Nov).

**The open piece:** the stand-in values for any parameter set, with no hand in them. fn-334 showed they cannot be computed from the species' tables. The candidate idea: one procedure, run by code offline, the same for every parameter set, that sets the values so the coarse tree's measures match the full tree's on that parameter set. The owner, 13 Oct 2026: "i have no problem baking things offline that ship as part of the engine". Whether this is inside "nothing per species, nothing hand tuned" is the owner's to rule; the host reads it as inside (the procedure is general, its output is data) and has asked.

## What is not known (16 Nov 18:25)

- Whether coarsening still holds on today's grower. The balance, the upkeep, the tip's extension and the sapwood have all changed since 9 Nov.
- How the old rows were found, how many grows a search took, and whether a search can run without a person choosing its start and its weights.
- Why the spruce stayed 3.4 times over, and whether anything short of a new idea closes it.
- Why presets without rows ran slower at the coarsest setting than whole (Laurelin, the beech), and what the route does for the ordinary tree and the Two Trees, which never had rows.
- Whether 0.1.4's times are a like-for-like bar: it grows by another method at its own ages (100; the birch 70).
- What the voxel grove looks like from a coarse tree: nothing draws it without a window (fn-336, 9 Nov).

## Stages, each with its bar written before it runs

**Stage 1, the reading and the paper check.** A reader answers the unknowns above from the code before fn-367 and the evidence of fn-324 to fn-334. The host writes the calibration procedure. Codex attacks it. Pass: no finding that the procedure needs a person's choice per species, and no finding that today's grower has removed what coarsening relied on.

**Stage 2, the oak only, throwaway.** Coarsening restored on a probe branch on today's grower; the procedure run by code on the oak. Bars:

- **W1, time.** The site's call in Wasm by RELEASE-CHECKS.md's protocol on a quiet machine, seeds 1, 1234, 5678: at or under 0.1.4's on each seed.
- **W2, the tree.** On twelve seeds the procedure did not see: height, spread, trunk, limbs, shed and leaf area medians within 10% of the full tree's. The host views the sheet beside the full tree's and says first.
- **W3, no hand.** The procedure ran from a command with no argument that names or depends on the species.

**Stage 3, every preset and one made-up tree.** The same command on all eight presets and on the made-up parameters of fn-372's `madeup.traits` mapped to a family (if that mapping needs judgment, a random blend of two presets takes its place). W1 for every species 0.1.4 has; W2 and W3 for all; no preset slower coarse than whole. A species that misses W1 is reported with its size and where its time goes.

**Stop rule.** The oak failing W1 or W2 in stage 2 ends the route. A miss in stage 3 goes to the owner with its numbers; it does not end the route by itself.

## What this does not give

The coarse tree and the full tree of one seed are two trees. That serves the website. It does not serve a forest walked through, which stays for later releases (owner, 16 Nov).

## Closed by the owner, 16 Nov 2026 18:26

"i don't think we want to restore that.." and "we got rid of it for a reason". The route above is closed before stage 1 finished; the reader was stopped and left no file. The host's error: it proposed again, with only the source of its values changed, a mechanism the owner had ruled out on 3 and 9 Nov and that was deleted on 14 Nov. The bar stands (0.2.0 must serve the website); no route to it is evidenced.
