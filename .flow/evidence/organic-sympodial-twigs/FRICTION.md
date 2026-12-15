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

## 15 Dec 2026, 00:20: short nodes cost leaf area again, four rounds

Doing: the second geometry pass, nodes from 17 cm to 9. What hindered: the same blind spot as on 14 Dec. A spray is shrunk to its span in `foliage_pack.rs`, so the first build at 9 cm lost 61% of the birch's leaf area, 54% of the willow's and 26% of the beech's, and each remedy (a collar that does not eat the first internode, a spray axis capped to the straight wood, span weights by what a span can seat) had to be found by building six trees and summing scales. Cost: four rounds, about 60 minutes. What would remove it: the packer reporting, per build, how many sprays it shrank and by how much, so the twig layer's author sees the cause and not only the sum.

## 15 Dec 2026, 00:50: the headless camera cannot frame one twig

Doing: the two sky-silhouette stills the host asked for. What hindered: `--camera` always looks at a point on the tree's axis (`targetHeight`) and its elevation stops at -20 degrees, so a spray is in frame by luck. Six sheets of candidates (azimuth, target height, field of view, distance) to find one spray of each species against clear sky. Cost: about 30 minutes and some 60 renders. What would remove it: a camera given by eye and target points in metres, or `--frame-node <id>`.

## 15 Dec 2026, 01:20: a regression seen only in the last full gallery

Doing: tuning by the oak and maple macros between measurements. What hindered: I rendered only those four stills each round, and a willow whip standing 1.3 m straight up over the crown showed only when all 28 were rendered for the record. Cost: about 25 minutes to trace (crook sampled at a whip's long internodes) and re-render. What would remove it: rendering the 12-still bare sheet every round; it takes three minutes on the GPU. I do that now.

## 15 Dec 2026, 01:55: the six-species report does not see the pine

Doing: the all-preset foliage check for the record, after review round 4. What hindered: the Scots pine, the one shipped preset between one and five leaf years, had lost 16% of its sprays, and nothing measured it: `report_six_species_organic_twig_metrics` covers the six gallery species and the pine was last counted by hand in the first build. Cost: about 20 minutes to find and fix (persistence is whole at three years), and it would have shipped had the record not asked for the line. What would remove it: a test that holds every shipped preset's foliage count against its last measured value within a tolerance, in the gate.

## 15 Dec 2026, 01:45: a wait that waited on itself

A shell loop waiting for the gate with `pgrep -f scripts/gate.py` matched its own command line and ran ten minutes after the gate had ended. My slip; `pgrep -x` or waiting on the task's own notification would not have.

## 15 Dec 2026, 02:15: two review rounds on a turn that cannot be continuous

Doing: review rounds 4 and 5. What hindered: a needled fork left by a keyed side and a leafy one by its node's leaf, and I joined the two by a degree of leaf persistence, first as a blend of the two directions, then as a turn round the shoot by the shorter way. The reviewer found the step in each. No turn between two free directions on a circle is without one, which is a paragraph of topology I did not write down before building the second. Cost: one review round, a commit and its test thrown away, about 40 minutes with the re-render. What would have removed it: asking of any new degree between two rules "is there one rule both ends are cases of" before interpolating; here there was (the leaf's place, pressed level by the share of needles), and it deleted the keyed side.

## 15 Dec 2026, 02:40: the limit guard, found by the five-minute run

Doing: the workspace run on round 5's code. What hindered: I had not run `generation_limit_guard` after adding two clamps, though the rule says to run it before any gate; the workspace run named them at its eighth test and went on for five minutes. Cost: none beyond a second commit, since only that test reads the inventory. My slip.

## 15 Dec 2026, 03:05: a test that did not compile without geometry, found by the reviewer

Doing: review round 8. What hindered: the bound test I added in round 7 took its traits from `environment_tests::traits_of`, a module compiled only with the `geometry` feature, so `cargo test --no-default-features --lib` did not compile. The workspace nextest run I use while the gate's own test run is blocked by the two render tests does not build the core without geometry; the gate does, as its own stage, and I had not run the gate on that head. Cost: the eighth review round, the last under the cap. What would have removed it: running the gate on every head that changes code even though its test run cannot pass here, for its other three stages; or a `--stages` flag on `scripts/gate.py` to run the package check and the core without geometry alone.

## 15 Dec 2026, 03:55: a measuring patch that did not apply, read as four results

Doing: the visual gate's round 3 fix, comparing four variants of the bend's share through temporary knobs. What hindered: the knob was patched in by an exact-string script after `cargo fmt` had re-wrapped the line, so the patch matched nothing and four "variants" ran the same code and printed the same figures. I read them as "this knob does nothing" before I looked at the diff. Cost: about 15 minutes and four builds. What would have removed it: a patch script that asserts its match count before it writes, which every one after it does.

## 15 Dec 2026, 04:05: the drawn curve is not the nodes joined up

Doing: moving the test's turn-within-8-cm measure from the nodes' chords to the curve a shoot is drawn as. What hindered: the first two cuts stitched tree nodes into a line and read 193° to 541°. A fork's curve starts one or two millimetres off its bearer's node, and a tenth of the shoots are drawn in several runs that start again at a collar's mouth, so a stitched line doubles back. Nothing says so where `Curve::runs` is defined. Cost: three attempts, about 25 minutes. What would have removed it: a line in `surface/curve.rs` saying a run starts off its bearer's node, and a helper that returns a shoot's drawn line.

## 15 Dec 2026, 04:20: half a pass spent before measuring the still in pixels

Doing: the same fix. The gate stated its defect in pixels on two stills (a 366 px run within 1.36 px). What hindered: I built and measured the fix in metres on the tree (rods, ruled wood) and only then looked at the gate's own feature: the oak's diagonal still read 371 px within 1.5 px, because its one joint turned 1°, which no share of an internode given to a bend can show. The projection that found it (a dump of the drawn wood through the still's camera, matched to the still's twig pixels) took 20 minutes to write and named the shoot at once. It also cost a wrong turn of its own: the maple's still is grown to its preset's age of 48 and my dump to the test's 40, so nothing matched until I read the preset. Cost: about 45 minutes, one extra build and render. What would have removed it: a `--dump-curve` or a pixel-run report on the headless example, so a defect stated in pixels is reproduced in pixels before any rule is changed. A line for a spec, not built here: the example is in `crates/telperion-render/`, outside this build.

## 15 Dec 2026, 04:25: the guard hook and a compound command

Doing: clearing a scratch worktree. What hindered: the `dcg` hook refused a compound command that ended in `rm -rf` of the worktree's directory. It was right to; `git worktree remove` is the command. Cost: one refused call.

## 15 Dec 2026, 04:45: the workspace run came after the review was sent

Doing: round 3's wrap-up. What hindered: I ran the focused tests, sent review round 10, and only then started the whole workspace under the gate's profile. It named two failures of mine the focused set does not hold: `grow::tests::incremental_growth_session_and_within_year_unfolding`, which runs in CI, and the GPU test `thinning::a_crown_of_small_leaves_…`. The first hid a real defect outside the six species: needles on wood that crooks had lost their seats (an oak asked for needles bore 1 shootlet). Cost: the fix and its measurements landed after the first of two allowed review rounds, about 40 minutes, and the reviewer read a diff without it. What would have removed it: the four-minute workspace run before any review is sent, whenever a rule every tree passes through has changed.

## 15 Dec 2026, 04:50: the same `pgrep` wait, again

Doing: waiting for that workspace run. What hindered: `until ! pgrep -f "cargo-nextest"` matches its own command line, the slip already recorded above for the gate. It ran until I stopped it. Cost: about five minutes. The background task's own notification is the wait.

## 15 Dec 2026, 05:10: a continuity test that bounds a slope's noise

Doing: the failing core test. What hindered: its check for "no step at `sectionRoundness` 0.5" asks that the foliage count move under 5% between 0.49 and 0.51. The count falls from 3,004 to about 700 across the walk, about 60 per 0.02 near one half, 4.5% of the 1,342 there, and the allocation rounds to whole shootlets. `a3cdb536d` passes at 3.96% and reads 5.2% two hundredths aside, between 0.42 and 0.44; this build reads 5.14% at the tested place and has no step on a grid of hundredths. Cost: about 25 minutes to tell the real defect (the lost seats, fixed) from the proxy. The test is outside this build's list, so its bound is asked of the host. What would remove it: judging the step against the fall either side of it.

## 15 Dec 2026, 05:35: a proposed check that dropped a sign

Doing: the host-approved rewrite of the continuity check. What hindered: I wrote each fall of the count as an absolute difference, the form the old check had, and proposed it to the host that way; review round 11 found that a rise against the fall then reads as no step. Cost: a second question to the host and a twelfth review round, about ten minutes, on a rule that allowed two. My slip: I tested the proposal on the two builds it had to pass and on no walk it had to fail.
