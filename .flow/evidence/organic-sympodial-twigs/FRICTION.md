# Friction: organic-sympodial-twigs

## 14 Dec 2026, the checkpoint's stills had no cameras

Taking over from `e853d255b`, the before and after stills in `/tmp/telperion-gallery/organic-sympodial-twigs/` could not be matched: nothing recorded the `--camera` each was taken with. I rebuilt the base in its own worktree and rendered both sets again. About 25 minutes. A gallery script kept beside the evidence, or the camera JSON written into `RESULT.md` with each sheet, would have removed it; this build's `RESULT.md` records its cameras.

## 14 Dec 2026, a curved twig costs leaf area, and the twig layer cannot see by how much

`foliage_pack.rs` shrinks a rigid spray to the straight span under it, and the spray's length is set later, in `stage.rs`. So every change to internode length or bend size in `twigs.rs` moved leaf area by a few percent, and the only way to learn by how much was to build the six species and sum the instances' scales. Seven rounds of tune, build and measure, about 90 minutes. A leaf-area line in the six-species report came late; it is in `report_six_species_organic_twig_metrics` now.

## 14 Dec 2026, a hook in a still that was not in the wood

Two hook shapes in the oak macro cost about 30 minutes to trace to one gently curved shoot pointing at the lens. The still could not say which node drew a pixel. I projected the tree's nodes through the shot's camera in a scratch test. A headless flag that prints the node under a pixel would have answered in one run.

## 14 Dec 2026, the guard hook refuses to restore a file from a ref

`git checkout <ref> -- <path>` and `git show <ref>:<path> > <path>` are both refused by the `dcg` hook, also for a tracked file with no uncommitted change. Restoring `attachment_tests.rs` to the base meant editing the hunk back by hand, and building the base meant a second worktree. About 10 minutes. This is the owner's machine setup, reported here and not specced.
