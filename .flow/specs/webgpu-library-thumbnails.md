---
id: webgpu-library-thumbnails
title: Live WebGPU canvas thumbnails for Studio Library publishing
---

## Goal

Replace the 2D CPU `portrait-raster.ts` stick-and-dot preview with a real live WebGPU canvas capture when publishing to the Public Tree Library from Tree Studio — both via the **Publish to Library** dialog and via MCP `publish_to_library`.

## Architecture & Scope

1. **Live WebGPU Thumbnail Capture (`apps/studio/thumbnail.ts`):**
   - Capture the live WebGPU canvas through `stage.capture(...)` right after `renderer.frame()` draws into the swapchain, before compositor presentation clears it.
   - Arm view/camera/figure/overlay restoration *before* the first mutation so `finally` unconditionally restores `savedOrbit`, `currentView`, `savedFigure`, and active overlays even if `setView("whole")` or `frame()` mutates orbit and throws.
   - Hide the 1.75 m scale figure (`stage.setFigure(false)`, exposed via `WebRenderer::figure` / `setFigure` in `crates/telperion-render/src/web.rs` and wired through `packages/render/render.ts` and `rust-stage.ts`, with `pair.rs` preserving single-tree figure state across pair mode) during thumbnail capture so published Library cards are clean specimen-only portraits with no scale figure or figure shadow, restoring the prior figure visibility immediately afterward.
   - Frame a clean whole-tree front view (`view = "whole"`, `stage.frame()`), and solve `fitSquareOrbit` using the renderer's exact `38°` vertical FOV, `1.15` frame margin, and ellipsoid support projection against the cropped square viewport (`tan(19°) * min(1, width/height)`) so shrubs, tall trees, and intermediate crowns on portrait screens fit cleanly without clipping.
   - Refuse capture cleanly (without mutating the stage) when LOD freeze is active (`capture-lod-frozen`), when scene obstacles/pruning/historical-year inspection are active (`capture-scene-mismatch`), when GPU timing measurement holds the stage (`capture-busy`), or if parameters diverge before/during capture (`capture-stale-tree`).
   - Listen to both `signal` abort and `document` `visibilitychange` while waiting for the capture frame: immediately reject (`Cancelled` / `studio-hidden`), ignore any late frame callback, restore the stage in `finally`, and release the publish lock so subsequent publications succeed cleanly.
   - Center-crop and resize cleanly to `512×512`, reject blank/solid frames (`capture-blank`), composite opaque `#17221e` via `destination-over` so Chromium encodes opaque lossy `VP8 ` WebP accepted by `library/upload.ts`, and step through descending qualities (`0.88, 0.75, 0.62, 0.48, 0.34, 0.22, 0.12`) until `blob.size <= 60 * 1024` (60 KiB).

2. **Publish Integration (`apps/studio/publish.ts`, `apps/studio/library-worker.ts`, `apps/studio/trees.ts`, `apps/studio/GrowerDev.tsx`, `apps/studio/Library.tsx`, `apps/studio/fit/Live.tsx`, `apps/studio/fit/mcp-tools.ts`):**
   - Pass Studio's shared live WebGPU thumbnail capturer (receiving `(signal, params)`) to both `<Library>` and `<Fit>`/`Live` so both UI publishing and MCP `publish_to_library` use the exact same live WebGPU path and cancel cleanly on disconnect/unmount.
   - Still run off-thread `libraryJob(family, false, signal)` (`validateFamily` + `engine.build` in `library-worker.ts`, returning `buildMs`) so all existing security/schema/build checks remain enforced.
   - Keep `portrait-raster.ts` intact for non-WebGPU callers (`scripts/mcp-seed-library.mjs`, `portrait.test.ts`, etc.) and fall back to `libraryJob(family, true, signal)` only when no live WebGPU capturer is supplied. Never silently fall back when a live WebGPU capturer exists; propagate capture errors cleanly and do not misclassify `capture-*` errors as `offline` in MCP `publish_to_library`.
   - Rename `apps/studio/Environment.tsx` → `apps/studio/EnvironmentPanel.tsx` to resolve a pre-existing macOS case-insensitive collision with `apps/studio/environment.ts` affecting `tsc --noEmit` and `vite build`.

## Acceptance Criteria

1. `apps/studio/thumbnail.ts`: captures a framed whole-tree front WebGPU frame fitted to the cropped square viewport (`38°` FOV, `1.15` margin), restores prior view/orbit/overlays even if `setView`/`frame`/`capture` throws or hides/aborts mid-capture, refuses frozen LOD / scene-shaped / historical-year / stale-tree states cleanly, encodes a 512×512 opaque WebP `<= 60 KiB` with descending quality stepping, and rejects blank frames.
2. Both Studio's **Publish to Library** dialog (`apps/studio/Library.tsx`) and MCP **`publish_to_library`** (`apps/studio/fit/Live.tsx`, `apps/studio/fit/mcp-tools.ts`) upload the live WebGPU thumbnail while still running off-thread `validateFamily` / `engine.build` validation via `library-worker.ts` (`capture: false`).
3. `portrait-raster.ts` remains intact for non-WebGPU callers; `publish()` falls back to `portrait-raster.ts` only when no live WebGPU capture is available and never silently falls back on live WebGPU capture errors.
4. Focused unit tests cover WebGPU thumbnail capture, pre-armed view/orbit/overlay restoration on throw, LOD-freeze refusal, scene/historical/mid-capture divergence refusal, exact square-viewport projection framing across desktop/portrait/shrub/tall cases, mid-capture visibility-loss/abort cleanup, 512×512 square crop/resize, `<= 60 KiB` WebP quality stepping, blank-frame refusal, non-silent error propagation, and non-WebGPU fallback.
5. `npm run typecheck`, Studio/library tests, `npm run build`, `node scripts/artifact-budgets.mjs`, and `npm run site:build` pass.
6. Live Studio browser proof (`npm run site:build` + local Pages dev) verifies a published Library card receives a real WebGPU WebP thumbnail accepted by `/api/trees` and served from `/api/thumbs/`.
