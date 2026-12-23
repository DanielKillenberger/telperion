# Result

![One leaf of the oak and of the maple in three.js, in the GLB opened in Babylon.js, and in the Studio](leaves-before-after.jpg)

A leaf drawn through `telperion/three` or from a GLB now has the outline the Studio draws. One rule makes it: `telperion-materials/src/outline.rs`, which the renderers' CPU maps also use.

## At a distance

![Oak and maple from 20 cm, 2 m and as a whole tree: three.js before, three.js after, the Studio](distances.jpg)

The camera moved in steps of 0.02 degrees at 900 x 900. "Shimmer" is how much a pixel jumps between steps, over the picture's own contrast.

| Shimmer | three.js before | three.js after | Studio |
|---|---:|---:|---:|
| Oak, 20 cm | 0.017 | 0.026 | 0.048 |
| Oak, 2 m | 0.018 | 0.027 | 0.038 |
| Oak, whole tree | 0.010 | 0.012 | 0.024 |
| Maple, 20 cm | 0.023 | 0.052 | 0.073 |
| Maple, 2 m | 0.016 | 0.033 | 0.043 |
| Maple, whole tree | 0.009 | 0.015 | 0.024 |
| Beech, 20 cm | 0.082 | 0.088 | 0.113 |
| Beech, 2 m | 0.051 | 0.056 | 0.085 |
| Beech, whole tree | 0.012 | 0.013 | 0.027 |

The sky, light and surface textures differ between the two renderers, so the Studio column is a guide, not an exact scale.

No leaf vanishes. When a leaf covers two or three pixels, the oak and the beech are drawn whole again, as they were before.

## Which leaves have a mask

Oak, Japanese maple, European beech, silver birch and weeping willow have one. Cherry, Telperion, Laurelin, the date palm's leaflets and the spruce and pine needles have none, because their mesh is already the outline. Petals have none either: their notches are in the mesh. All were looked at. There is no species branch. The rule returns no mask where lobes, fingers and teeth are all zero.

## Shadows

The shadow has the outline too, seen for oak and maple: under a sun and under a lamp, for a still and a moving tree in `WebGLRenderer`, and under a sun in `WebGPURenderer`.

## GLB

The Khronos glTF validator finds no error and no warning in five exports (oak, maple, beech, spruce, cherry). Babylon.js 9.40 reads the material as an alpha test at 0.5. The spruce and cherry files are the same bytes as before.

## Cost

| | Before | After |
|---|---:|---:|
| `telperion.wasm` (ceiling 1,400,000) | 1,338,203 | 1,343,270 |
| `dist/three.js` (ceiling 16,000) | 15,970 | 15,975 |
| npm package, packed | 601.5 kB | 604.7 kB |
| Oak GLB | 23,250,468 | 23,262,764 |
| Maple GLB | 35,073,860 | 35,086,448 |
| Oak in three.js, whole tree, 1920 x 1080, RTX 3080 | 0.7 to 0.8 ms | 0.7 to 0.8 ms |
| The same with a shadow | 1.1 to 1.3 ms | 1.1 to 1.2 ms |

The oak draws 2,468,408 triangles before and after. A mask takes about 40 to 55 ms natively and 80 to 115 ms in Wasm. The Wasm module makes it with the first build of a leaf and keeps the last leaf's for the next tree. `mask: false` leaves it out. The Studio's portraits, which draw no leaf from it, ask for that. The mask holds 1 MB in JavaScript and about 1.4 MB on the graphics card.

## Unchanged

The leaf maps the Unreal plugin reads have the same hash before and after for all 12 presets. No file of `ForestRenderer` or the plugin changed. In the Studio, the two workers that draw portraits now ask for no mask; what they draw is the same. The Studio was opened in a headless browser on the graphics card: its tree and its 11 portraits draw, with no error on the page.

## Checks

The full gate ran 1,528 tests: 1,523 passed and 5 failed. The five are the render tests of #311. They fail on master too, with the same numbers. The package check, the node suite and the core without geometry passed. So did the C++ harness, `site:build`, `studio:export:verify`, `test:three` and `test:dist`.
