---
id: fn-392-forest-landscape-demo-app-and-real-time
title: Forest landscape demo app and real-time 1080p60 fly-through
---

# fn-392 — Rolling-terrain forest landscape demo app & real-time 1080p60 fly-through video

## Goal & Context

`fn-391` proved 1,024 genuinely unique seeded trees rendering in **3.90 ms (257 FPS)** at 1080p on RTX 3080. This spec builds an actual 3D forest landscape demo showcasing those 1,024 unique trees in a real sculpted valley environment:
1. Optional procedural 3D terrain mesh + shadow-casting + rich procedural terrain/creek shader (`forest_terrain.wgsl`) integrated cleanly into `ForestRenderer`.
2. Shared deterministic ecological landscape generator (`forest/landscape.rs`): rolling alpine-temperate valley, winding reflective creek, sunlit meadow clearing, wooded ridges, Poisson-disk organic 1,024-tree placement (zero grid rows, ecological species zoning, curated Hero corridor trees), golden-hour lighting, and a 26-second smooth Catmull-Rom cinematic fly-through spline.
3. Live interactive WebGPU demo app (`landscape.html` + `harness/landscape*.{ts,tsx,css}`) served on Vite with Play/Pause cinematic fly-through, free-fly WASD/orbit, density (`64 / 256 / 1024`), mood, and wind controls.
4. Real-time 1080p 60fps fly-through capture tool (`examples/forest_flythrough.rs`) producing a polished `1920×1080` 60fps H.264 `.mp4` video showing wide aerial panoramas, valley descent, and intimate Hero close-up bark/branch/leaf detail in live wind, with verified per-frame GPU timings.

## Acceptance Criteria

- **R1:** `ForestRenderer::set_terrain` renders a 3D sculpted terrain mesh with multi-scale moss/grass/soil/rock/trail/reflective-creek shading (`forest_terrain.wgsl`, zero forbidden anatomy words, passing `compile_size` and `conformance`), receives cast shadows from all 1,024 trees, casts hillside shadows into the shared shadow map, and leaves flat-ground `set_terrain(None)` rendering unchanged.
- **R2:** Deterministic `landscape` generator produces a rolling valley with zero floating trunks (`y = height - 0.18`), Poisson-disk organic placement (zero visible grid rows), ecological species zoning, and a collision-free 26-second Catmull-Rom fly-through spline spanning wide aerial overview and intimate Hero close-up detail.
- **R3:** Interactive `landscape.html` WebGPU app builds within Wasm/JS artifact budgets (`dist/telperion-render.wasm <= 3.70 MB`, `dist/module.js <= 63 KB`), passes `typecheck`, and serves cleanly on `http://127.0.0.1:5173/landscape.html`.
- **R4:** `examples/forest_flythrough.rs` captures 8 keyframes (visually inspected & polished by host via `read_file`) and renders the full 26-second 1080p60 real-time `.mp4` fly-through on RTX 3080 with real-time GPU frame times (`p50 < 10 ms`, well above 60 FPS).
- **R5:** Codex review `SHIP` and full `scripts/gate.py` `gate: green`.
