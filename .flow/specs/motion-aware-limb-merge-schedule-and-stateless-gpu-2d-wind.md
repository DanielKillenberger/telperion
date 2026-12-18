---
id: motion-aware-limb-merge-schedule-and-stateless-gpu-2d-wind
title: Motion-Aware Limb Merge Schedule and Stateless GPU 2D Wind Grid
---

## Goal

Port NVIDIA's compact 2D GPU wind-velocity grid solver (`vk_forest_ray_tracing` `shaders/scene/wind_update.comp.glsl`) and motion-aware limb-merge schedule (`ommlod_BoneMergeSchedule` concept) into Telperion's `telperion-core` (`MotionHierarchy`) and `telperion-render` (`ForestRenderer` + `Renderer`), upgrading the WebGPU forest & Studio wind from uniform per-tree sway to spatially coherent rolling gust waves with interactive wake/blast emitters while laying the exact stateless rigid-limb foundation future ray-traced instancing requires.

## Acceptance Criteria

- **AC1 — Motion-aware limb merge schedule in `telperion-core` (`motion.rs`):**
  - Extend `MotionHierarchy` (without changing `MotionRig`'s 32-byte layout or breaking existing consumers) with a deterministic motion-error limb-merge schedule (`MotionMergeStep`: child limb index, parent limb index, motion-arc error threshold in metres) ordered from smallest to largest angular/tip displacement error.
  - Given any screen-error budget (or target max rigid limbs `K`), a consumer can resolve a coarsened rigid-limb mapping where every merged child limb inherits its surviving ancestor's transform continuously without species branches.
  - Unit tests verify monotonic error ordering, valid parent links (no cycles, root never merged), and continuity across shipped presets.
- **AC2 — Stateless 2D GPU wind-velocity grid solver (`crates/telperion-render`):**
  - Add a compact 1-pass compute shader (`wind_grid.wgsl`) maintaining a world-anchored 2D wind velocity & gust field (`Rgba16Float`, e.g. `128×128` covering the active forest/camera footprint) driven by global `windStrength`, `windDirection`, `windGust`, gentle terrain/curl turbulence, and an optional small emitter array (camera/player wake, interactive gust blasts).
  - Runs once per animated frame (`<= 0.15 ms` GPU time on RTX 3080) and is skipped when `windStrength == 0.0` and no emitters are active (zero dormant overhead).
- **AC3 — Forest & Studio shader integration:**
  - `ForestRenderer` (`forest_wood.wgsl`, `forest_foliage.wgsl`, `forest_shadow.wgsl`, `forest_water.wgsl`) samples the 2D wind grid at each tree/limb world `(x, z)` so visible rolling gust waves sweep smoothly across 500–1,024 trees and disturb creek water ripples in lockstep with cast shadows.
  - Mid-tier forest trees evaluate coarsened rigid-limb sway from the motion-aware merge schedule driven statelessly by the 2D wind grid, eliminating the discrete jump between full Hero `ForestWindPool` sway and 1-cantilever Far trunk sway.
  - Single-tree `Renderer` (Studio) optionally samples the same wind grid so interactive gust pulses work consistently across Studio and Landscape.
- **AC4 — Interactive wind blast & Landscape/Studio wiring:**
  - Expose a clean API (`add_wind_emitter` / gust pulse) on `WebForestRenderer` and `WebRenderer`, and wire a lightweight gust/wind trigger + wind-field toggle into `apps/landscape` (and Studio where wind controls live) using parameter terminology (never "dials").
- **AC5 — Verification:**
  - Headless stills/video frame deltas prove coherent traveling gust waves across an 8-tree and valley forest with locked wood/foliage/shadow alignment and zero collar detachment.
  - All `telperion-core`, `telperion-render` (`shader_tests`, unit tests), Wasm artifact budgets, and `scripts/gate.py` pass.

## Boundaries

- Owned paths: `crates/telperion-core/src/motion.rs` (and tests), `crates/telperion-render/src/wind*`, `crates/telperion-render/src/forest/{gpu_table,wind_pool,passes,renderer}*`, `crates/telperion-render/src/shaders/{wind,wind_grid,forest_wood,forest_foliage,forest_shadow,forest_water}.wgsl`, `packages/render/`, `apps/landscape/`, `apps/studio/`.
- Keep `MotionRig` (32 bytes) backward-compatible; keep CPU `WindSolver` contact physics and Chaos felling intact.
- Zero species branches, zero artificial tree/limb caps (`generation_limit_guard` stays green).
- Pure WebGPU / WGSL + Rust core; no Vulkan-only RT extensions in this spec.

## Decision Context
- 18 Dec 2026. A late upload at peak gust exposed a canopy and shadow jump, also reproduced in calm air. Coarse and refined sprays use different seats. The host approved fading both existing pages with complementary projected area in the selector and shadows, two extra vectors per tree across the five WGSL layouts, and the matching 208-byte layout pin and two-tree fixture. The [handoff proof](../evidence/motion-aware-limb-merge-schedule-and-stateless-gpu-2d-wind/RESULT.md#streamed-mid-to-hero-handoff) uses a real upload during motion. Generator output and CPU physics stay unchanged.
- 18 Dec 2026. The host approved the shadow cache key and a cached Mid-to-Hero lookup. ForestTree owns the lookup so it survives eviction and resets with the tree. A restored frustum fade and stable caster seats keep animated depth consistent with the visible pages.
- 17 Dec 2026. Host approved companion edits to worker wire, base arenas, shared scene and shadow bindings, browser APIs, proof and documentation. Base pages previously dropped limb ownership. Main Codex Astra high implements rendering, packing, controls and proof per operator routing.

- Adapted from NVIDIA's `vk_forest_ray_tracing` Manifest E (`src/scene/wind_vk.*`, `shaders/scene/wind_update.comp.glsl`) and `ommlod_BoneMergeSchedule`.
- Checked against `origin/master` (`03cec2999`): `crates/telperion-core/src/motion.rs` owns `MotionRig` + `MotionHierarchy`; `crates/telperion-render/src/forest/gpu_table.rs` currently drives 1-cantilever `wind_sway` for Far/Mid trees and `ForestWindPool` uploads CPU-stepped `LimbPose` arrays for close-up trees.
- Visual/shader/generator PR: skip dedicated security review (2026-12-16); run code review on Piniburger Antigravity (`gemini-4-neon`) per operator preference (2026-12-17).

## Open Questions

- None; wind grid stays dormant when `windStrength == 0.0` and no interactive emitters are active.

## Verification

[Headless motion sheets, device measurements and gate results](../evidence/motion-aware-limb-merge-schedule-and-stateless-gpu-2d-wind/RESULT.md) cover the grove, the 1,024-tree valley, the GPU pose probe and the live controls. The local gate remains red with seven existing renderer failures. The shared machine also exceeded its full-run wall budget. On 18 Dec 2026 the coordinator authorized a draft PR with these exceptions, keeping all test thresholds intact.

## Friction

Seven reports, reviewed on 18 December 2026. Scheduling recommendations concern local infrastructure and have no product scope.

- The initial compiler queue had 1 GB free. Continue independent shader work while waiting.
- Eight GB admission then took nine minutes. The narrower compile fit in 4 GB. A browser spent two minutes holding memory for a busy GPU. Request only what a narrow job needs.
- The first gate spent eleven minutes queued and refused edits made during that wait. Commit review fixes before queuing a gate.
- One waiting gate was terminated after three minutes. Keep queue cleanup local to the process and workspace.
- A second termination during compilation cost a further nine minutes in the queue. A monitored user service completed the same resource-limited command.
- The single-tree benchmark defaulted to a desktop window, costing one 100-second attempt. The live harness instructions now set the headless flag explicitly.
- The exclusive GPU queue delayed the headless cadence check by over 45 minutes. Coordinate simultaneous captures and release the GPU lock before waiting for memory, then recheck availability at admission.
