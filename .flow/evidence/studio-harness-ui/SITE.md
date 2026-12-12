# Static site verification, 12 Dec 2026

- Ran `npm run site:build`. Vite emitted all three HTML entries, the portrait and landscape workers and two fingerprinted Wasm assets under dist-site/. The hash of sorted SHA-256 sums of files under dist/ was identical before and after the site build.
- Served only dist-site/ with Python's static server on loopback. The MergeFoundry browser loaded eight portraits but returned no WebGPU adapter. Used headless Chromium with Vulkan for the WebGPU check. Studio rendered the default beech with 66,198 foliage instances.
- Both pre-gate guards passed with two tests each. Keep local browser captures and verification logs under raw/.

## Browser proof

The static build contained 15 files totaling 4,557,380 bytes. At 1280 × 900, 390 × 844 and 375 × 812 the browser followed Studio → Landscape → Studio → Grove. Each visit rendered geometry. Both workers and both Wasm modules returned HTTP 200. The run logged zero failed requests, HTTP errors, page exceptions or console errors. The homepage links were clickable on Studio and Landscape with the requested address, target and rel. Reviewed the seven local captures in raw/ (site-{desktop,phone,small}-{studio,valley}.png and site-phone-panel.png). The credits cleared the controls, and the phone drawer showed all eight portraits.

- `BROWSER_URL=http://127.0.0.1:5456 npm run test:landscape` passed against dist-site/. The default 256 trees matured through 10,120 annual updates. Growth p95 was 50 ms. The moving camera saw 16 streaming uploads with p95 of 49.9 ms.
- `RENDER_HEADLESS=1 npm run test:render` against the development server passed all eight presets, age, views and orbit checks. That driver imports source modules by URL. The oak GPU samples were contended during the concurrent gate. Both orbits recorded a wall p95 of 16.7 ms.

## Gate

The full local gate passed at fa336cc3f. The library build and artifact ceilings passed, with PR-relative growth left to CI. Nextest passed 1,310 tests with 53 skipped. Core without geometry passed 137 with 4 ignored. Vitest passed 257 tests across 32 files. TypeScript passed. The raw log is site-gate.log. The final evidence-only update needs no additional code review under the repository rules.
