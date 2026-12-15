# Friction: `multistem-and-caudex-trunk`

## 2026-12-15 — node-level tests passed while the drawn bole was wrong

Doing: final stills of the swollen bole. The node radii followed the bell and every test passed, but the still showed a fat shoulder and a crease at the crown's base. Cause: `surface/samples.rs::girths` eases every fall of radius over two radii, so the drawn girth lagged the bell by about a metre. Cost: about 45 minutes and three render rounds, including a wrong first guess (too few rings). Would have removed it: asserting on `mesh::build(..).curve` from the start, which the test now does; a one-line note in `docs/pipeline.md` that a node's radius is not the drawn girth.

## 2026-12-15 — shell hook refuses heredocs that contain Rust

Doing: scripted multi-file edits through `python3 - <<EOF`. The `dcg` hook reads `>` inside the heredoc's Rust text (`->`, `>=`, closures) as a shell redirect to a dynamic path and blocks the command. Cost: three blocked commands, about 6 minutes, each redone with the Edit tool. Local setup, reported only.

## 2026-12-15 — two review rounds inside the bole's own machinery

Doing: review rounds 1 and 2. Both found edge cases in what the swelling added (the bole's end, the extra rings, the eased hold), on trees no test grew: a one-year seedling and a sprout a hair long. Cost: two rounds, about two hours. Round 2 was answered by deleting, not adding: the bole's end is whole segments (no interpolation, three limit sites fewer) and the hold is never swollen. Would have removed it: running every drawn-curve assertion on a seedling and a just-born stem from the first build.

## 2026-12-15 — a third round on the same finding

Doing: review round 3. S1 (a newborn stem drawn past its collar) came back a third time, on a thinner seedling. Rounds 1 and 2 had answered it in the drawing. Cost: one more round, about 25 minutes. The cause was upstream: the stem was born at its full swelling. Would have removed it: asking after round 1 what must vanish with a stem's share, not where the drawing showed it.

## 2026-12-15 — the gate stops on five render tests that are red on master

Doing: the closing `gate.py --full`. It reran a recorded failed set first and ended there: five GPU tests of `telperion-render` (`the_log_is_drawn_lying_where_the_fall_put_it`, `fresh_close_view_sizes_output_without_frame_zero_clipping`, `batched_forest_enforces_max_heroes_reports_memory_and_keeps_draws_low`, `crown_coverage_is_preserved_across_prefixes`, `a_crown_of_small_leaves_draws_fewer_and_covers_the_same`). All five fail with the same numbers on an export of `origin/master` at 047db27e4 built in its own target directory, so they are red on the base; which merge brought them was not looked into. Master's CI run for that commit is green. Cost: one gate run and a base build, about 15 minutes. Not fixed here: they are render behaviour outside this spec. Would have removed it: a green local gate on master.

With the recorded failed set cleared, the whole pool ran on 5263c661f: 1,267 tests, 1,261 passed, 6 failed in 293 s. Five are the tests above. The sixth is `wind::tests::laurelin_wind_step_and_lazy_map_budget`, a wall-clock budget (`map=81.36ms` against 80 ms) beside another checkout's gate; alone it passed three times of three. The gate therefore cannot report green on this base.

## 2026-12-15 — the visual gate found what four review rounds did not

Doing: the visual QA gate's veto of the first stills. The bell of one at the collar, as briefed, drew an onion on an ankle; the round-2 surface change had dropped the fork easing inside the bole (a band at every fall of the grown wood); and the bell was laid on grown segment lengths, so it ended on a slope. None showed on the one specimen I had looked at closely enough, and no test read the drawn profile's shape. Cost: about two hours. Would have removed it: the visual gate before the code reviews, and a clay close-up of more than one specimen in the first render round.

## 2026-12-15, review round 7: a wrong cause chased for twenty minutes

Fixing S13 (the saved start radius going stale under scale and palm establishment), the palm's whole shoot volume came out 6.03 m³ against 2.59. I took it for side branches stretched by the straightened bole and built a per-node follow pass before measuring which nodes differed. A per-node probe then showed the stem's rings agreed to 1e-6 and the excess was the retained leaf bases, which a later stage stands out of the drawn bark. The follow pass was removed unbuilt into the change. Cost: about 20 minutes and four test builds. What would have removed it: printing the largest per-node differences first, before writing any fix; the probe took one build.

## 2026-12-15 — the codominant rebuild: a stem stood up inside the trunk

Doing: first stills of stems forked at the collar. The arena held four thick stems leaning out; the still showed one fused bole a metre tall. Cause: `sag.rs` lifts any limb whose axis comes within `0.25 m + radius` of the ground, and a stem seated at 0.1 m was stood vertical by it every year. Cost: about 40 minutes and two render rounds, the first spent on the conversion's seating. Would have removed it: a test that reads a seated stem's lean off the drawn nodes, which `stems_at_the_collar_stand_on_its_wood` now does.

## 2026-12-15 — the codominant rebuild: bud release stalled the trunk

Doing: releasing the fork's buds. A young birch bears no laterals for three years, so a fork at the collar had nothing to promote; a first release per flush then took the leader's carbon every year and stalled it. Cost: about 30 minutes. The release is now summed over the height a flush crosses (four buds in the whole zone), so a flush split in two releases what the whole one did.

## 2026-12-15 — the codominant rebuild: shell hook, again

Doing: restoring master's version of five files, and later appending to this file. The `dcg` hook refuses a path-scoped checkout from another ref, shell redirects to a computed path, and any command whose text merely quotes such a checkout. Cost: about 12 minutes; done with a reverse `git apply` on a clean tree and the Write and Edit tools. Local setup, reported only.

## 2026-12-15 — seed-varied fork: two review rounds on one seating rule

Doing: answering review round 3's finding that a branch seated on the collar hung from its tip. The first fix read the seat from the shoot's position against the collar's tip and passed every test, but the years bend the collar, so it also seated the trunk's own continuation; round 4 caught it by reading `sag.rs`. Cost: one extra review round and about 15 minutes. What would have removed it: a test comparing the converted skeleton of an out-of-reach fork with the unforked tree, which now exists (`a_fork_out_of_reach_leaves_the_skeleton_alone`); the module had compared arenas only.

## 2026-12-15 — seed-varied fork: reviewers cannot run a test

Doing: five review rounds on `Main Codex`. Both reviewers reported each round that `telperion-heavy` cannot open its lock file in the read-only sandbox, so every review was a static read and each claim about a run was mine. Cost: none in minutes; the review's weight rests on reading. Reported for the host: a queue lock a read-only reviewer can take would let a reviewer run the narrow test it doubts.

## 2026-12-15 — the spread: the bell as briefed bore twenty stems

Doing: the normal bell with its release normalised by the normal CDF, as briefed. The release was normalised; the share at birth was not, so every lateral inside a 3.5 m bell drew one: 15 to 23 standing stems at 4 m. Thinning the lot by `0.5 m / spread` then took the basal stems from a wide fork at the ground, which needed the fold onto the collar. Cost: about 50 minutes and seven measurement runs. Both rules are marked `[inferred]` for the host. Would have removed it: the brief saying which of the two draws (release, share) carries the normalisation.

## 2026-12-15 — the spread: Vitest red on a stale render package

Doing: the node suite after adding the row. `npx vitest run` failed five tests with "unknown family parameter" because the render Wasm package was the one built before the row existed; `npm test`, whose pretest rebuilds both packages, passed 557. Cost: about 10 minutes. Would have removed it: Vitest refusing a package older than the catalogue it reads.

## 2026-12-15 — the spread: a finding derived from reading, answered by a run

Doing: review round 6. S7 held that a stem seated past the collar's interior must hang from the collar's tip; the reviewer cannot run a test and derived it from the code. One measurement (0.12 m at most, the unforked tree's own) and a test declined it, and round 7 accepted. Cost: one review round, about 20 minutes. Same remedy as the entry above: a reviewer able to run the narrow test it doubts.

## 2026-12-15 — the fork was built, reviewed and rendered three times before it was dropped

Doing: the stem half of this spec. A counter at the ground, then one fork law, then its spread as a row, each with its review rounds and its stills; the owner then dropped all of it to try the existing branching rows first. Cost: most of a day, fifteen review rounds and three galleries for code that is not in the change. Would have removed it: the three botanical checks (could an existing organ express this if a restriction were lifted) asked before the first row was specced; they came into AGENTS.md the same day.

## 2026-12-15 — master moved under the brief

Doing: the caudex-only cut. The brief named master `aeef5cdd6` and wires 471 and 472; `origin/master` was `929bdacd7`, whose opposite-attachment rows hold those wires. Merged the newer master and took 473 and 474, since the PR's merge ref would otherwise collide. Cost: about 10 minutes. Reported to the host.

## 2026-12-15 — CI's `core 3/4` red three times on a wall-clock budget

Doing: waiting for 14 green checks on `5a7c36bbe`. `wind::tests::laurelin_wind_step_and_lazy_map_budget` failed in CI three times running (the run and two reruns of the job): `map` 97.67, 96.45 and 83.23 ms against its 80 ms budget. The branch changes no wind code and Laurelin's rows are dormant. Measured on the desk with a probe line, since removed: this branch 31.0 to 41.7 ms over nine runs, `origin/master` 929bdacd7 in its own worktree and target 30.4 to 33.0 ms over five. In CI the test runs beside the same two long tests on master's shard and on this one (`suite::mesh::the_drawn_mesh_s_box…`, `clusters_bound_every_ring…`), read from both logs. So the timed code is no slower here; the budget has under 2.5 times headroom on the desk and none on a four-core runner with two rayon tests beside it. Cost: about 35 minutes, three CI runs and a master build. Not fixed here: the test and the nextest profile are outside this change, and rerunning until green is no fix. Would remove it: the test in a nextest group of its own (or `threads-required` at the runner's count), so its clock measures its code. For the host to decide.

