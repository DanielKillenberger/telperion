---
id: generation-time-lod-and-pop-free-streaming
title: Generation-time LOD, async Hero streaming, and pop-free forest transitions
after: fn-393-high-fidelity-forest-landscape-overhaul
---

## Goal

Make real-time forests load fast, stream smoothly in games and browsers, and fly through with zero frame stutters and zero visible LOD popping — by optimizing `step_year()` hot loops while keeping exact botanical growth, adding continuous generation-time LOD to `telperion-core`, moving Hero tree refinement completely off the render thread, and replacing hard `Far ↔ Mid ↔ Hero` tier snaps with hysteresis and smooth crossfades in `ForestRenderer`.

## Acceptance Criteria

- **R1 (Generation-time LOD in `telperion-core`):** `pipeline::Request` and `mesh::GrowthSession` accept continuous detail parameters (`min_wood_radius` and `foliage_prefix`, defaulting to full detail `0.0` / `1.0` so existing callers are byte-identical). At coarse detail (`min_wood_radius > 0` or `foliage_prefix < 1.0`), the single pipeline skips fine twig synthesis below the radius threshold, traces only structural wood runs `>= min_wood_radius`, and packs only the requested area-conserving foliage prefix directly from carried structural bearers — cutting Stage 2b–4 (`drawn`) time by `>= 5×` and mesh memory by `>= 75%` for `Mid`/`Far` trees.
- **R2 (Retained skeleton refinement without re-growing):** Refining a coarse tree to full `Hero` detail reuses its grown skeleton (`GrowthSession` / `Arena`) without repeating `grow_to(age)` synchronously on the render thread, preserving identical trunk and primary branch geometry between `Mid` and `Hero`.
- **R3 (Zero render-thread stalls during Hero promotion):** `ForestRenderer::draw()` never calls `telperion_core::mesh::drawn()` synchronously. A tree approaching `Hero` range is requested via a non-blocking pre-warm API (`wanted_heroes` / `submit_hero_mesh`), refined on a background worker thread (native thread pool / browser Web Workers), and uploaded with a per-frame budget (`<= 1` promotion per frame) while continuing to render seamlessly as `Mid` until ready.
- **R4 (Pop-free LOD transitions & hysteresis):** `TierPolicy` applies hysteresis bands (`promote > demote`) plus incumbent Hero distance-rank hysteresis and `hero_retiring` slot retention at the `max_heroes` cap to prevent tier thrashing, keeps structural branches (`WOOD_MID_MIN_RADIUS = 0.045 m`, `WOOD_FAR_MIN_RADIUS = 0.095 m`) well-formed without VRAM bloat, fades newly streamed browser trees in smoothly, and crossfades `Mid ↔ Hero` (wood + foliage + shading + wind simultaneously) over ~0.20 s via isolated Bayer 4×4 screen-door packs (`fade_wood_packs` / `fade_foliage_packs` using `depth_fade` / `fragment_fade` only for the 1–2 actively fading trees) while keeping zero-`discard` hardware Early-Z pipelines for all steady `Mid`/`Far` trees and single-tree `Renderer`.
- **R5 (Bounded VRAM & browser smoothness):** Live `landscape.html` uses progressive Web Worker streaming (rendering the foreground valley immediately while distant trees stream and fade in smoothly) and stays within a smooth 60 FPS / safe VRAM budget (`max_heroes = 4` default in browser, zero GPU OOM alongside other tabs).
- **R6 (Smooth 1080p60 showcase fly-through):** Re-record `demos/telperion-forest-flythrough-1080p60.mp4` using generation-time LOD + async pre-warmed Hero refinement + pop-free transitions; verify zero Hero promotion spikes, zero visible tier pops across keyframes and spot-checks, and fast total valley startup time.
- **R7 (Behavior-preserving `step_year()` hot-loop optimization):** Profile and optimize `telperion-core`'s annual `step_year()` hot loops (`LightField`, `solve_sections`, `sag_tree`, `propose`/`sinks`) without altering botanical growth results (verified by exact/within-tolerance growth tests and before/after timings on all 4 valley species).

## Boundaries

- Does not change the botanical growth laws or mature Hero tree appearance at full detail (`min_wood_radius = 0.0`, `foliage_prefix = 1.0` remains unchanged).
- Does not remove `telperion-render` from the workspace or change npm package exports (separate packaging decision).
- Does not add species-specific branches or forbidden anatomy words in `telperion-render`.

## Decision Context

Owner decisions (2026-12-09):
- **Option C selected for `grow_to(age)`:** Keep exact botanical `grow_to(age)` for every tree (preserving "Botanical growth is the product"), optimize `step_year()` hot loops, apply generation-time LOD to Stage 2b–4 (`twigs + curve + leaves`), and stream distant trees progressively via Web Workers / background threads.
- **Single combined PR:** Ship `fn-393` (visual fidelity overhaul) and this spec together in one PR so `master` receives a smooth, pop-free, fast-streaming forest showcase.

Measured single-thread CPU breakdown on `--profile ci` (seed `101`, age `50`):

| Species | `grow_to(50)` | `drawn` (twigs + curve + leaves) | Total | Total / Structural Nodes | Full Leaves |
|---|---:|---:|---:|---:|---:|
| Oregon white oak | 49.2 ms (58%) | 36.0 ms (42%) | 85.2 ms | 14,210 / 1,900 (87% twigs) | 54,456 |
| Silver birch | 81.5 ms (63%) | 47.5 ms (37%) | 129.0 ms | 33,349 / 3,639 (89% twigs) | 62,909 |
| European beech | 148.5 ms (73%) | 56.1 ms (27%) | 204.6 ms | 40,305 / 5,797 (86% twigs) | 83,641 |
| Norway spruce | 190.6 ms (72%) | 72.9 ms (28%) | 263.5 ms | 83,662 / 6,530 (92% twigs) | 73,509 |

Observed root causes in `fn-393`:
- **Stutters:** `crates/telperion-render/src/forest/hero_pool.rs:52` (`HeroSource::Recipe::resolve`) calls `telperion_core::mesh::drawn(family)` synchronously inside `ForestRenderer::draw()`, blocking the render thread for 85–263 ms native (400–1,200 ms in single-threaded Wasm) on every Hero promotion.
- **LOD popping:** `TierPolicy::classify_planes` has zero hysteresis; crossing `hero_px` (`460 px`) snaps in one frame from static `CoarseWood` + `22%` leaves (`2.13×` enlarged) + 1-cantilever `far_wind` to full GPU `Curve` + `100%` leaves + multi-limb `WindSolver`.
- **Upfront load time:** 1,024 unique trees take ~27 s on 32 native cores because both full `grow_to(age)` (58–73%) and full fine-twig/leaf realization (27–42%) run upfront for every distant tree.
