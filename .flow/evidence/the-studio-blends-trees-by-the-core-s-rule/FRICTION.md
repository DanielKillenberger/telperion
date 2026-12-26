# Friction

- **26 Dec 2026, live timing.** Waits for card memory were longer than the work: 10 min for a 4 min drag run, then 9 min for the control. The first of them was lost, because the wait ran inside a foreground shell of 10 minutes that ended as its turn came. Remedy: start a queued card job in the background; `docs/heavy-queue.md` could say so for jobs that need not outlive the session.
- **26 Dec 2026, live check.** MergeFoundry's browser finds no WebGPU adapter, so the page had to be walked by a separate headless script. About 10 min. A local setup matter, not this repository's.
- **26 Dec 2026, tests.** `vitest` builds a release example before the first test, also when it is started outside the queue; one run compiled there for about 50 s. Remedy: a line in `docs/heavy-queue.md` that the node suite compiles.
- **26 Dec 2026, live check again.** The walk script took "Preparing the picture…" for a finished tree and waited 30 s a step for text the phone layout does not show: one lost run of 2.5 min. Remedy: one attribute on the stage that says a tree is drawn, for every live script to wait on.
- **26 Dec 2026, gate.** The gate's first half failed on c54193184 on a busy desk, not on the change: one wind test hit its 120 s limit and the run took 1,447 processor seconds against 1,140. About 25 min. Remedy: none without a queue, other than a rerun when the desk is calmer.
