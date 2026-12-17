# remove-ordinary-from-ui: result

Base `ca8c1f8796f5c7f8d534dcc895e983416a3841a4`, on omarchy, 17 December 2026. Spec: [remove-ordinary-from-ui](../../specs/remove-ordinary-from-ui.md).

## Measured

| Check | Result |
|---|---|
| `npm run build` then `node scripts/artifact-budgets.mjs` | passed; `dist/telperion.wasm` 1,311,582 B (ceiling 1,338,000), `dist/presets.js` 117,201 B; generated files unchanged |
| `npm run site:build` | passed |
| `npx tsc --noEmit` (after the builds) | clean |
| `npm test` (vitest, all 60 files) | 662 passed, 1 failed on the first run. The failure was this change's own new assertion, placed in a render that shows no cards. It moved to the `Trees` render, and `apps/studio/studio.test.ts` then passed 34 of 34 |
| `cargo test --profile ci -p telperion-render --lib environment::tests::scenarios` | 5 passed |
| `npm run test:bindings` (CI's browser bindings probe; after review round 1, S1) | passed: 11 listed species, and `presetById("ordinary")` resolves |
| `npx vitest run tests/public-library.test.ts` (after S2: reseeding retires an earlier `ordinary` row) | 28 passed |

Scenes moved to European beech (seed 1001):

- Side Wall at 30: the crown centre moves −1.3456 m from the wall (bound < −0.01 m).
- Topped Trunk: the beech's drawn top is 7.68 m at 25 and 2.85 m after the 2.51 m cut, regrows to 7.92 m at 40, and keeps leaves at 45.

## Live check (MergeFoundry browser, `vite --config vite.site.config.ts`)

- `/tree/ordinary` loaded with title "Ordinary · Telperion Tree Studio", the breadcrumb "Ordinary" and no warning. The panel showed "11 presets" and 11 cards, none of them Ordinary.
- `/?species=ordinary&age=12` loaded with title "Ordinary · …" and no Ordinary card.
- Drawing: **inconclusive**. The session browser has no WebGPU adapter, so the page showed "WebGPU couldn't access your graphics processor" once the renderer started. The scenes and Two Trees canvases were not seen live. Only lists and routing changed, and no rendering code did.
