# MCP parameter search: result

Spec: `.flow/specs/mcp-dial-search.md`. Measured 16 Dec 2026 on `feat/mcp-dial-search` at 615e9abe2, against origin/master a7928f30.

## Calls and bytes

Measured through the tab's own tool runner (`run()` in `apps/studio/fit/mcp-tools.ts`) on the opening tree, reply sizes as JSON. Reading the table with `get_parameters` is 7 calls, 393 rows, 121,108 bytes. Each query below is 1 call.

| Query | Calls | Matches | Returned | Reply bytes | Row wanted | Its rank | ms |
|---|---|---|---|---|---|---|---|
| `bottle trunk parenchyma` | 1 | 21 | 21 | 7,730 | `/traits/wood/storageParenchyma` | 1 | 1.8 |
| `multi stem basal` | 1 | 25 | 25 | 9,536 | `/traits/form/basitony` | 1 | 1.4 |
| `plank buttress root` | 1 | 12 | 12 | 3,885 | `/traits/roots/buttress` | 1 | 1.2 |
| `peeling bark` | 1 | 110 | 25 | 8,249 | `/material/peelCurl` | 1 | 0.9 |
| `leaf translucency` | 1 | 134 | 25 | 9,277 | `/material/transmissionStrength` | 1 | 1.3 |
| `weeping droop` | 1 | 10 | 10 | 3,728 | `/traits/form/twigDroopHi` | 4 | 1.6 |
| `wood density` | 1 | 54 | 25 | 7,202 | `/traits/wood/rhoDry` | 2 | 1.1 |
| `flower blossom` | 1 | 62 | 25 | 8,165 | `/bloom/open` | 1 | 1.1 |

One call in place of seven, and 3.7 to 9.5 KB in place of 121 KB (3 to 8 % of the bytes). The two rows not ranked first:

- `weeping droop`: four rows hold `droop` in their key and tie: `/bloom/droop`, `/supernatural/bloom/droop`, `/traits/form/twigDroopLo`, `/traits/form/twigDroopHi`, in catalogue order. All four are in the first four.
- `wood density`: `/material/lenticelDensity` holds `density` in its key and `wood` in its meaning and ranks first; `/traits/wood/rhoDry` and `rhoGreen` hold `wood` in their path and `density` in their meaning and rank second and third.

"bottle" and "plank" match no catalogue word and are ignored; "weeping" and "translucency" match through the alias table (spec, Decision Context).

Bounds: the longest admitted query (200 characters, 12 words, `limit` 60) takes 1.0 ms; the largest reply (60 rows, no query) is 23,127 bytes against the relay's 64 KiB limit. `active_only` leaves 264 of 393 rows on the opening tree.

## Checks

One run on 615e9abe2, inside `telperion-heavy 8 --threads 4`:

- `npm run typecheck`: clean.
- `npm test`: 56 files, 646 tests passed.
- `npm run build` and `node scripts/artifact-budgets.mjs`: every ceiling held (`telperion.wasm` 1,231,685 of 1,338,000 bytes). The growth limit is checked on the pull request, not locally.
- `npm run site:build`: built.

Tests that carry the criteria: `apps/studio/fit/fit.test.ts` "Parameter search" (20 ranked botanical queries, full-match precedence, the alias table held to catalogue words, dormancy, the `get_parameters` filter), `apps/studio/fit/mcp-tools.test.ts` (reply shape, `changed_only` with seed and age, `group`, `active_only`, 17 refusals, the `groups` summary), `workers/mcp/mcp.test.ts` (18 tools, the schema, instructions, a search through the Worker, the Durable Object and the tab's client).

## Local gate

`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` at e3dacd216 failed on `rust-render` and passed everything else (package check, `rust-core`, `rust-tune`, `rust-wasm`, core without geometry, node: 56 files, 646 tests). The test run took 432 s against its 1,560 s budget. Seven render tests failed, each on its retry too:

- `bark_resolution` `grazing_trunks_agree_with_a_box_reduction_at_half_resolution`
- `forest` `batched_forest_enforces_max_heroes_reports_memory_and_keeps_draws_low` (15 draw calls against 14)
- `forest::felling::tests::gpu::the_log_is_drawn_lying_where_the_fall_put_it`
- `forest::foliage_select::tests::fresh_close_view_sizes_output_without_frame_zero_clipping`
- `lobe_shade` `a_lobe_s_face_keeps_its_light_and_its_underside_falls_into_shade`
- `prefix_lod` `crown_coverage_is_preserved_across_prefixes`
- `thinning` `a_crown_of_small_leaves_draws_fewer_and_covers_the_same`

This change touches no file under `crates/`, `src/`, `Cargo.toml` or `Cargo.lock` (`git diff --stat a7928f304..HEAD -- crates src Cargo.toml Cargo.lock` is empty), so the render crate and its tests are the base's. They were not re-run on a checkout of a7928f304, so whether they fail there every time or only on this desk's GPU today is unknown. CI's Tests workflow passed on a7928f304 and does not run GPU tests. They are reported to the host, not fixed here: their thresholds are render and tree decisions outside this spec.

## Not verified

No call was made against a `wrangler dev` relay with a real Studio tab: wrangler is not installed in this checkout. The Worker, the session object and Studio's client run together in Node in `workers/mcp/mcp.test.ts`, which is where `search_parameters` crosses the relay. No client model was re-run against the new instructions, so "Astra calls `search_parameters` first" is the instructions' intent, not a measurement.

## Review

Five rounds on Main Codex, gpt-6.3-astra (another family than the builder, claude-fable-5-2).

- Round 1 (three lenses, 59a72487d): NEEDS_WORK, eight findings, all fixed in c10d373da: F1 several-word `get_parameters` filters skipped meaning matches; F2 `changed_only` missed a seed edit; F3 a partial match could outrank a full one; F4 a dotted dormancy reference was not resolved; F5 the 12-word limit counted distinct words and flags were checked after rows were read; F6 one-letter words and wordless queries; F7 the schema's lowercase group enum and open fields; F8 the unknown-row hint named `get_parameters`.
- Round 2 (c10d373da): NEEDS_WORK, F6 open for a blank query; fixed in 615e9abe2.
- Round 3 (615e9abe2): SHIP.
- Round 4 (0b20bb65a, the rename): NEEDS_WORK. F9 the `draft_engine_gap_issue` description and the engine-gap prompt still said dials; F10 so did prose in two docs, two skills and a test fixture. Fixed in ae095f53d.
- Round 5 (ae095f53d): SHIP. Declined: none.

## Rename

Owner, 16 Dec 2026, before merge: parameters, never dials. `search_dials` became `search_parameters`, `get_dials` became `get_parameters`, `dial-search.ts` became `parameter-search.ts`; this file names them as they now are. The measurements above were taken under the old names and the rename moves no behaviour. `dials_checked` on `draft_engine_gap_issue`, its "Dials Audited" heading and the `tune dials` command keep their names.

After the rename, one run on ae095f53d inside `telperion-heavy 8 --threads 4`: `npm run typecheck` clean; `npm test` 56 files, 646 tests passed; `npm run build` and `node scripts/artifact-budgets.mjs` with every ceiling held (`telperion.wasm` 1,231,685 of 1,338,000 bytes); `npm run site:build` built. The local gate was not run again.


## Friction

One entry in `FRICTION.md`: in a new worktree the gate has no receipts and ran the whole Rust workspace (about 13 minutes) for a TypeScript-only change. Proposed, for the host to decide: receipts a new worktree can read.
