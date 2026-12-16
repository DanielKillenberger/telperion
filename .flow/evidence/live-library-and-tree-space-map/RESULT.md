# live-library-and-tree-space-map: browser proof

Run on 16 Dec 2026 (Round 2 UI polish), on the final code, against `wrangler pages dev` (local D1 and R2, `LOCAL_DEV=true`, `TELPERION_LOCAL_BATCH_PUBLISH=1`) with headless Chromium (Linux Vulkan WebGPU), at 1280×900 and 390×844. `qa.mjs` is the script and `qa.json` its numbers. WebGPU was live on desktop (`70,204 foliage instances · 239 ms`); the phone-size run did not read the renderer line, so the blended tree there rests on its still alone.

| Check | Desktop | Phone |
| --- | --- | --- |
| Empty Library: "0 species", empty state, no error | pass | pass |
| Counter and cards rise while seeding, first card kept, scroll 0 | 15→23, then 500 | 22→33, then 500 |
| Min opacity of arriving cards (`>= 0.85`), search placeholder fits | 0.90, pass | 0.91, pass |
| Map dots (12 built-in + 500 Library) | 512 | 512 |
| Labels drawn, overlapping / axis-crossing / outside-plot | 3, 0 / 0 / 0 | 3, 0 / 0 / 0 |
| Smallest rendered species / axis text | 12.9 px / 12.3 px | 11.8 px / 11.3 px |
| Press blends three nearest, drag re-reads | 41 readings, slowest 92 ms | 41, slowest 106 ms |
| Click a dot snaps to it | Weeping willow 100% | same |
| Corner pickers list the Library | 500 options | 500 |
| Map + caption bottom clearance in drawer | 256 px | 8 px |
| Horizontal overflow, console errors | none, 0 | none, 0 |

Stills, each viewed: `library-empty-*`, `library-live-*` (caught mid-seed with crisp high-visibility arrival pulse), `space-map-*`.

Not driven in the browser: a blend link naming a Library tree that is missing. `wrangler pages dev` redirects a direct `/blend` link to `/` (FRICTION.md), so that state rests on its render test in `apps/studio/studio.test.ts`.
