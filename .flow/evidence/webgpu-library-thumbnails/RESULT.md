# Verification Summary — Live WebGPU Library Thumbnails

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
- `npx vitest run apps/studio/ tests/public-library.test.ts scripts/studio-bridge.test.mjs`: 21/21 files passed (including 10 new tests in `apps/studio/thumbnail.test.ts` and updated `apps/studio/fit/mcp-tools.test.ts`).
- `npm test`: 67/70 files passed (735 passed) on full run; `packages/three/three.test.ts` passed standalone after concurrent `src/browser/telperion.wasm` copy race during parallel vitest execution. Remaining 2 pre-existing macOS/Node-22 base failures unrelated to this change: `scripts/gift-agent.test.mjs` (`__CF_USER_TEXT_ENCODING` injected by macOS) and `src/field/compile.test.ts` (Node 22 undici `lazyllhttp` calling `WebAssembly.compile` concurrently).
- `npm run build && node scripts/artifact-budgets.mjs`: passed (`dist/telperion.wasm` 1,332,980 B <= 1,338,000 B; `dist/three.js` 15,973 B <= 16,000 B).
- `npm run site:build`: passed.
