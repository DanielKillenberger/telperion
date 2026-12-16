# live-library-and-tree-space-map: browser proof

Run on 16 Dec 2026, after the round-1 review fixes, against `wrangler pages dev` (local D1 and R2, `LOCAL_DEV=true`, `TELPERION_LOCAL_BATCH_PUBLISH=1`) with headless Chromium, at 1280×900 and 390×844. `qa.mjs` is the script and `qa.json` its numbers. WebGPU was live on desktop (`62,310 foliage instances · 145 ms`); the phone-size run did not read the renderer line, so the blended tree there rests on its still alone.

| Check | Desktop | Phone |
| --- | --- | --- |
| Empty Library: "0 species", empty state, no error | pass | pass |
| Counter and cards rise while seeding, first card kept, scroll 0 | 18→31, then 500 | 28→40, then 500 |
| Map dots (12 built-in + 500 Library) | 512 | 512 |
| Labels drawn, overlapping pairs | 11, 0 | 11, 0 |
| Smallest label text | 10.9 px | 10 px |
| Press blends three nearest, drag re-reads | 41 readings, slowest 66 ms | 41, slowest 61 ms |
| Click a dot snaps to it | Weeping willow 100% | same |
| Corner pickers list the Library | 500 options | 500 |
| Horizontal overflow, console errors | none, 0 | none, 0 |

Stills, each viewed: `library-empty-*`, `library-live-*` (caught mid-seed, new cards fading in), `space-map-*`.

Seen and left: a bold built-in label can run a few pixels past the plot's left edge into the axis margin (Japanese maple), since label width is estimated from the regular weight.

Not driven in the browser: a blend link naming a Library tree that is missing. `wrangler pages dev` redirects a direct `/blend` link to `/` (FRICTION.md), so that state rests on its render test in `apps/studio/studio.test.ts`.
