# fn-392 — Forest landscape demo app and real-time 1080p60 fly-through

## Summary

Built a sculpted 3D rolling-terrain forest landscape on top of `ForestRenderer` showcasing **1,024 genuinely unique seeded trees** (`51,833,648` total uncapped leaves), a live interactive WebGPU demo app (`landscape.html`), and a real-time rendered **26-second 1920×1080 60fps** cinematic fly-through `.mp4` (`demos/telperion-forest-flythrough-1080p60.mp4`).

### What was built
1. **3D Sculpted Terrain Support (`forest/terrain.rs`, `shaders/forest_terrain.wgsl`, `shaders/forest_shadow.wgsl`):**
   - `ForestRenderer::set_terrain(Option<&TerrainMesh>)` uploads interleaved 40-byte terrain vertices (`position`, `normal`, `meta`) with `RenderError::Oversize` checks, casts full-bounds hillside shadows (`TerrainGpu::caster_bounds`) into the shared shadow map, draws sky-only (`Scene::draw_sky`) + depth-tested terrain in the shared vegetation pass, and restores flat-ground rendering identically on `set_terrain(None)`.
   - `forest_terrain.wgsl` decodes authoritative linear `[0, 1]` signed-distance cover channels (`meta.x` water, `meta.z` path) plus meadow (`meta.y`) and canopy shade (`meta.w`) with zero hardcoded valley coordinates and zero forbidden anatomy words: renders multi-scale moss/grass/humus/rock micro-detail, smooth organic shorelines, wet pebble banks, cross-hatched flowing capillary water ripples with Schlick Fresnel sky/bank reflections & golden sun glint, 4-tap PCF shadows, and aerial haze.
2. **Deterministic Ecological Valley Landscape (`forest/landscape.rs` + `landscape/{ground,stand,flight}.rs`):**
   - `720 m × 720 m` (`256 × 256` grid, `65,536` vertices) sculpted alpine-temperate valley with winding creek, sunlit dirt footpath, undulating meadows, and `22–38 m` wooded hills.
   - Blue-noise Poisson-disk placement of 1,024 unique trees (`Stand::{Knoll, Glade, Shade, Ridge}` — zero species names inside `telperion-render`), 6 curated Hero corridor trees, solid slope rooting (`y = height - 0.18`), zero grid alignment, three validated lighting moods (`golden`, `mist`, `noon`), and a collision-free 26-second monotone-time centripetal Catmull-Rom fly-through spline.
3. **Interactive WebGPU Demo App (`web/forest.rs`, `landscape.html`, `harness/landscape{,-hud,-tour}.{ts,tsx}`, `harness/landscape.css`):**
   - Served at `http://127.0.0.1:5173/landscape.html` with auto-playing looping 26 s cinematic fly-through, timeline scrubber & chapter jumps, instant mouse/touch/WASD+QE free-fly takeover (clamped above terrain), `64 / 256 / 512 / 1024` progressive density selector, mood & wind controls, collapsible HUD (`H`), readiness gating, and unified fatal error teardown.
4. **Real-Time 1080p60 Fly-Through Capture (`examples/forest_flythrough.rs`):**
   - `--keyframes` dumps 8 `1920×1080` keyframes; `--video` reuses one offscreen `Frame`, staging buffer, and GPU timestamp session to stream raw 1080p60 RGBA directly into `ffmpeg` H.264 (`crf 17`, `yuv420p`, `faststart`) with upfront CLI & GPU limit validation.

## Real-Time 1080p60 Capture Telemetry (`demos/telperion-forest-flythrough-1080p60.mp4`, RTX 3080)

- **Scene:** 1,024 unique seeded mature trees (`51,833,648` uncapped leaves) + `65,536`-vertex rolling valley terrain, built & uploaded in **22.8 s**.
- **Output:** `1,560` frames at `1920×1080 @ 60 fps` (`26.0 s`, `254 MB`, `h264`, `yuv420p`).
- **GPU Frame Times:** **p50 `3.40 ms` (`294 FPS`)**, **mean `4.46 ms` (`224 FPS`)**, **p95 `9.64 ms` (`104 FPS`)**, max `17.11 ms` (frame 0 cold shadow+pack warmup).
- **Total Capture + Readback + H.264 Encode Wall Time:** **25.3 s** (faster than real time for a 26.0 s 1080p60 video!).

## Verification

- Inspected all 8 `1920×1080` keyframes (across initial + polish + final SDF rounds), extracted MP4 spot-check frame, and desktop (`1280×900`) + mobile (`390×844`) `landscape.html` screenshots via `read_file`.
- `telperion-render --lib` (140/140 including `compile_size`, `shader_tests`, `tint_rule_tests`), `--test conformance` (5/5), `--test forest` (9/9 including `sculpted_terrain_renders_with_shadows_and_clears_back_to_flat_ground` and `flat_meadow_terrain_ignores_valley_coordinates_and_respects_meta_channels`), `--example forest_flythrough` unit tests (2/2).
- Artifact budgets: `dist/telperion-render.wasm` `2,075,339 B` (`+2.43%` vs base, ceiling `3.70 MB`), `dist/module.js` `59,018 B` (`+2.40%` vs base, ceiling `63 KB`).
- Codex review (`gpt-6-astra`): `SHIP` (Round 2 verified all 5 Round 1 fixes).

## Friction Dispositions

- **2026-12-09 (Opus non-interactive dispatch):** `cargo` and `python3 -I` commands required approval under `--permission-mode acceptEdits`, so the host ran compilation, tests, and keyframe rendering immediately after Opus's edits. **Disposition:** local CLI permission/dispatch setup (reported, not specced per `AGENTS.md`); `FRICTION.md` removed upon spec close.
