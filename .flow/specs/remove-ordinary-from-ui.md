---
id: remove-ordinary-from-ui
title: Remove Ordinary from user-facing species lists
---

## Goal

"Ordinary" is the engine's neutral parameter baseline, not a species, yet every species list showed it beside the real and legendary trees. Daniel approved Option A on 17 December 2026: every user-facing species list shows the 11 real and legendary species (Oregon white oak, Norway spruce, Scots pine, Japanese maple, European beech, Silver birch, Weeping willow, Date palm, Yoshino cherry, Telperion, Laurelin). `Family::default()`, `Preset::Ordinary` and `ORDINARY` stay as the internal baseline, so the Rust tests, ABI id 0 and older links keep working.

## Acceptance Criteria

- **R1:** `PRESETS` from `telperion` / `telperion/presets` lists the 11 species and not `ordinary`; `ORDINARY` stays exported and `presetById("ordinary")` still resolves it.
- **R2:** Studio's preset cards (LookControls, "11 presets"), Library builtins, Tree Space `BUILTINS` and both Two Trees dropdowns list the 11 species and no Ordinary.
- **R3:** MCP `list_presets`, both the session-less Worker reply and the Studio tab's reply, returns the 11 species; a `query: "ordinary"` returns none.
- **R4:** Older links still open the Ordinary tree with no warning: `?species=ordinary`, `?preset=ordinary` and `/tree/ordinary` decode to the Ordinary family, keep their seed, age and row overrides, and the page writes them back as `/tree/ordinary` rather than beech plus rows. A `?tree=ordinary` Library link opens it offline. Saved looks and recipes written against `species=ordinary` still load through `fromRecipe`. [inferred: `/tree/ordinary`, `?preset=` and `?tree=` share the cause of the named `?species=` case]
- **R5:** Two Trees (`?left=ordinary`) and Blend (`?a=ordinary`) no longer accept Ordinary, because their pickers list species; such a link warns `Unknown tree preset: ordinary` and falls back to the defaults, as for any unknown id. [inferred]
- **R6:** `scripts/library-seed.mjs` seeds the 11 species as official Library trees and retires an official `ordinary` row an earlier seed left, and `mcp-seed-library.mjs --synthetic` blends only listed species. `--base ordinary` stays the default for `.values` files, since that is core's default family.
- **R7:** Studio's Side Wall and Topped Trunk scenes grow European beech instead of Ordinary; the render crate's scene tests read the same file and pass.
- **R8:** README and CHANGELOG describe the 11 listed species and the unlisted baseline.
- **R9:** No change to `crates/telperion-core`, `presets/ordinary.values`, `Preset::Ordinary`, ABI ids or generated files; `npm run build`, `node scripts/artifact-budgets.mjs` and `npm run site:build` pass.

## Boundaries

- Out: removing `Preset::Ordinary`, `ORDINARY`, `DEFAULT_PARAMS` or `Family::default()`, and any core test.
- Out: engine-internal and benchmark uses of Ordinary (`scripts/test-studio-export.mjs`, `scripts/benchmarks/*`, `src/field/*.test.ts`), which are not species lists.
- Out: a `default` alias for `ordinary` in MCP (optional in the brief; not added).

## Decision Context

- **One exclusion, at the source.** `PRESETS` filters `ordinary` out of the generated `CATALOGUE`, so every list built on it (cards, Library, Tree Space, Two Trees, MCP) follows without per-site filters. `workers/mcp/src/catalogue.ts` now reads `PRESETS` instead of `CATALOGUE`. The two Node scripts cannot import `presets.ts` (extensionless TS import), so each filters the id itself, and `tests/public-library.test.ts` holds the seed to `PRESETS`.
- **Router: listed versus openable.** `isPresetId` (single-tree links, encode, defaults) accepts the listed species plus `ordinary`; a private `isListedId` guards Two Trees and Blend. `trees.ts` keeps Ordinary among the `sourceTree` bases, so a legacy Ordinary tree keeps its name and URL and `select_preset("ordinary")` and `?tree=ordinary` still open offline.
- **Scenes on beech, measured.** `the_side_wall_is_the_cores_wall_and_moves_the_crown_away` moved the crown −1.35 m (bound < −0.01 m). `the_topped_trunk_is_cut_at_25_and_raises_a_new_leader` measured a 7.68 m beech at 25, 2.85 m after the 2.51 m cut and 7.92 m at 40. All 5 scene tests passed (`cargo test --profile ci -p telperion-render --lib environment::tests::scenarios`). The cut plane stays at 2.51 m, so `environment.test.ts`'s pinned cut is unchanged.
- **Public Library data.** `wrangler.toml`'s D1 `database_id` is still all zeros, so no production Library holds a seeded `ordinary` row. A local Library seeded before this change does hold one. The seed's first statement now deletes the official `ordinary` row, so seeding again retires it (review round 1, S2). This is a data fix rather than a filter in the API's queries. Official rows carry no capacity charge, so the delete fires no trigger.

Evidence: [RESULT.md](../evidence/remove-ordinary-from-ui/RESULT.md).
