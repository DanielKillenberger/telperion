# Friction: organic-sympodial-twigs

## 14 Dec 2026, the checkpoint's stills had no cameras

Taking over from `e853d255b`, the before and after stills in `/tmp/telperion-gallery/organic-sympodial-twigs/` could not be matched: nothing recorded the `--camera` each was taken with. I rebuilt the base in its own worktree and rendered both sets again. About 25 minutes. A gallery script kept beside the evidence, or the camera JSON written into `RESULT.md` with each sheet, would have removed it; this build's `RESULT.md` records its cameras.

## 14 Dec 2026, a curved twig costs leaf area, and the twig layer cannot see by how much

`foliage_pack.rs` shrinks a rigid spray to the straight span under it, and the spray's length is set later, in `stage.rs`. So every change to internode length or bend size in `twigs.rs` moved leaf area by a few percent, and the only way to learn by how much was to build the six species and sum the instances' scales. Seven rounds of tune, build and measure, about 90 minutes. A leaf-area line in the six-species report came late; it is in `report_six_species_organic_twig_metrics` now.

## 14 Dec 2026, a hook in a still that was not in the wood

Two hook shapes in the oak macro cost about 30 minutes to trace to one gently curved shoot pointing at the lens. The still could not say which node drew a pixel. I projected the tree's nodes through the shot's camera in a scratch test. A headless flag that prints the node under a pixel would have answered in one run.

## 14 Dec 2026, the guard hook refuses to restore a file from a ref

`git checkout <ref> -- <path>` and `git show <ref>:<path> > <path>` are both refused by the `dcg` hook, also for a tracked file with no uncommitted change. Restoring `attachment_tests.rs` to the base meant editing the hunk back by hand, and building the base meant a second worktree. About 10 minutes. This is the owner's machine setup, reported here and not specced.

## 14 Dec 2026, 23:10: the shared gallery directory was overwritten by another session

Doing: copying the round-1 stills aside before re-rendering after the review fixes. What hindered: the oak macro in `/tmp/telperion-gallery/organic-sympodial-twigs/after/` was no longer the still rendered at 22:27 (the sheet built from it at 22:27:50 shows this build, smooth shoots at this build's camera); it showed crisp joints from another camera. Three other worktrees hold twig branches (`feat/organic-sympodial-twigs`, `-2`, `preview/twigs-and-photoreal-bark`) and Antigravity processes were running, so another session most likely renders to the same path. Cost: about 10 minutes of tracing with checksums. What would remove it: a gallery directory per branch or session (`/tmp/telperion-gallery/<spec>/<branch>/`), or the brief naming a path no other run uses. Until then this build keeps a private copy with checksums (`/tmp/twigs3/after-r2/`, `/tmp/twigs3/after-r2.md5`) and re-checks the shared directory before reporting.

## 14 Dec 2026, 23:30: the gate cannot finish on a machine with a GPU

Doing: the closing gate on round 2's head. What hindered: two tests of the render crate failed, both skipped in CI, which has no adapter. `forest::batched_forest_enforces_max_heroes_reports_memory_and_keeps_draws_low` fails on `d834c2460` itself (15 draw calls against 14). `prefix_lod::crown_coverage_is_preserved_across_prefixes` passes on `d834c2460` at 1.499 against a bound of 1.50 for both the oak and the beech, so any change to a crown tips it; here the beech reads 1.517. After a failure the gate reruns the failed set first and runs no suite until it passes, and both tests are in a crate this build may not touch, so the gate cannot be run to its end on the final head. Cost: about 25 minutes (tracing both to the base in its own worktree, a second direct test run). What would remove it: the base green on the owner's machine before a build is dispatched from it, and the coverage bound set with room over its measurement, or the renderer's prefix compensation brought nearer 1.
