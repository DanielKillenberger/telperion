---
id: interactive-lod-freeze-and-diagnostic-render-overlays
title: Interactive LOD-Freeze and Diagnostic Render Overlays
---

## Goal

Add NVIDIA `forest_blog`-style interactive inspection tools — **LOD Freeze** and **Diagnostic Render Overlays** — to `crates/telperion-render` (`Renderer` and `ForestRenderer`), `apps/studio`, and `apps/landscape` so developers evaluating the 500-Tree WebGPU demo can freeze view-evaluated wood/foliage LOD selection in place, orbit/fly around to inspect actual emitted geometry, and toggle false-color diagnostic render modes (LOD tier, foliage cluster/level, active wind motion) with zero overhead when off.

## Acceptance Criteria

- **AC1 — LOD Freeze in `Renderer` and `ForestRenderer`:**
  - Add a freeze-LOD toggle (`set_lod_frozen(bool)`) to both single-tree `Renderer` and `ForestRenderer` (exposed via Wasm/TS bindings in `packages/render` and `crates/telperion-render/src/web/`).
  - When frozen, wood curve tessellation (`curve.rs`, `ForestCurveArena`), foliage level/cluster selection (`select.rs`, `ForestFoliageSelector`), and forest tier/frustum classification (`tier.rs`) keep evaluating against the **frozen camera snapshot** captured when freeze was enabled, while the live camera continues orbiting/flying freely so users can inspect frozen LOD geometry from any angle (including stepping up close to a frozen distant tree or pulling back from a frozen Hero tree).
  - Toggling freeze off immediately resumes live camera-driven selection with no artifacts.
- **AC2 — Diagnostic render modes (`DiagnosticMode`):**
  - Add an orthogonal diagnostic visualization mode (`Off`, `LodTier`, `FoliageLevel`, `WindActivity`) decoupled from `View` (`Whole`, `Bare`, `Leaf`, `Clay`) so existing `View::NAMES` and `view.rs` unit tests stay intact.
  - `Off` (default): strictly zero overhead / identical output to baseline.
  - `LodTier`: false-color visualization of forest tier (`Hero` / `Mid` / `Far`) and curve tessellation ring/side density on wood.
  - `FoliageLevel`: false-color visualization of active leaf element LOD / Morton cluster level on foliage.
  - `WindActivity`: heatmap of active limb/wind displacement magnitude across wood and foliage.
- **AC3 — Studio & Landscape UI controls:**
  - Add clean, compact **Inspect LOD** (`Freeze LOD` toggle + `Render mode` selector) controls to `apps/landscape` HUD (`LandscapeHud`) and `apps/studio` (using parameter terminology, never "dials"), plus a keyboard shortcut (e.g. `L` to toggle LOD freeze) documented in the HUD/help overlay.
- **AC4 — Verification:**
  - Unit tests verify frozen camera snapshot decoupling (live camera movement does not change frozen tier/selection counts) and zero regression when `DiagnosticMode::Off`.
  - Headless stills prove crisp, readable `LodTier`, `FoliageLevel`, and `WindActivity` false-color outputs alongside identical `Off` baseline, and `scripts/gate.py` + Wasm artifact budgets pass.

## Boundaries

- Owned paths: `crates/telperion-render/src/{lib,web,curve,select,forest/{renderer,passes,tier,curve_arena,foliage_select}}*`, `crates/telperion-render/src/shaders/{wood,foliage,forest_wood,forest_foliage}.wgsl`, `packages/render/`, `apps/studio/`, `apps/landscape/`.
- Do not break `View::NAMES` (`whole`, `bare`, `leaf`, `clay`) or existing CLI `--view` contracts in `view.rs`.
- Zero species or template branches (`STRATEGY.md`).

## Decision Context

- Inspired by NVIDIA `forest_blog` Figure 5 (LOD freeze button + Render mode debug views for LODs and active animation), tailored to Telperion's continuous view-evaluated curve tessellation and Morton foliage cluster LOD for the 500-Tree WebGPU demo.
- Checked against `origin/master` (`03cec2999`): `crates/telperion-render/src/view.rs` enforces an exact 4-variant `View::NAMES` test, so diagnostic modes must be an orthogonal state rather than new `View` enum variants.
- Visual/shader PR: skip dedicated security review (2026-12-16); run code review on Piniburger Antigravity (`gemini-4-neon`) per operator preference (2026-12-17).

## Open Questions

- None; defaults to unfrozen and `DiagnosticMode::Off` with zero runtime overhead when inactive.
