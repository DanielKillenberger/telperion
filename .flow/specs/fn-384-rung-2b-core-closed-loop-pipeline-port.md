---
id: fn-384-rung-2b-core-closed-loop-pipeline-port
title: "Rung 2B: Core Closed-Loop Pipeline Port"
---

# Rung 2B: Port Closed-Loop Grower & Realizer into `telperion-core`

## Goal
Promote the validated Rung 1A/1B closed-loop carbon/hydraulic/mechanical tree grower, cell-centered 0.5 m 9-ray light lattice, light-guided meso-twig realizer, and composite botanical spray packer into `crates/telperion-core` as the single production pipeline (`pipeline::build`, `mesh::build`, `mesh::drawn`), wiring all eight shipped presets (`ordinary`, `oregon-white-oak`, `norway-spruce`, `european-beech`, `silver-birch`, `date-palm`, `telperion`, `laurelin`), continuous `blend::families` / `blend::centroid` walks, and `/supernatural/*` scale, bias, material, and bloom traits.

## Architecture (verified against codebase)
- `Family` gains `pub growth: GrowthTraits` declared via `crate::catalogue::rows!` under `/growth/*` (63 continuous scalar rows, wire IDs `369..=431`, well inside `GROUP_LIMIT = 128`, `Blend::Linear` automatic in `blend::families` and `blend::centroid`). Zero species enums or species branches anywhere in generator or renderer.
- `crates/telperion-core/src/pipeline/grow/` owns the entire Stage 2 closed-loop growth engine and realizer, with every file under 400 lines:
  - Growth engine: `traits.rs`, `trait_curves.rs`, `rng.rs`, `arena.rs`, `light.rs` (cell-centered `(x, y)` +0.5 lattice removing `fn-379`'s +11% drift), `mechanics.rs`, `sag.rs`, `propose.rs`, `sinks.rs`, `solver.rs`, `deficit.rs`, `pass2.rs`, `explicit.rs`, `engine.rs`.
  - Realizer: `curve_ops.rs`, `spray.rs`, `foliage_pack.rs`, `twigs.rs`, `convert.rs`.
- Single pipeline (`docs/pipeline.md`, AGENTS.md Design Principles):
  - `pipeline::skeleton` runs `pipeline::grow::grow(&input)` directly (no fallback to `telperion_space::grow`).
  - `convert.rs` converts the grown `BenchTree` into `Tree` (subdivided structural runs with `fn-360` fork girth easing + carried light-guided meso-twigs + outer-tip `Bloom` records when flowering > 0 + `/supernatural/scale` + `/skeleton/bias/supernatural` writhe/spiral field), and attaches compact carried cauline spray placements (`CarriedSprays`) when `cauline_frac > 0`.
  - `pipeline::clothe` hangs palm diamond leaf bases and frond/skirt rachises when `leaf_bases > 0` / `rosette_fronds > 0` (dormant on woody presets, continuous on `oak -> palm` hybrids).
  - `pipeline::drawn::outputs` sweeps wood (`Curve` + optional CPU `SurfaceMesh`) through one unified `surface::curve` / `surface::build` path, builds the composite spray element (`cauline_frac > 0`) or raw leaflet element (`cauline_frac == 0`), merges cauline spray instances (`<= 32,000` optical area-conserving) and rosette foliage instances into one `Instances` buffer with one `Reference`, and runs existing `drawn::organ`, `stage::field`, and `stage::structure`.

## Requirements & Acceptance Criteria
- **R1 (Continuous catalogue-backed traits & 8 presets):** All 63 growth traits are declared in `catalogue::rows!` under `/growth/*`, validated in `Family::validate`, blended linearly by `blend::families`, and populated across all 8 `.values` presets (`ordinary`, `oregon-white-oak`, `norway-spruce`, `european-beech`, `silver-birch`, `date-palm`, `telperion`, `laurelin`).
- **R2 (Single production pipeline):** `pipeline::build`, `mesh::build`, and `mesh::drawn` route every tree exclusively through `pipeline::grow`, supporting woody dicots/conifers, monocot palms, continuous hybrid walks, and supernatural scale/bias/materials/blooms with zero species branches.
- **R3 (Performance & parity):** Age-40 native `mesh::drawn` builds complete under 85 ms for all five real species (`oak`, `spruce`, `birch`, `beech`, `palm`) and `ordinary`; rendered stills of all 8 presets + 4 walks directly from `telperion_core::mesh::drawn` match Rung 2A visual fidelity and draw Telperion/Laurelin blooms and legendary scale cleanly.
- **R4 (Workspace gate):** `cargo test --profile ci --workspace --no-fail-fast` passes cleanly after updating stale `telperion-space`-only assertions, with all new files under 400 lines.
