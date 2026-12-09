---
id: fn-383-rung-2a-renderer-shading-shadow
title: "Rung 2A: renderer shading, shadow filtering, and species-true bark/leaf materials"
---

# Rung 2A: renderer shading, shadow filtering, and species-true bark/leaf materials (`0.2.0` visual fidelity)

## Conversation Evidence

> user (04 Dec 2026): "wow that's good? what's still waiting for this goal?"
> user (04 Dec 2026): "will fidelity improve?"
> user (04 Dec 2026): "go" (approving the 4-step Rung 2 plan starting with Rung 2A on a fresh `rung-2-020` branch/worktree)

Follows `fn-381` (Rung 1A) and `fn-382` (Rung 1B), which proved tree geometry, speed (`15-82 ms` age 40), and continuous fixed-seed walks inside `bench/`, and isolated every remaining visual gap to `crates/telperion-core/presets/*.values` and `crates/telperion-render`.

## Verified Codebase Findings

Checked directly against `.worktrees/rung2` (`06d828994`) before writing this spec:
- `crates/telperion-render/src/shaders/foliage.wgsl` already implements volumetric crown shading (`canopyNormal`, `lightWrap`, `diffuseTransmission`, `crownShade`, `lobeShade` via `mass.rs`), yet `oregon-white-oak.values`, `norway-spruce.values`, and `date-palm.values` leave all five at `0.0`.
- `silver-birch.values` sets `matureRadius = 0.30 m` (`60 cm` DBH, never reached at age 40) and yellow-shifted leaves (`R=0.227, G=0.241, B=0.111`).
- `european-beech.values` sets brown-shifted `leafFront` (`R=0.021 > G=0.0158`) and yellow-tan bark (`B=0.0165`) instead of smooth silver-grey beech bark.
- `norway-spruce.values` sets pastel-cyan `leafBack` (`0.077, 0.188, 0.150`), which bleeds blue-grey across `beech->spruce` walks when combined with beech's `cuticleGloss = 0.18` and `leafSheen = 0.08`.
- `date-palm.values` sets pinkish-tan bark (`0.325, 0.1975, 0.135`, `fissureRed = +0.4375`), `flareRadius = 2.0` (creating a smooth pale base cone), pale frosted dead fronds, and zero wrap/transmission (causing near-black leaflet backfaces).
- `crates/telperion-render/src/shadow.rs` uses `RESOLUTION = 1_024` and `scene/row.rs` defaults `casterStride = 4.0` (which scales remaining shadow-caster foliage sprays by `sqrt(4) = 2.0x` in `shadow.wgsl:31`, producing blocky square-edged shadows behind composite conifer fronds).

## Acceptance Criteria

- **R1 (Species-true bark & volumetric crown materials in `crates/telperion-core/presets/*.values`):**
  - Calibrate all five real-species presets (`oregon-white-oak`, `european-beech`, `silver-birch`, `norway-spruce`, `date-palm`) with authentic bark albedos/relief (grey-brown furrowed oak, smooth silver-grey beech, birch dark fissured base + crisp black lenticels, reddish-brown scaly spruce, weathered dark grey-brown palm with clean base collar) and calibrated volumetric crown shading (`canopyNormal`, `lightWrap`, `diffuseTransmission`, `crownShade`, `lobeShade`) plus natural summer foliage greens and dry brown palm skirt fronds.
  - All preset values pass `telperion-core` range/catalogue validation with zero compiler warnings.
- **R2 (Crisp shadow maps, non-bloated casters, and foliage shading polish in `crates/telperion-render`):**
  - Raise shadow map `RESOLUTION` to `2_048`, set default `casterStride = 1.0` (eliminating `2x` shadow-caster bloat on composite fronds) and `shadowFilterTexels = 2.0` (soft 5x5 hardware PCF).
  - Stabilize grazing needle/leaflet shading in `foliage.wgsl` so spruce outlines read clean without noisy sparkle and palm leaflets show natural shaded greens rather than near-black spikes.
  - All `telperion-render` and `bench/` tests pass (`cargo test --profile ci -p telperion-render` and `cargo test --manifest-path bench/Cargo.toml --release --features stills`), updating any pinned default-constant tests cleanly per AGENTS.md Generator Evolution policy.
- **R3 (Before/after 5-species + walk visual proof and Claude Opus evaluation):**
  - Render all five species (`oak` 40/120/200/300, `spruce` 40, `birch` 40, `beech` 40, `palm` 40) plus the four fixed-seed walk strips (`beech->spruce` blue-grey sheen eliminated!), inspect directly, evaluate with Claude Opus (`--effort high`) against Rung 1A/1B baselines and nature references, iterate once if Opus flags any material/shader defect, and serve a before/after HTML viewer for owner sign-off.

## Boundaries (Out of Scope)

- Porting the closed-loop bench grower into `crates/telperion-core` (Rung 2B).
- Direct grower-to-field (`R3`) and Wasm bundle size/speed budget (Rung 2C).
- Telperion & Laurelin supernatural visual pass and live WebGPU harness verification (Rung 2D).
