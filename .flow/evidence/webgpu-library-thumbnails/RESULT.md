# Verification Summary — Live WebGPU Library Thumbnails

## Review Round 1 Fixes (Astra 6.3 `s-1730`, S1–S5)
- **S1 (Camera restoration on throw):** Armed `cameraArmed`/`viewArmed`/`diagArmed`/`collidersArmed` before mutating stage state so `finally` unconditionally restores `savedOrbit`, `currentView`, and overlays even if `setView("whole")` or `frame()` mutates orbit and throws.
- **S2 (Frozen LOD preservation):** Refused capture with `capture-lod-frozen` before touching the stage when LOD freeze is active instead of unfreezing and overwriting `inspect.rs`'s saved selection pose.
- **S3 (Specimen parity):** Added `captureLiveStudioThumbnail` mirroring `GrowerDev.tsx`'s open-sky/current-age guard (`shaped || sceneModified || displayedAge !== expected.family.age` → `capture-scene-mismatch`, `measuring` → `capture-busy`) and re-verifying `params`/`working` parity against the exact submitted specimen before and after capture (`capture-stale-tree`).
- **S4 (Exact cropped-square projection framing):** Replaced ratio heuristic in `fitSquareOrbit` with the renderer's exact `38°` vertical FOV / `1.15` margin ellipsoid support projection (`camera.rs` `reach_along`) for the center square (`tan(19°) * min(1, aspect)`). Verified `1.5×1.2×1.5 m` @ `1056×1080`, `4×25×4 m` @ `1056×1080`, and `8×10×8 m` @ `390×844` (`>= 31.79 m`, full margin `~36.4 m`).
- **S5 (Visibility loss / abort cleanup):** Wired `visibilitychange` + `AbortSignal` listeners during frame capture, ignoring late `rAF` callbacks after rejection, restoring stage state immediately in `finally`, releasing `publishing()` lock, and aborting in-flight MCP publish controllers on disconnect/unmount in `apps/studio/fit/Live.tsx`.
- **S6 (Unexpected MCP offline disconnect):** Extracted `createPublishLifecycle` in `apps/studio/fit/Live.tsx` so any transition to `status.kind === "offline"` (unexpected WebSocket drop, expiry, or replacement), reconnect, manual disconnect, or unmount aborts and clears the active publish `AbortController` immediately; added regression test in `apps/studio/fit/mcp-client.test.ts` verifying no upload runs, stage state restores, and `publishing()` releases.

## Live Studio WebGPU Browser Proof
- Built site (`npm run site:build`) and served `dist-site/` beside the real `functions/api/[[path]].ts` Pages router (`library/publish.ts` + `library/upload.ts` + SQLite D1 + R2).
- Opened `http://127.0.0.1:8791/?species=yoshino-cherry` in MergeFoundry's session browser (`navigator.gpu` hardware WebGPU active; 277,681 foliage instances built in 455 ms on an 1828×1348 canvas).
- Switched Studio to `bare` view, opened **Publish to Library**, filled required metadata, and published (`368 ms`).
- Verified Studio remained on `bare` view after closing the dialog.
- Verified `/api/trees` accepted the upload (`201`) and Browse Library rendered the card from `/api/thumbs/96011d30-277b-4060-a271-6bf716173000.webp`:
  - `512 × 512` opaque `image/webp` (`minAlpha = 255`), `43,374 B` (`42.4 KiB <= 60 KiB`).
  - Visually inspected the downloaded WebP: full blossoming Yoshino Cherry whole-tree front render in daylight with sky, ground shadow, scale figure, and balanced square margins (not the 2D `portrait-raster.ts` preview).

## Automated Checks
- `npm run typecheck`: passed (`tsc --noEmit`, 0 errors; resolved pre-existing macOS case-insensitive collision by renaming `apps/studio/Environment.tsx` → `apps/studio/EnvironmentPanel.tsx`).
- `npx vitest run apps/studio/ tests/public-library.test.ts scripts/studio-bridge.test.mjs`: 21/21 files, 325/325 tests passed (including 15 tests in `apps/studio/thumbnail.test.ts`, 10 tests in `apps/studio/fit/mcp-client.test.ts`, and 13 tests in `apps/studio/fit/mcp-tools.test.ts`).
- `npm run build && node scripts/artifact-budgets.mjs`: passed (`dist/telperion.wasm` 1,332,980 B <= 1,338,000 B; `dist/three.js` 15,973 B <= 16,000 B).
- `npm run site:build`: passed.
- **Note on macOS vs Linux CI full `npm test`:** On macOS local `npm test` (prior round), 67/70 files passed (735 passed; `packages/three/three.test.ts` passed 20/20 standalone). The only 2 failures were pre-existing macOS/Node-22 local environment quirks unrelated to this change (`scripts/gift-agent.test.mjs` sees macOS-injected `__CF_USER_TEXT_ENCODING`, and `src/field/compile.test.ts` hits Node 22 undici `lazyllhttp` calling `WebAssembly.compile`); both pass on Linux CI.
