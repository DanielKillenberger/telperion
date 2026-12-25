# Result

An official tree opened from the library is the shipped preset, to the value, on a database seeded from the presets of 19 Dec 2026.

## How it was run

- The seed is `scripts/library-seed.mjs` with the two generated tables of ccab236ea (19 Dec 2026): 11 rows, the cherry with a 0.0146 m leaf and no `/bloom/displayPhase`.
- `npm run site:build`, then `wrangler pages dev dist-site` with that seed in a local D1. Nothing was read from or written to the live database, except two public `GET`s that confirmed the live names and that no official row has a stored picture.
- The Studio ran in headless Chromium with WebGPU, 1280 × 900 and 390 × 844 at 2 pixels a point. MergeFoundry's browser has no WebGPU adapter. Pictures are the canvas, read in an animation frame.

## What was seen

- **API.** For all eleven, `GET /api/trees/<id>` and `GET /api/trees?families=1` equal the shipped family by deep comparison, and name and seed match. Search, tag, the official filter, a page of five and the count of 11 answer as before.
- **Cherry's year**, opened from its card and played with Play Year (`cherry-year-desktop.jpg`, `cherry-year-phone.jpg`): blossom at 40, small leaves at 39.08, green from 39.17 to 39.33, colour at 39.42 and 39.50, bare from 39.58. The last picture of the desktop sheet is the old copy, given to the same page: small leaves, already yellow at 39.25.
- **The other ten** each opened once from their cards (`other-ten.jpg`).
- **The shelf** drew all eleven pictures on both screens.
- No page error, console error or failed request in any run.

## Not done here

- R6, the check of the live library, follows the deploy.
