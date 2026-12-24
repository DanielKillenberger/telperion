# The first ten minutes with npm and three.js

24 Dec 2026, on a MacBook (M3 Max), first on master b023c3b61, then again on master 87a71fa4a with the three.js fix of #364. The package was packed locally and installed into empty folders; the published 0.5.0 stood in others. Headless Chromium drew the pages. I followed `README.md` and `packages/three/README.md` word for word. Worst first.

| # | What stops or misleads | State |
|---|---|---|
| 1 | `npm install three` gives 0.188.0 since 21 Dec. `telperion/three` did not draw with it: WebGL stayed empty (`'iblIrradiance' : undeclared identifier`), WebGPU drew a black tree. 0.5.0 draws with 0.188. | Fixed by #364, which must land before these texts |
| 2 | No complete page anywhere: no HTML, bundler, scene, camera or light. The first code came after 40 lines about single parameters. | Fixed: "Your first tree", copied out of the README and drawn |
| 3 | Without a light in the scene the tree is black, and nothing said so. | Fixed |
| 4 | Nothing about more than one tree. Twelve trees took 40 ms a picture at 900×700 beside other work (load 6.5), four under 17. | README has a small forest and says this; detail levels are `a-three-js-forest-of-whole-trees-runs-at-game-speed` |
| 5 | The README's examples did not run: `engine` declared twice, the motion example on an engine the first one had disposed, `!` in plain JavaScript, names defined nowhere (`tipOfLimb7`, `marker`). | Fixed; each generator example ran by itself in Node, the wind example in the browser |
| 6 | Yoshino cherry under `WebGPURenderer` without `{ tsl }` throws on every frame. The message is clear, but the need shows only when drawing. | Open: refuse in `buildThreeTree`, or take the module from the renderer |
| 7 | TypeScript fails until `@types/three` is installed, with errors inside our own files. | README says it. Open: name it as an optional peer |
| 8 | npm shows the whole README, 61 KB, most of it about the Studio's shaders, headless stills and old reports. | Open: a short README for npm, the rest into `docs/` |
| 9 | `node_modules/telperion` has no `packages/three/README.md` or `docs/`; the links work on GitHub only. | Open, small |
| 10 | Eight links in the README go to reports that are no longer in the repository (`.flow/evidence/fn8`, `fn9`, `fn12`, `fn14`, `fn22`, `fn23`, `fn27`). | Open: cut the paragraphs with 8 |
| 11 | TypeScript with `module: nodenext` reports errors inside our `index.d.ts`: its relative imports have no file extension. 0.5.0 has the same fault. With `moduleResolution: bundler`, Vite's own setting, it is clean. | README says to set `skipLibCheck`. Open: write the extensions into the declarations |

What worked at once: the install, the first generator example in Node, Vite's dev server and build, and a page without any bundler, with an import map.

**The second run.** The README's files, copied out by a script into an empty folder with three.js 0.188.0, Vite 8.4.6 and the packed tarball: the oak, the forest of twelve (37 ms a picture, load 5) and a Yoshino cherry under `WebGPURenderer` with `{ tsl }` drew without a warning, and I looked at each picture. The generator example ran in Node. All eight 0.5.0 presets were refused as they were, and grew and drew after the guide's `to100`, Telperion and Laurelin with their flowers. npm refuses the package beside three.js 0.186.

## What the README and the landing page still miss

The landing page is Studio itself: the description in `apps/studio/index.html` and the **Export** dialog, the only place there that names npm and Unreal.

| Product change | README | Studio's page |
|---|---|---|
| three.js trees look like the Studio's (#338, #343, #348) | yes | **false at 1.0**: the dialog says "simpler materials than Studio's", which is true of 0.5.0 only |
| 1.0 on npm, the Unreal zip | says 0.5.0 and "build it", to change on release day | the same |
| three.js 0.187 and 0.188 (#364) | yes | missing |
| Number of species in the library | [COUNT] | missing |
| Trees that grow, sway and fall in Unreal | yes | missing: only "Unreal Engine 5.9 plugin" |
| Pushing branches, gusts, obstacles and pruning, blending, `.glb` export | yes, new here | in the controls, not in the description |
| Changelog and migration guide | linked | no link |
| Gift trees (#300 to #304) | missing | missing; the page is hidden on purpose |
| A three.js forest with detail levels | missing until its spec lands | missing |

The table changes nothing on the page. Its texts are true today and change on release day.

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

They change no user's work: #248, #267, #319, #330, #334, #337, #345, #347, #349, #351, #360. Every other merge since the 0.5.0 tag is named there.
