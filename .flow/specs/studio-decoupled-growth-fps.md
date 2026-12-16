---
id: studio-decoupled-growth-fps
title: Tree Studio decoupled worker growth and smooth WebGPU frame pacing
---

## Goal

Tree Studio currently runs CPU botanical growth (`GrowthSession::grow_to`, `drawn`, `drawn_growth`, `mesh::drawn`) and CPU pre-upload passes (`mass::grid`, `WindSolver::take_lazy_maps` spatial nearest-limb mapping, and full GPU buffer teardown/reallocation in `Wood::submit` and `Select::submit`) synchronously on the main UI/render thread. Measured on the RTX 3080 in headless Chromium Vulkan/WebGPU (`bench.mjs`, BEFORE baseline), this stalls `requestAnimationFrame` severely during live growth and interactive morphing:

- `grow-in` on 80-year Oregon White Oak: **33.3 FPS**, `p95 = 133.3 ms`, `p99 = 233.3 ms`, `max = 266.8 ms` (`136` frames `> 33 ms`, `98` frames `> 50 ms`, `31.4 s` wall)
- `grow-in` on Norway Spruce / European Beech / multi-stem River Birch (`basitony = 0.75`): **36–44 FPS**, `p95 = 66.7–116.6 ms`, `max = 150–200 ms`
- `play-year` on 80-year Oak: **26.2 FPS**, `p95 = 216.7 ms`, `max = 450.0 ms` (every month freezes `> 50 ms`)
- Age slider scrubbing on Oak: `max = 316.6 ms` freeze
- 2D Space Map dragging: **36.9 FPS**, `max = 1799.9 ms` (1.8 s freeze on a 188k-leaf blend)

This spec decouples CPU botanical growth and CPU buffer preparation into a dedicated Web Worker with zero-copy `Transferable` `ArrayBuffer` hand-off, pipelined double-buffering for `grow in` and `play the year`, strict cancellation/latest-wins coalescing, and GPU buffer reuse on the main render thread so WebGPU rendering (wind animation, camera orbit, and UI responsiveness) stays smooth at ~60 FPS throughout.

## Acceptance Criteria

- **R1. Dedicated Studio growth worker and validated binary wire (`STP1`, `WPK1`).**
  - `crates/telperion-render/src/studio_wire.rs` encodes/decodes a single-tree `StudioPacket` (`STP1` v1) carrying the `TMW1` `TreeMesh` + `Anatomy`, `colouring`, optional precomputed `foliage_masses` / `organ_masses`, and optional precomputed `foliage_limbs` / `organ_limbs`, plus a `WoodPickSnapshot` (`WPK1` v1) for synchronous pruning ray-picks.
  - Every wire decoder validates magic, version, finite floats, section bounds (`checked_mul`/`checked_add` against remaining bytes), limb index bounds, mass grid header dimensions, and zero trailing bytes, returning `RenderError::InvalidInput` on malformed input without panicking or over-allocating.
  - `WebStudioWorker` (`crates/telperion-render/src/web/studio_worker.rs`) runs `build`, `beginGrowth`, `setObstacles`, `cut`, `step`, `takePickWood`, and `release` inside a dedicated Vite module Web Worker (`apps/studio/growth-worker.ts`), transferring packed `ArrayBuffer`s zero-copy via `postMessage(..., transfer)`.
  - Both `apps/studio/growth-worker.ts` and `apps/studio/growth-client.ts` validate incoming `postMessage` payloads strictly on every message boundary.
- **R2. Pipelined double-buffering, cancellation, and latest-wins coalescing.**
  - `apps/studio/grow-in.ts` supports both the async worker-backed `GrowthClient` (used by `GrowerDev.tsx` when `Worker` is available) and the existing synchronous `Grower` fallback (used in Node/Vitest environments or tests without `Worker`).
  - During `grow in` and `play the year`, step `k+1` is prefetched in the worker while step `k` displays during its pacing floor (`GROW_STEP_MS` / `FLOOR_MS`), except across a pending `WOUND_MS` pre-cut hold so cancelling during a wound pause never applies the cut to the held session.
  - Switching species, scrubbing age, editing dials, dragging the 2D Space Map, or entering Two Trees cancels/supersedes stale worker requests cleanly between steps, never piling up a backlog or applying out-of-order buffers.
- **R3. GPU upload hygiene on the main render thread.**
  - `WebRenderer::submitStudio` (`Renderer::submit_studio`) uploads a decoded `StudioPacket` using precomputed foliage/organ mass grids and precomputed wind limb maps (avoiding main-thread `mass::grid` and `SpatialGrid::build` + leaf nearest-limb scans during windy growth/rebuilds).
  - `Wood::submit` (`CurveGpu::update`) reuses existing GPU `points`, `clusters`, `sections`, and `Shared` storage buffers (with headroom) when capacity allows rather than destroying and reallocating them on every step.
  - `Select::submit` reuses existing `sky_vis` and `limbs` GPU buffers instead of dropping them to `None` on every submit.
- **R4. Full Studio contract preservation.**
  - Preserves `grow in`, `play the year`, single `build`, age/seed/dial edits, AI Fit MCP tools (`apply_patch`, `capture_view`, `get_studio_state`, `publish_to_library`), environment occluders & cuts (`fn-16` wound frames, cut outcomes, synchronous `pickWood` via `WebWoodPicker`), `TwoTrees`, `SpaceMap`, `ExportDialog`, and `Portrait`.
  - Zero regressions to `dist/telperion.wasm` artifact size budgets, `npm run typecheck`, `npm test`, `npm run build`, `npm run site:build`, and Rust crate tests.
- **R5. Measured RTX 3080 AFTER proof.**
  - Re-run `.flow/evidence/studio-decoupled-growth-fps/bench.mjs` AFTER the fix on the same RTX 3080 Vulkan/WebGPU Chromium setup and record side-by-side BEFORE vs AFTER FPS, `p50`, `p95`, `p99`, `maxFrameMs`, `>20ms`, `>33ms`, `>50ms`, wall time, and zero visual regressions in `.flow/evidence/studio-decoupled-growth-fps/RESULT.md`.

## Decision Context

- **Reuse `telperion-render.wasm` inside the Studio growth worker.** `apps/landscape/landscape-worker.ts` already loads `telperion-render.wasm` via `@telperion/render/module` in a Vite ES module worker. Reusing the same module avoids building or shipping a fourth Wasm binary and lets `WebStudioWorker` share `forest::wire::{encode_tree_mesh, decode_tree_mesh}` directly.
- **Precompute `mass::grid` and `WindSolver::take_lazy_maps` in the worker.** Inspection of `Renderer::submit_at` and `crates/telperion-core/src/wind.rs` revealed two O(N_leaves) CPU passes that would otherwise still run on the main thread during windy growth (`140k+` leaves): `crate::mass::grid` and `WindSolver::take_lazy_maps` (`SpatialGrid::build` + `nearest()`). Computing them inside the worker (and pre-loading the limb maps into `Select` when wind/poke is active) leaves the main thread doing only fast decode + `queue.write_buffer`.
- **Synchronous `pickWood` via `WoodPickSnapshot` (`WPK1`).** Studio's pruning tool (`apps/studio/environment-tools.ts`) calls `pickWood` synchronously inside `Tool.down()` to decide whether a pointer press captures a branch or orbits the camera. Shipping an optional `WoodPickSnapshot` from the worker only for scene builds preserves synchronous picking with identical core ray-intersection math and zero overhead during normal growth or playback.
- **No prefetch across a pending cut's `WOUND_MS` pause.** `grow-in.test.ts` requires that cancelling a grow-in during the uncut wound frame leaves the cut unapplied on the held session. Therefore, pipelined prefetch pauses at a wound frame until `WOUND_MS` elapses and `current()` is re-verified.

## Evidence

- `.flow/evidence/studio-decoupled-growth-fps/bench.mjs` — reusable headless RTX 3080 Vulkan/WebGPU benchmark script.
- `.flow/evidence/studio-decoupled-growth-fps/RESULT.md` — BEFORE vs AFTER metrics table, visual verification, and test/gate summaries.
