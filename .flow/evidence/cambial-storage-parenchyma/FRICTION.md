# Friction: cambial-storage-parenchyma

## 2026-12-15 — the full gate is red on master

Doing: the one closing `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` on the production commit.

What slowed it: five GPU tests in `telperion-render` fail, and it took a second worktree, a second `target/` and a from-scratch render build to learn that all five fail on untouched master `929bdacd7` with the same numbers: `forest::felling::tests::gpu::the_log_is_drawn_lying_where_the_fall_put_it`, `forest::foliage_select::tests::fresh_close_view_sizes_output_without_frame_zero_clipping`, `forest` `batched_forest_enforces_max_heroes_reports_memory_and_keeps_draws_low`, `prefix_lod` `crown_coverage_is_preserved_across_prefixes`, `thinning` `a_crown_of_small_leaves_draws_fewer_and_covers_the_same`. CI does not run them (no adapter), so master merged red for a machine with a GPU.

Cost: about 25 minutes of gate plus 6 minutes of base build, and the gate cannot go green on any branch until they are fixed.

What would have removed it: a record of the gate's state on master (a receipt or a line in the last merged spec), or the five tests fixed where they broke (PRs #243 to #246 touched the forest and foliage selection).

## 2026-12-15 — two guarded-row counts live outside the core crate

Doing: adding two `/traits/wood` rows.

What slowed it: `crates/telperion-tune/tests` and two documents hold the literal count of wood rows (26). No narrow core test reads them, so the first review round found them, not a test run.

Cost: one review finding and a rerun.

What would have removed it: the tune tests counting the catalogue's `/traits/wood/` rows instead of holding a literal.
