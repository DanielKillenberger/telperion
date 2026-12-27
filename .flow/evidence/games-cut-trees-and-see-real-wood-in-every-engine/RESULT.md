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

`Curve::seat_saws` panicked on a cut tree traced with `curve_tables: false`, which
only the Wasm build asks for. The same line widened another limb's cluster where a
sawn limb was too thin for one of its own. Both are fixed, with a test
(`a_cut_tree_needs_no_tables`).

## The geometry trial (27 Dec 2026, on 01fb3de39)

The nine accepted cuts with the same cameras, light and seeds. The trial draws the
marks as a mesh with a point about every 2 mm; its normals and its share of the sky
lie in the points. Saw strokes and an axe's nicks stay in the shader as one function
of their own. Our renderer's own compute step made the trial's mesh from today's
tool function; the core made none of it. All 18 pictures were looked at in full size.

- Axe and break look as good or better: a finer ridge, no flat triangles, more thin
  splinters. Some long splinters have another length.
- Sawn faces keep strokes and rings. The torn tufts are softer, one patch on the oak
  nearly goes, and the step on the pine throws a narrower shadow.
- The bark's edge is cleaner on the sawn faces.

Whole frames at 1920 x 1080 with readback, median of 60, milliseconds. In both the
mesh is made once and kept:

| Tree | Cut | Accepted | Geometry |
|---|---|---|---|
| birch | sawn | 21.7 | 16.8 |
| birch | axed | 14.7 | 11.9 |
| birch | broken | 9.9 | 7.5 |
| oak | sawn | 21.8 | 20.7 |
| oak | axed | 15.7 | 14.1 |
| oak | broken | 16.7 | 11.0 |
| pine | sawn | 15.5 | 11.9 |
| pine | axed | 12.4 | 8.7 |
| pine | broken | 8.2 | 6.4 |

Making one face from the pith to the bark in Wasm, one thread, median of seven, in
milliseconds, with a rough Rust copy of the tool function that was not compared with
the shader:

| Radius | Spacing | Saw | Axe | Break | Points |
|---|---|---|---|---|---|
| 0.1 m | 2 mm | 1.3 | 5.5 | 10.9 | 16,328 |
| 0.2 m | 2 mm | 5.3 | 21.3 | 43.1 | 65,312 |
| 0.2 m | 3 mm | 2.5 | 9.6 | 20.3 | 28,842 |
| 0.35 m | 2 mm | 13.9 | 55.5 | 114.9 | 174,080 |
| 0.35 m | 3 mm | 7.5 | 28.8 | 61.8 | 89,426 |

## The geometry as built (27 Dec 2026, 3485cb713)

The core makes the face (`Curve::cut_shape`, `CutShape::maker`) and our renderer draws
that mesh. The tool function is in Rust alone. The shader keeps saw strokes and blade
nicks. Points stand 1 mm apart where a saw tore the wood, 2 to 4 mm on an axe's ridge
and in a break, and up to twelve times that where the wood is smooth. Each coarser
step is three times the last. All nine pairs were looked at in full size: tufts, dark
undersides, bark ring and lumps are those of the accepted pictures.

Whole frames at 1920 x 1080 with readback, median of 60, milliseconds, both measured
in one run at load 4. "First" is the first frame, in which the face is made:

| Tree | Cut | Accepted | Geometry | First |
|---|---|---|---|---|
| birch | sawn | 21.7 | 10.4 | 163 |
| birch | axed | 14.4 | 7.8 | 110 |
| birch | broken | 9.7 | 7.2 | 363 |
| oak | sawn | 21.6 | 12.2 | 252 |
| oak | axed | 15.5 | 8.3 | 116 |
| oak | broken | 16.4 | 9.3 | 330 |
| pine | sawn | 15.5 | 8.4 | 105 |
| pine | axed | 12.5 | 7.3 | 99 |
| pine | broken | 8.5 | 6.5 | 352 |

Many faces at once, trees sawn down one side: pine with 45 faces 8.9 ms from 2.5 m
and 7.9 from 5 m (first frame 92 and 90); spruce with 90 faces 18.6 from 2.5 m (first
182).

Making one stem's face natively on one thread, points and milliseconds:

| Tree, radius | Cut | finest | next | third |
|---|---|---|---|---|
| birch, 0.21 m | sawn | 20,427 / 52 | 3,366 / 7 | 404 / 0.6 |
| birch | broken | 41,404 / 195 | 4,408 / 17 | 373 / 1 |
| oak, 0.29 m | sawn | 38,593 / 102 | 6,321 / 17 | 679 / 1 |
| oak | broken | 32,429 / 169 | 4,287 / 13 | 383 / 1 |

So a break's finest mesh misses 100 ms; its second one can stand until that is done.

### Coarse first, fine later

The first review found the finest mesh made inside one frame. A face now shows its
coarsest mesh in its first frame. Finer ones are made a piece a frame, and each takes
the last one's place when it is whole. A still is one frame and still waits for the
finest, so the stills are the same. A frame may take 8,000 looks at the torn wood:
4 ms for a saw's on an M3 Max, up to 10 for a break's. Whole frames at 1920 x 1080
from the fourth frame on, milliseconds:

| Tree | Cut | Faces | Usual | Worst | Whole after |
|---|---|---|---|---|---|
| birch | sawn | 1 | 10.0 | 13.0 | 41 frames |
| birch | broken | 1 | 6.7 | 15.8 | 78 |
| oak | sawn | 1 | 12.3 | 15.2 | 77 |
| oak | broken | 1 | 8.9 | 17.7 | 62 |
| spruce, one side | sawn | 90 | 20.7 | 23.4 | 83 |
| pine, one side | sawn | 45 | 9.7 | 11.5 | 8 |

The first frame of a tree handed over anew takes 70 to 102 ms, most of it buffers and
programs. The spruce's second takes 33.

The nicks of an axe's blade stay in the shader beside a saw's strokes. They stand
0.25 mm high and 1.4 mm apart, so a mesh of them would need points every half
millimetre, sixteen times what an axe's face has now.

Found and mended on the way:

- A cut limb under about 1.5 cm drew a black face, in the accepted version too: its
  points had no direction round the limb. The dark flecks in the accepted bark ring
  came from the same invalid number and are now said outright (`a_sawn_twig_is_wood`).
- The mesher never ended on limbs cut at a slant, nor on some twigs
  (`slanting_cuts_and_twigs_have_a_mesh_too`).
- Tall splinters changed or vanished between distance steps. They now keep their
  points from 3 to 50 m, looked at in five steps.
- An uncut tree was counted as needing 96 bytes for cut faces, which failed two tests
  of `tests/submit.rs`.

Three shader tests fail on this Mac by rounding, on 3779ebebd just the same:
`cambial_maturity_survives_axis_normals_and_material_filtering`,
`exfoliation_reaches_medium_branches_independently_of_ridge_width` and
`thin_stem_peeling_respects_maturity_and_the_shoot_floor`.

## The clipping step in three.js

The vertex buffers stay and are shared by both parts. Only the triangle lists are
split; triangles across the plane go into a small mesh of their own; leaves are
copied to their side. On the page's own thread, median of three, milliseconds, WebGL
/ WebGPU. The split is by the plane alone, without the face:

| Tree, cut | split wood | split leaves | first frame | usual frame |
|---|---|---|---|---|
| birch, felled | 7.0 / 7.5 | 13.6 / 14.7 | 14.9 / 25.1 | 9.7 / 9.8 |
| birch, top off | 7.4 / 7.8 | 13.8 / 10.4 | 15.4 / 18.4 | 9.5 / 9.7 |
| birch, one side off | 24.1 / 25.2 | 12.6 / 9.8 | 16.3 / 26.2 | 9.5 / 9.7 |
| oak, felled | 3.3 / 3.8 | 1.5 / 1.1 | 6.1 / 6.1 | 3.1 / 3.1 |
| oak, top off | 8.0 / 8.5 | 1.4 / 1.2 | 6.8 / 8.6 | 3.0 / 2.5 |
| oak, one side off | 10.9 / 11.5 | 1.4 / 1.0 | 7.2 / 9.5 | 3.5 / 2.5 |
| pine, felled | 10.8 / 10.6 | 3.0 / 2.0 | 31.8 / 35.8 | 26.0 / 31.5 |
| pine, top off | 13.3 / 13.0 | 1.4 / 1.5 | 31.1 / 37.5 | 25.8 / 31.2 |
| pine, one side off | 25.4 / 25.2 | 2.3 / 1.5 | 34.0 / 41.7 | 25.9 / 31.3 |
| spruce, felled | 61.1 / 61.6 | 7.5 / 8.1 | 69.9 / 80.5 | 42.9 / 53.3 |
| spruce, top off | 30.7 / 31.2 | 7.4 / 8.5 | 58.6 / 74.7 | 42.5 / 53.2 |
| spruce, one side off | 98.4 / 97.4 | 7.3 / 7.9 | 67.1 / 92.8 | 42.8 / 53.2 |

## For the spec's Decision Context

The spec's text is on master, which this branch does not hold yet. These lines go
into its Decision Context when the two are joined.

- 27 Dec 2026, builder, R1: in three.js every tool leaves one flat lid with bark on
  it, in WebGL and WebGPU; Unreal's stump has the same and its piece stays open. A
  felling cut takes 6 to 10 ms in Wasm, a top cut 120 to 220 and up to 180 more on
  the page's own thread. Unreal's calls take 200 to 1,750 ms on its game thread.
- 27 Dec 2026, host: tool marks come as geometry from the core, once a trial shows
  the nine accepted cuts as good as today's. There is one tool function and never
  two: our renderer then draws that geometry too. If the trial fails, the shader
  stays and is generated for every language. Fine saw strokes may stay in it.
- 27 Dec 2026, host: a cut shows in two steps, the clipped mesh with its face at
  once and the exact mesh later, the spring-back eased in. The clipping is timed
  before anything rests on it.
- 27 Dec 2026, host: `prepareCut` is optional. A cut without it works, only later.
  The held tree is released after the cut or by a call, and the docs say what it
  costs in memory.
- 27 Dec 2026, host: no frame around a cut takes over 33 ms; where the tree's usual
  frame is above 25 ms, none is more than 8 ms over it. The face is there within
  100 ms once prepared.
- 27 Dec 2026, host: the new three.js file may take 40,000 bytes and the main entry
  grows by less than 1 KB.
- 27 Dec 2026, host: `tool` is said the same way in C, three.js and Unreal, a named
  one or the eleven numbers, and is a chainsaw everywhere but in `ApplyAxeStrike`.
- 27 Dec 2026, host: Unreal's second build of the whole tree for the falling piece
  belongs to the Unreal step.
- 27 Dec 2026, host: the geometry replaces the relief everywhere, from one tool
  function in Rust, once tufts and rim match the accepted pictures; faces get coarser
  steps for distance. The accepted cut branch lands first and the geometry after it.
  The order of landing was changed the same day, below.
- 27 Dec 2026, host: in three.js the split runs in the worker, by the limbs that
  really fell, and the swap is spread over frames. If the spruce with one side off
  cannot meet the bar, its figure is told and the rest goes on.
- 27 Dec 2026, host: the look is frozen as the geometry shows it: tufts, rim, grooves
  and splinters are accepted. The cut branch and the geometry land as one pull
  request, so that black faces on thin limbs never reach master. three.js follows as
  its own pull request on top.
- 27 Dec 2026, host: fine tool lines under about 0.5 mm high, a saw's strokes and a
  blade's lines alike, may stay as shader lines in the one shared function that every
  engine gets. Anything higher is geometry. They are in the pictures frozen above.
  This widens the earlier exception, which named only the saw's strokes.
