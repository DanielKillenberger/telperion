# Living Forest · G4 · 14 Dec 2026

All eight configured native RTX 3080, live 12-species worker, and browser UI functional gates passed live on this commit (`nativeAndWorkerGatesPassed: true`), while hardware Chromium WebGPU on this host is reported honestly as `hardwareBrowserStatus: "inconclusive"` (`allPassed: false`, exit code `2`) because NVIDIA 620.85.02 GSP fails Chromium's hardware `vkCreateDevice` probe. [metrics.json](metrics.json) reports each source transparently: live 12-species 256-tree worker timings (`scripts/world-growth-bench.ts`), native RTX 3080 Vulkan 1.4 1,024-tree 1080p hardware flight + 9 cinema stills (`world_cinema`), and live Playwright Chromium UI/tools verification + desktop/mobile HUD composite (`scripts/world-browser.mjs`, probing hardware WebGPU first, measuring browser 256-tree growth / `+5 yr` clearing / 1,024-tree flight directly when hardware WebGPU is available, and passing explicit `?software=1` only on fallback).

## Reproduce

Run `npm run site:build`, then `flock /tmp/telperion-gpu.lock npm run bench:world` (or bare `npm run bench:world`, which detects any ancestor holding `/tmp/telperion-gpu.lock` via `/proc/<pid>/fd` and acquires the lock itself only when unheld). The runner compiles the CI-profile example, measures live 12-species 256-tree worker growth, runs the native RTX 3080 example with implicit Vulkan layers disabled, and launches one Chromium against the built site on `127.0.0.1`. On a host without hardware Chromium WebGPU, it writes full `metrics.json` + all 10 `1920x1080` stills and exits with code `2` (`INCONCLUSIVE`).

| Gate | Result | Source |
|---|---:|---|
| First sprout ≤ 1 s | 83 ms | Live Node `worker_threads` 12-species `apps/world/palette.json` 256-tree run (`scripts/world-growth-bench.ts`, 12 Wasm workers) |
| 256 trees (Year 1 → 25) ≤ 20 s | 1.55 s | Same live Node 12-species run (`2,569` packs, `951.8 MB`, opening camera) |
| Five years in the clearing ≤ 1.5 s | 0.31 s | Same live Node 12-species run (`+5 yr` after felling tree 0, all 4 specific neighbor IDs within 25 m; full 255-tree forest in 0.63 s) |
| 1,024 trees p95 ≤ 16.8 ms | 13.807 ms | RTX 3080 Vulkan at 1920×1080 (mean 10.112 ms, p50 10.479 ms, max 14.225 ms, 130 samples) |
| Allocations ≤ 1,100 MiB | 780.577 MiB | Peak sampled renderer allocation, excludes driver overhead |
| Neighbour deflection > 3° and recovery | 16.13° → 0.007° | Live Hero limb poses, 15 seconds of recovery |
| Neighbour leaf area after 15 years > control | +25.53% | 87.03 vs 69.33 m², 0.171 m shift |
| Browser errors | 0 console, 0 page, 0 WebGPU | Live hardware probe failed (NVIDIA 620.85.02); SwiftShader fallback with explicit `?software=1` (`hardwareBrowserStatus: "inconclusive"`, exit 2) |

The first three values are measured live on this commit's 12-species `apps/world/palette.json` valley in Node (`worker_threads`, 12 Wasm workers via `scripts/world-growth-worker.mjs`, counting renderer, excluding GPU presentation; G1's earlier four-stand 68-year valley measured 13.05 s warm in Chromium and 1.20 s clearing in Node). The live browser check uses a real 64-tree stand with discrete frame submissions, reaching year 25 and then 30 after felling. It checks all four redirects, Demo reel persistence on pointer hover and interruption on key, five tools, an inspected recipe, an actual GLB download, planting from storage, a live cut, contact data, the remaining stump, all seasons, wind and overlays. No browser SwiftShader FPS enters the result. `npm run test:landscape` rebuilds `dist-site` first and exits with code 2 (`INCONCLUSIVE`) whenever Chromium returns a fallback/software WebGPU adapter.

The native camera samples the entire 26-second flight at 130 evenly spaced times, asking for current and upcoming Heroes and collecting available detail without blocking on the route. GPU timestamps cover surfacing, selection, shadow and vegetation including reflection and grading. Mean 10.112 ms, median 10.479 ms, p95 13.807 ms, maximum 14.225 ms. The first configuration took 22.760 ms p95 and 1,031.471 MiB. After eight-tree checks, the web and native views share eight active Heroes, a 380 px threshold, 15% Mid and 4% Far foliage, and a 30 mm coarse wood radius. Full Hero meshes still use the original growth. The renderer built the same terrain, seeds, placements, root retraction and twelve-species stand map at the native landscape's authored mature ages. The browser grows the valley from seed in competition to year 25. The native clearing uses a separate controlled hillside stand of eight, with a matched unfelled control.

## Visual inspection

I opened all ten final images after adjusting the cameras and correcting the flower material. The requested originals are retained for the goal review.

| Frame | What is visible |
|---|---|
| [01 · Opening](stills/01-hero-opening.png) | Shade on the near branch frames a warm sunlit bank. Reeds and rocks separate the mirrored trees from the shore. This is the valley creek. |
| [02 · Collar](stills/02-closeup-10cm-roots-bark.png) | At 1.7 m eye height the fissures run down into the flared roots. No visible air gap or black ring. One grass blade crosses a root and the closest fern faces are angular. |
| [03 · Contact](stills/03-mid-fell-domino.png) | The trunk pivots from the pale cut into the adjacent crown at 40.795°. The diagonal is clear. Overlapping sprays make the exact bend harder to judge than the tilt. The measured peak occurs over the fall. |
| [04 · Release](stills/04-post-fell-regrowth-15yr.png) | A closer view of the same clearing separates the bright cut face from the grass. Maple, birch and the neighbouring crown now fill the opening. |
| [05 · Spring](stills/05-spring-new-species.png) | The new angle separates red maple, hanging willow and a pale-speckled cherry. Pines rise at left. Blossom sits at the shoot tips as in the [preset evidence](../species-yoshino-cherry/RESULT.md). |
| [06 · Autumn](stills/06-autumn-golden.png) | Amber light passes through the leaves above a cooler reflection. The near bank retains detail in shadow. |
| [07 · Frost](stills/07-winter-skeleton.png) | The same cherry has bare, tapering twigs. The fine golden willow sprays remain visible against frosted ground. Conifers retain green. |
| [08 · Storm](stills/08-storm-wind.png) | A low blue cloud deck and disturbed water contrast with the summer shot. Wind is subtle in a single frame, strongest at the exposed branch tips. |
| [09 · Overlook](stills/09-1024-panorama.png) | The return angle avoids the original sun glare and layers the ridges. Green needle clusters survive, with some thin leaders and sparse open slopes. No abrupt band is apparent in the still. A still cannot establish temporal LOD continuity. |
| [10 · HUD](stills/10-ui-desktop-and-mobile.png) | The actual 1280×900 and 390×844 views leave the willow clear. All five tools and six time controls fit. Also checked 375×812. The benchmark labels manual presentation explicitly. |

## Checks and review boundaries

- Formatting, generation-limit and compile-size guards passed. All three example tests and all 396 tests in 34 app/package suites passed. Render build, typecheck, site build, package build and local artifact ceilings passed. Core Wasm measured 1,069,088 bytes against 1,338,000.
- The first winter fix exposed another defect. The Hero path submitted ordinary leaf uniforms for flowers and the shader ignored frost. The streamed Hero GPU regression failed with flowers surviving frost, then passed after writing the organ block and applying deciduous winter retention. It compares the same cherry with and without flowers under identical light.
- Studio and GLB reconstruct seed, age and edited traits. Stand competition and live cut history stay in the growth session. The inspector labels light as an estimate from competing crown summaries. The in-browser script exercises the outbound recipe and uses it to plant, with parameter round trips also tested in Vitest.
- The goal host owns cross-family review, the final full gate and the consolidated PR. The two issues in [FRICTION.md](FRICTION.md) are local adapter and preview setup. Loopback binding and manual GPU submissions are already handled in the runner.

The Neon co-builder independently opened 01–10 for the G4 visual check and passed all ten. Its note on 02 agreed that the close ground foliage looks angular and the framing favours the collar. The separate code review is still pending.
