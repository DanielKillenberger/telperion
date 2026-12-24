# The first ten minutes with npm and three.js

24 Dec 2026, master b023c3b61, on a MacBook (M3 Max). The package was packed locally and installed into empty folders; the published 0.5.0 stood in others. Headless Chromium drew the pages. I followed `README.md` and `packages/three/README.md` word for word. Worst first.

| # | What stops or misleads | State |
|---|---|---|
| 1 | `npm install three` gives 0.188.0 since 21 Dec. `telperion/three` does not draw with it: WebGL stays empty (`'iblIrradiance' : undeclared identifier`), WebGPU draws a black tree. The peer range `>=0.187.0` lets it in. 0.5.0 draws with 0.188. Cause: three.js removed `iblIrradiance`, which `packages/three/light.ts` and `light.webgpu.ts` read. CI pins 0.187.0. | **Open, blocks 1.0.** The READMEs say `three@0.187` |
| 2 | No complete page anywhere: no HTML, bundler, scene, camera or light. The first code came after 40 lines about single parameters. | Fixed: "Your first tree", copied out of the README and drawn |
| 3 | Without a light in the scene the tree is black, and nothing said so. | Fixed |
| 4 | Nothing about more than one tree. Twelve trees took 40 ms a picture at 900×700 beside other work (load 6.5), four under 17. | README has a small forest and says this; detail levels are `a-three-js-forest-of-whole-trees-runs-at-game-speed` |
| 5 | The README's examples did not run: `engine` declared twice, the motion example on an engine the first one had disposed, `!` in plain JavaScript, names defined nowhere (`tipOfLimb7`, `marker`). | Fixed; each generator example ran by itself in Node, the wind example in the browser |
| 6 | Yoshino cherry under `WebGPURenderer` without `{ tsl }` throws on every frame. The message is clear, but the need shows only when drawing. | Open: refuse in `buildThreeTree`, or take the module from the renderer |
| 7 | TypeScript fails until `@types/three` is installed, with errors inside our own files. | README says it. Open: name it as an optional peer |
| 8 | npm shows the whole README, 61 KB, most of it about the Studio's shaders, headless stills and old reports. | Open: a short README for npm, the rest into `docs/` |
| 9 | `node_modules/telperion` has no `packages/three/README.md` or `docs/`; the links work on GitHub only. | Open, small |
| 10 | Eight links in the README go to reports that are no longer in the repository (`.flow/evidence/fn8`, `fn9`, `fn12`, `fn14`, `fn22`, `fn23`, `fn27`). | Open: cut the paragraphs with 8 |

What worked at once: the install, the first generator example in Node, Vite's dev server and build, and a page without any bundler, with an import map.

## Growing and size against 0.5.0

`engine.build` with wood and leaves in Node 22, median of runs 2 to 6, middle of three processes, both versions in turns, load 6 to 8.

| Tree | 0.5.0 ms | now ms | Wood triangles, 0.5.0 | now |
|---|---|---|---|---|
| Oregon white oak | 52 | 106 | 344,264 | 902,648 |
| Norway spruce | 181 | 501 | 1,782,060 | 3,103,780 |
| European beech | 124 | 276 | 905,310 | 2,423,026 |
| Silver birch | 81 | 169 | 686,930 | 1,225,010 |
| Date palm | 17 | 43 | 305,040 | 620,520 |
| Telperion | 779 | 916 | 3,513,602 | 4,286,524 |
| Laurelin | 875 | 802 | 4,156,214 | 4,270,870 |

A push of 1 at the tips of up to 30 boughs, median travel in metres, 0.5.0 and now: oak 0.125 and 0.058, beech 0.209 and 0.091, birch 0.295 and 0.111.

## Merges left out of the changelog

They change no user's work: #248, #267, #319, #330, #334, #337, #345, #347, #349, #351. Every other merge since the 0.5.0 tag is named there.
