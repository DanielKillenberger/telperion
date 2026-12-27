# R1: a cut tree in three.js and Unreal today, and what it needs

Measured 27 Dec 2026 on the MacBook at `2586594a0`, seed 42, with probes that are
not in the code (kept in the ignored `raw/probes/`). Unreal was read, not run.

## How it looks today

Every tool leaves the same flat lid with the bark stretched to its middle. Saw,
axe and break give byte-identical pictures for birch, oak and pine, in WebGL and
in WebGPU (18 pictures, 6 different ones, all six looked at).

![birch](today-silver-birch.jpg) ![oak](today-oregon-white-oak.jpg) ![pine](today-scots-pine.jpg)

- The core's polygon mesh, which three.js and Unreal draw, never sees the cut's
  face, plane or tool. Only our own renderer does.
- The npm package has no cut. The C call takes no tool and always saws.
- Unreal gets the same lid on the stump. The falling piece is clipped and stays
  open at its end (`TelperionWoodDraft.cpp`, `ClipAtSaw`).

## Time from blow to picture

Browser (Wasm, one thread; milliseconds; the last three columns are WebGL / WebGPU):

| Tree, cut | cut | mesh again | three.js objects | first frame | usual frame |
|---|---|---|---|---|---|
| birch, felled at 0.8 m | 1 | 8 | 0 / 1 | 2 / 3 | 1.4 / 1.0 |
| oak, felled | 0 | 9 | 0 / 0 | 2 / 2 | 0.7 / 0.8 |
| pine, felled | 4 | 2 | 0 / 1 | 4 / 2 | 1.0 / 0.9 |
| birch, top off at 90 % | 17 | 188 | 92 / 96 | 22 / 53 | 10 / 9.5 |
| oak, top off | 42 | 82 | 24 / 26 | 11 / 27 | 5.9 / 3.8 |
| pine, top off | 38 | 181 | 51 / 45 | 53 / 82 | 25 / 31 |

The first two columns are medians of three in node, the rest single runs in
Chrome, whose frames wait for the card. The materials were kept; new ones cost
180 to 330 ms more before their maps are back, and 1.1 to 1.7 s the first time.
Growing the tree again costs 42, 15 and 360 ms. A core with a grown tree and its
mesh takes 25 to 99 MiB for these three, 114 to 287 for spruce and Telperion.

The C calls Unreal makes for one cut, all on its game thread, before its own
upload (release, 4 threads, median of three; milliseconds):

| Tree | felled | top off | of which the mesh of the whole tree, built again |
|---|---|---|---|
| birch | 278 | 550 | 269 |
| oak | 202 | 374 | 171 |
| pine | 359 | 687 | 325 |
| spruce | 927 | 1,748 | 888 |
| Telperion | 369 | 652 | 320 |

## What stays where it was

A cut takes weight off, so what is left springs back. Share of the vertices and
leaves left that lie within 1 mm, and beyond 5 mm, of any in the old mesh:

| Tree, cut | wood ≤ 1 mm | wood > 5 mm | leaves ≤ 1 mm | leaves > 5 mm |
|---|---|---|---|---|
| birch, top off | 98.6 % | 0.2 % | 97.1 % | 0.6 % |
| oak, top off | 92.5 % | 0.6 % | 87.8 % | 3.5 % |
| pine, top off | 97.9 % | 0.2 % | 94.0 % | 1.8 % |
| birch, one side off at 0.6 m | 18.8 % | 19.8 % | 7.0 % | 31.5 % |
| oak, one side off | 13.4 % | 50.9 % | 0.2 % | 76.5 % |
| pine, one side off | 2.2 % | 65.2 % | 0.0 % | 97.0 % |

The old mesh, clipped, can stand for the first moment but not for good.

## Sizes

- A cut face: 256 bytes and 4 for each year in our renderer's layout. A stump has
  one face of 38 to 81 years, a top cut 2 to 10 faces with 6 to 69 years in all:
  under 3 KB a cut.
- Shader, unshortened: the wood alone 15,123 bytes GLSL and 14,583 WGSL; the wood
  and the tools 31,167 and 30,385. Both read the years from a float texture.
- Wasm: 1,727,915 bytes, and 1,770,155 with a cut and a held tree linked in by
  the probe: 42 KB, 2.4 %.

## A fault found on the way

`Curve::seat_saws` (`surface/curve/saw.rs`) indexes the drawing clusters, so a
cut tree traced with `curve_tables: false` panics. Only the Wasm build asks for
that, and it cannot cut yet: no shipped path reaches it. The browser cut will.
