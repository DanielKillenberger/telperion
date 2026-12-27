# Friction

- 27 Dec 2026: the Studio does not start on a Mac. `apps/studio/GrowerDev.tsx` imports `./Report`, and a file system that ignores case finds `report.ts` before `Report.tsx`. Cost 10 minutes. Writing `./Report.tsx`, or another name for one of the two, removes it.
- 27 Dec 2026: a second worktree whose `node_modules` is a link to the first loads the first one's packages in the browser, because the workspace links resolve there. Cost 5 minutes. A script that makes a worktree with its own links would remove it.
- 27 Dec 2026: GPU timers give negative durations on this Mac, so frame times are wall clock and need a quiet machine, which four workers rarely leave. Cost about 30 minutes of repeats.
- 27 Dec 2026: `organ_coverage` and `transmission` fail on this Mac on master as well. Each cost a run on the base to find out.
- 27 Dec 2026: the renderer has no eight-side measure of cover; `far_cover.rs` looks from one. A probe had to be written, and it takes two minutes a tree.
- 27 Dec 2026: nothing tells which mesh, group size and stage of change the forest draws a leaf at. Finding the cause of the maple's thin stretch took a dozen trial builds of the render crate, four of them for wrong guesses. A readout of those three counts for a view would have named it in one run.
- 27 Dec 2026: with other workers on the Mac (load 16 to 35) a cover test of 20 s took 60 to 125 s, near the gate's cut of 120 s. Cost about 15 minutes of repeats. The host's word when the machine is quiet would remove it.
- 27 Dec 2026: the birch's thinner step was first laid to the smaller copies of the outline picture, a spec was written on that and a repair built, and the first comparison in the browser showed the repair to be the harm. Cost about 50 minutes. Exchanging the copies in a page before writing the spec, a run of one minute, would have shown it.
- 27 Dec 2026: `three-steps` compares a step with the full tree, but no tool says how a step fares with its outline cut and uncut, or with one sample a pixel. Three scratch pages had to be written, about 15 minutes.
- 27 Dec 2026: a frame-time comparison served master's Wasm to this branch's JavaScript, which reads a field master does not write and so drew master's steps uncut. Its result was reported and had to be taken back. Cost about 20 minutes and a card run. A build number both sides check would have refused the pair.
