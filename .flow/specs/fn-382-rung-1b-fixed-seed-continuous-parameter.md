---
id: fn-382-rung-1b-fixed-seed-continuous-parameter
title: "Rung 1B: fixed-seed continuous parameter walks and date palm on the closed-loop bench"
---

# Rung 1B: fixed-seed continuous parameter walks and date palm on the closed-loop bench

## Conversation Evidence

> user (27 Nov 2026): "rung 2 sounds good but the bench didn't have the visual fidelity that I'm looking for. Trees aren't convincing. The previous .2.0 implementation looked better (though still not at the level i'd like) with much worse performance. How would you square this?"
> user (02 Dec 2026): "ok" (accepting Rung 1A `fn-381`)
> user (02 Dec 2026): Selected "(Recommended) Rung 1B in bench/ first: fixed-seed continuous parameter walks + date palm (Corner's monocot model), then Rung 2"

Follows `fn-381-rung-1a-convincing-four-species-visual` (closed 02 Dec 2026 with oak, spruce, birch, and beech all passing visual review at `35.9-79.8 ms` age-40 total time, `<= 14.8 ms` full CPU realization, `20/20` unit tests, and `0/12` perturbation collapses).

## Goal & Context

Prove full continuous tree-space generality on the fast standalone closed-loop bench inside `bench/` before porting into production `crates/` for Rung 2 (`0.2.0`):

1. **Date palm (*Phoenix dactylifera*, Corner's model) as one continuous point in `Traits`:** Add an unbranched monocot tree (`secondary_growth = 0.0`, `cauline_frac = 0.0`, `rosette_leaf_cap > 0`, fixed columnar `primary_radius_m = 0.297 m`, apical rosette fronds + skirt + 256 diamond leaf-base boots) with zero species switches, zero regression on the four Rung 1A woody species, and visual fidelity matching `date-palm` references and PR #163's palm bar.
2. **Fixed-seed continuous parameter walks (`Traits::lerp`):** Prove that walking continuously between any pair of species at a fixed seed changes the tree by degree with zero endpoint jump (`t = 1e-5` and `t = 1 - 1e-5`), zero interior collapse, and visually smooth 5-frame transitions across four contrasting pairs (**Oak -> Spruce**, **Oak -> Birch**, **Beech -> Spruce**, and **Oak -> Date Palm**).

Verified codebase facts checked before writing this spec:
- `bench/src/` already uses pure lineage-keyed hashing (`key_mix(s.key, year, TAG, idx)`) with zero shared sequential RNG state (`bench/src/rng.rs`, `propose.rs`, `sinks.rs`).
- `Traits::primary_radius_m` already exists (`bench/src/traits.rs:155`), currently read only by `sag.rs`.
- Three concrete continuity step-cliffs exist in current `bench/src/` code: `ring_n` `.round()` in `bench/src/trait_curves.rs:106`, hard `whorl_strength > 0.0` leader-droop gate in `bench/src/twigs.rs`, and hard `base_area < 5e-4` conifer-frond cutoff in `bench/src/spray.rs:174`.
- `telperion_core::pipeline::executor::expand` (`crates/telperion-core/src/pipeline.rs:308`) and `telperion_core::blend::families` (`crates/telperion-core/src/blend.rs:29`) are public APIs already available to `bench/` without modifying `crates/`.

## Acceptance Criteria

All work stays strictly inside `bench/` and `.flow/` on local branch `fn-376-closed-loop-bench-v2-implementation`. Zero edits to `crates/`, `src/`, `harness/`, or `master`.

- **R1 (Zero-branch continuous architecture and file discipline):** Zero species enums, name matches, or species-specific branches in shared `bench/src/` code. Every `.rs` file stays strictly `< 400` lines. Zero compiler warnings. All existing Rung 1A unit tests plus new Rung 1B tests pass under `cargo test --manifest-path bench/Cargo.toml --release` and `--release --features stills`.
- **R2 (Monocot / Corner's model physics and bit-identical Rung 1A preservation):**
  - Add continuous, dormant-at-default traits `secondary_growth` (`1.0` default), `cauline_frac` (`1.0` default), and `rosette_leaf_cap` (`0.0` default) to `Traits`.
  - When `secondary_growth == 1.0`, `cauline_frac == 1.0`, `rosette_leaf_cap == 0.0`, all four Rung 1A species (`oak`, `spruce`, `birch`, `beech`) remain bit-identical in `grow()`.
  - Add sourced `Traits::palm()` (*Phoenix dactylifera*, `fn-196/SOURCES.md` & `date-palm.values`): unbranched monopodial stem (`branch_readiness = 0.0`, `secondary_growth = 0.0`, `cauline_frac = 0.0`, `primary_radius_m = 0.297 m`, `leaf_years = 5.0`, `rosette_leaf_cap ~ 118 m^2`).
  - Moving apical rosette cohorts transfer cleanly onto the newly laid continuation apex in `apply_commit`, preserving `max_eps_flow` and `max_eps_stock < 1e-5` (target `< 1e-12`).
  - Age-40 12-seed `date-palm` bounds: stem height `12-18 m` (A1 `30-45 cm/yr`), DBH `52-65 cm` (`primary_radius_m = 0.297 m`, P7), crown leaf area `80-150 m^2` (Zaid & de Wet 2002), `0` lateral branches, `0/12` collapses, grow `< 10 ms`, RSS `< 32 MiB`.
- **R3 (Continuous rosette + diamond leaf-base dressing and palm visual bar):**
  - Extend `bench/src/adapter.rs` (and a dedicated helper module `< 400` lines) so any `Family` with `rosette_fronds > 0 || leaf_bases > 0` dresses the grown stem with continuous apical pinnate fronds, rachises, acanthophylls, withered skirt, and persistent diamond leaf bases (via `telperion_core::pipeline::executor::expand` with `cauline = 0.0` or equivalent zero-duplication integration, benchmarked `< 20 ms` / target `< 15 ms` at age 40), dormant at zero on oak/spruce/birch/beech.
  - Render age-40 `date-palm` stills (`seeds 1001, 1007, 1012`, bare + leafed) on PR #163's palm framing, inspect directly beside `.flow/references/date-palm/` and `sheet-palm-whole.jpg`, and run Claude Opus visual critique.
- **R4 (Smooth fixed-seed parameter walks across all 4 contrasting pairs):**
  - Add `Traits::lerp(a, b, t)` and eliminate the three verified step-cliffs (`ring_n` `.round()`, hard `whorl_strength > 0` leader droop, hard `base_area < 5e-4` spray switch).
  - Verify numeric endpoint convergence (`t = 1e-5` and `t = 1 - 1e-5`) within `<= 2%` of exact `t = 0` and `t = 1` endpoints across H, DBH, spread, leaf area, and segment count on all four pairs (**Oak -> Spruce**, **Oak -> Birch**, **Beech -> Spruce**, **Oak -> Date Palm**) at age 40, seed `1001`.
  - Verify 9-step interior smoothness (`t = 0, 0.125, ..., 1.0`) on all four pairs: `alive == true` everywhere, `max_eps_flow` and `max_eps_stock < 1e-5`, zero crashes or NaNs, and `< 100 ms` total grow + realize per frame.
- **R5 (Walk-strip contact sheets, Opus evaluation, and owner viewer):**
  - Render 5-frame (`t = 0.0, 0.25, 0.50, 0.75, 1.0`) fixed-seed walk strips (seed `1001`, age 40) for all four pairs using `Traits::lerp` paired with `telperion_core::blend::families`, plus the 3-seed `date-palm` contact sheet.
  - Inspect all sheets directly, evaluate with Claude Opus against references and PR #163, commit final concise summaries and sheets under `.flow/evidence/fn-382-.../`, and serve a side-by-side HTML viewer for owner sign-off.

## Kill Lines (Stop and Escalate)

1. `executor::expand` on a 40-node palm stem exceeds `25 ms` due to CPU wood sweep -> switch to lightweight curve+rosette realization inside `bench/` rather than editing `crates/`.
2. Any walk pair shows `> 5%` jump at `t = 1e-5` or `t = 1 - 1e-5` -> locate the exact discrete threshold via single-row probe (per `fn-231` friction lesson) before writing a workaround.
3. Any change alters Rung 1A oak/spruce/birch/beech `grow()` numbers -> stop and restore exact dormancy at default trait values.

## Boundaries (Out of Scope)

- Editing `crates/`, `src/`, or `harness/` (deferred to Rung 2 / `0.2.0`).
- Bark materials, leaf translucency/interior AO, distance needle LOD, and shadow-map bias fixes in `telperion-render` (deferred to Rung 2 / `0.2.0`).
- Wasm build, Brotli size budget (`<= 250 KB`), R3 direct grower-to-field path, and Telperion/Laurelin supernatural bias field (deferred to Rung 2 / `0.2.0`).
- Offshoots/suckering palm clumps and hanging date fruit infructescences (out of scope per `fn-196`).
