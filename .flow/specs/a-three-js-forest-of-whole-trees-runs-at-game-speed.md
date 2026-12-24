---
id: a-three-js-forest-of-whole-trees-runs-at-game-speed
title: A three.js forest of whole trees runs at game speed
---

## Goal

A three.js game draws thousands of whole Telperion trees, leaves included, at game speed, and a tree still holds up when the camera stands beside it. Today `telperion/three` draws every tree at full close-up detail at every distance, so games strip our foliage and make their own.

Owner, 23 Dec 2026: "we should ship that in the new version let's just make that version 1.0 and make sure it's stunning 1.0 release" and "we'll do lod and looks in parallel".

Measured by the host on 23 Dec 2026 (a package build from before the last merges, default age, `{ surface: true, foliage: true }`), triangles in one tree:

| | Placed leaves or shoots | Triangles each | Leaves | Wood |
|---|---|---|---|---|
| Oregon white oak | 26,096 | 60 | 1.6 M | 0.9 M |
| Silver birch | 38,417 | 260 | 10 M | 1.2 M |
| Scots pine | 25,789 | 3,416 | 88 M | 1.4 M |
| Norway spruce | 71,341 | 2,336 | 167 M | 3.1 M |

## Acceptance Criteria

- **R1 Baseline and design first.** Before anything is built, the host gets: frame time and triangles of the present adapter for 1, 10 and as many spruces as it manages, on the desktop's RTX 3080 in WebGL and WebGPU; and a design note of about a page saying how detail is chosen, what is shared between trees, how many draw calls it takes, and what each step of detail costs in memory. The host answers before the build.
- **R2 One rule, in the core** (reworded by the host, 23 Dec 2026). Far crowns are made by one rule in the core, used by the package only; no second one is written in TypeScript. The nested steps of a leaf, shoot and flower are the core's own, taken from its list of levels whatever its length. There is no picture stand-in and no species branch.
- **R3 A forest object.** One object takes grown trees as models and many placements (position, rotation, uniform scale) and draws them, sharing each model's data. The game calls one update per frame with its camera. Adding, moving and removing a tree does not rebuild the others. A single `buildThreeTree` tree uses the same steps.
- **R4 Speed.** The test scene has 4,000 placed conifers and saplings from at least 6 grown models plus 450 seedlings, seen from a high game camera and from the ground, at 2560 x 1440. On the RTX 3080 it holds 60 pictures a second with shadows on, 99 % of pictures under 16.7 ms, in WebGL and in WebGPU. The CPU time of the update stays under 2 ms. The same scene is measured on the M3 Max. If R1 shows this bar to be wrong, the host moves it with the numbers, not the builder.
- **R5 Look.** Side-by-side stills against full detail at 5, 20, 60 and 200 m for spruce, pine, oak, birch and a cherry in bloom show no thinner, greyer or thicker crown that a person notices at normal size. A slow walk-in clip shows no visible jump. The host looks at every still.
- **R6 Seasons, wind and fruit keep working** at every step of detail, or the README names what does not and why.
- **R7 Cost of loading.** Growing and preparing a model, its memory on the card and its transfer size are reported for the four trees above, and a game can ask for only the coarser steps when it never comes close.
- **R8 Size.** The Wasm and script ceilings in `scripts/artifact-budgets.json` hold. `three.js` has about 25 bytes left under its ceiling, so the forest is its own entry or the owner is asked, with the number.
- **R9 Docs.** README, `packages/three/README.md` and the landing page or Export dialog show a forest in a few lines. A runnable example page of the test scene is in the repository.

Added 23 Dec 2026 by the host, after the first game that uses the package answered. This work is the first priority of 1.0.

- **R10 Our own foliage is the main case.** The game drops its own needle sprays, a workaround, once our steps look as good or better at the distance of a strategy game and run well. `a-three-js-game-dresses-our-trees-in-its-own-leaves` is parked, so the ladder type belongs to this spec alone and may be simplified.
- **R11 The whole crown stays.** At every step the drawn tree keeps its full height and its outline in 8 directions within a bar the builder proposes and the host sets, and the leader is never dropped. A test holds it. The game's own attempt kept the biggest branches and left spruces looking chopped off.
- **R12 Thin needles do not fade with distance.** Covered area is kept at every step, measured in pictures at the distance the step is drawn, not only on meshes. The game's own needles vanished in the mipmaps.
- **R13 The steps are handed out plainly.** A game gets reusable meshes for each step of a grown tree, instances them itself in three.js and decides when to switch; where a whole-tree mesh is cheaper at a distance, the step is one. The forest object of R3 is built on the same steps and is optional.
- **R14 The game's test.** The same seeded Norway spruce close, at gameplay zoom, and with about 4,000 trees on screen. The game handles snow and wind itself; our wind still works for others (R6).

Set by the host on 23 Dec 2026 with the answer to R1:

- **The bar for R11 and R12.** Seen from 8 sides at the nearest distance a step is drawn: height within 2 pixels or 1.5 %, whichever is larger; mean outline error within 2 pixels or 2.5 % on every side; covered area 95 to 105 % on average and at least 90 % on each side.
- **Brightness.** The mean colour of a far step is within 10 % of full detail, with the sun and against it. Full detail here is the tree drawn sharply, many samples a pixel: drawn from afar at one pixel each, it is itself up to 3 times too bright against the sun.
- **Two limits, both settings.** A group may be 12 pixels wide and a shoot's step may stray 1 pixel. These stay the defaults only if the host sees no step change in stills at exactly these limits for the five species of R5 and in the walk-in clip. **Changed by the host, 24 Dec 2026: a group may be 6 pixels wide, for all trees.** At 12 the oak's change to its own leaves showed at 16 m ([RESULT.md](../evidence/a-three-js-forest-of-whole-trees-runs-at-game-speed/RESULT.md)). The second pull request measures 4,000 trees with 6. If the frame time misses, the host gets the number and decides which trees can go coarser; the limit is not raised for all.
- **Light in the first pull request** (host, 24 Dec 2026). The oak's steps may stay at up to 117 % against the sun, the spruce's at 112 % with it and the pine's at 111 % against it. Probable cause: the leaves of a group shade each other, and the one piece in their place cannot. The 10 % bar does not move. After #343 the tree wears its leaf maps and the oak reads 114 to 120 %, the birch's coarsest step 111 %. The host accepted both the same day, for the first pull request only: the oak up to 120 % and the birch at its 1.6 m step up to 112 % against the sun. Read again on master 1e9df9fdc the spruce is at 110.0 to 113.6 % with the sun; the host lets the first pull request go on with that as an open miss, not a new limit. The second has to bring oak, birch, spruce and pine under 110 %. A tree without leaves holds its cover, but its top may read 5 pixels off and its outline 3.5 pixels or 2.5 %, where twig tips are thinner than a pixel. The host's condition was the cherry read four times as finely; its error shrank to under 2 pixels, so it is sampling ([RESULT.md](../evidence/a-three-js-forest-of-whole-trees-runs-at-game-speed/RESULT.md)).
- **Shade inside a group is fixed in the second pull request** (host, 24 Dec 2026): one more shade number per piece, in the light maths Studio and three.js share. Its test is the grown oak, spruce and pine under 110 %. First a run without shadows on the grown spruce and oak has to confirm the cause. Order there: the forest object and the timing of 4,000 trees, then round needles, then this.
- **Needles close up** (host, 24 Dec 2026). Three.js lights #339's flat blades as flat, where the Studio shades them as round needles. The second pull request brings the round shading, and it must be in 1.0. The README says so until then.
- **Small young trees in CI** may be 20 % off in light and 3 pixels at the top, in that test alone (host, 24 Dec 2026). Grown trees keep the bar, measured on a graphics card.
- **R4 stays as it is for both renderers.** The draws of near trees are cut to reach it.
- **One line on the light**, `sun.shadow.camera.layers.enable(1)`, may be asked for cheaper shadows. It is optional, and the README says what happens without it.
- **Two pull requests.** The first holds the core rule, the steps as plain meshes, their tests and the README lines for a game that instances them itself (R2, R11, R12, R13). The second holds the forest object, the example, speed, wind and seasons (R3 to R7, R9, R14).

## Boundaries

- The pieces and materials a tree is dressed with belong to `a-three-js-game-dresses-our-trees-in-its-own-leaves` and `three-js-trees-look-as-good-as-the-studio-s`. The seam between the specs is fixed below.
- The missing middle steps for shoots, compound leaves and flowers are built in `every-library-tree-opens-and-turns-smoothly-in-the-browser`; use them, do not build them twice.
- No change to how a tree grows, no cap on it, no change to the Studio's or Unreal's renderer.

## Decision Context

- **Checked in the code by the host, 23 Dec 2026, master at `a5a785dba`:** the core makes nested steps for each element with a deviation in metres (`crates/telperion-core/src/pipeline/foliage/levels.rs`), two more for conifer shoots (`pipeline/grow/spray_lod.rs`), and view-independent coarse wood (`coarse_prefix` in `pipeline/surface/curve/tessellate.rs`). The Wasm build request already reads a `detail` of `minWoodRadius` and `foliagePrefix` (`crates/telperion-wasm/src/generate.rs`). The WebGPU forest merges leaves in groups of 4, 16 and 64 and keeps their area (`crates/telperion-render/src/shaders/forest_foliage_select.wgsl`). The npm output holds none of the element's steps: only the finest mesh, the packed placements and the full wood. `packages/three/three.ts` makes one `InstancedMesh` for all leaves of a tree and has no notion of distance.
- **The seam (host; since 23 Dec 2026 the own-leaves spec is parked and the ladder is this spec's alone, R10).** A piece of foliage is a ladder: meshes from coarse to fine, each with its deviation in metres, plus one material. This spec chooses and draws steps of any ladder. The own-leaves spec supplies a game's ladder, which may have a single step. Neither knows which of the two it was given.
- **The test scene** comes from the first game that uses the package: 3,786 spruces and saplings plus 447 seedlings on its largest map.
- **Why the groups are no stand-in** (host, 23 Dec 2026). The owner ruled out example crowns, surrogates and billboards on 22 Dec 2026. A group is none of these. Each is computed from this tree's own shoots, in their place, and is drawn only while it is a few pixels wide. No two different trees share a crown, and no picture is used.
- **The renderer's present groups failed R11 and R12**: they average a group into its centre, so a spruce at 250 m covered 54 % of its area and lost 10 % of its height ([DESIGN.md](../evidence/a-three-js-forest-of-whole-trees-runs-at-game-speed/DESIGN.md)). The new rule replaces them for the package. Studio and Unreal keep theirs until a later spec.
- **The far wood is swept by a small writer of its own**, not by `coarse_prefix`: that pulled 43 KB of the Studio's wood code into the Wasm and gave too many triangles.
- **Size ceilings are alarms** (owner, 23 Dec 2026): 2,000,000 bytes for the Wasm, 40,000 for `three.js`, and the forest entry its own 40,000. The 5 % growth check per pull request holds size. This supersedes R8's 25 bytes.
- WebGL cannot choose detail on the card the way our WebGPU renderer does, so the choice per tree or per group of leaves probably runs on the CPU. Unproven; the design note settles it.
- 60 pictures a second is the host's choice of bar.

## Outcome

Two pull requests: the steps as plain meshes (#354), then `ThreeForest` from `telperion/forest`. The parent chat closed the work with the second on 24 Dec 2026, without further optimisation; the numbers are in [RESULT.md](../evidence/a-three-js-forest-of-whole-trees-runs-at-game-speed/RESULT.md).

Met: R1, R2, R3, R8, R10, R11, R12 and R13, and R14 but for the look in the game itself. R6 is met by naming in the package's README what a step does not do.

Left out, and how a game notices it:

- **Speed (R4).** On the RTX 3080 about 4,000 spruces take 13 to 15 ms a picture from the high camera, in the middle of the readings. One picture in a hundred took up to 21 ms on a busy desk, a short hitch. From the ground they take 20 to 24 ms, so about 45 pictures a second. Choosing the detail takes 1.4 to 2.4 ms, and the bar was 2.
- **Light.** The spruce's steps are up to 14 % too dark and the pine's up to 16 % against the sun; the oak from 280 m on is 12 % too bright. A tree changes brightness slightly as it steps. The likely cause is in the tree they are compared with: the normal of a needle is read outside the needle. That is repaired in its own work, and these figures are read again then. The spruce's 0.28 and 0.2 m steps were not read under the last rule.
- **Wind (R6).** No tree of a forest sways. One that must stands beside it as a `buildThreeTree` group.
- **Seasons (R6).** A season is a model built for it, so a change of season is a change of models.
- **Fruit.** In a step it has the petals' colour.
- **The game's own material.** `ThreeForest` takes none, so snow on the needles needs `buildThreeSteps` and the game's own instancing.
- **Shadows.** They come from groups four times as wide and end where the sun's shadow map ends. Trees beyond look paler.
- **Changing step.** A tree changes at once, without a fade, and no walk-in clip was made with the forest (R5).
- **Hidden trees** behind others are drawn.
- **Placement.** The forest must stand unmoved, and a tree's scale must be even.
- **Loading (R7).** A 40-year spruce takes 4 to 7 s to grow, most of it its steps. Memory on the card and transfer size were not reported.
- **Other machines (R4).** The M3 Max and phones were not measured.
- **Landing page and Export dialog (R9)** do not show a forest; the two READMEs and the example page do.

## Friction

What each entry of the working record asks for, proposed for the host to decide:

- Waits in the card's and the memory's queue (23 Dec 12:43, 14:35; 24 Dec 03:50, 09:00): answered by the shared card (#366) and by oldest first in `telperion-heavy`.
- WebGPU shadow timings repeated (23 Dec 14:00): the example's trial script counts frames itself. Nothing more.
- Tuning brightness on the card (23 Dec 17:50) and long `steps.mjs` runs (24 Dec 03:50, 09:00): start with young trees on the software renderer, and one tree a run. Practice, no change.
- The shell guard's redirects (23 Dec 19:35): local setup.
- `generation_limit_guard` entries written by hand (23 Dec 19:55): proposed, print undeclared sites as ready entries.
- A built `dist` hid a failure CI had (24 Dec 06:05): proposed, the gate's browser tests run with `dist` moved away.
- Failures known on master stop the card half (24 Dec 09:00): proposed, a list of them the gate reads.
- The core without geometry failed only after 14 minutes: proposed, `cargo build -p telperion-core --no-default-features` joins the quick guards in `AGENTS.md`.
- Time limits failed on a busy desk (24 Dec 12:30): proposed, count processor time, as the card half does.
- `test:three` ran out of memory beside the gate (24 Dec 14:20): proposed, its dev server watches no files.
- CI's `bindings` failed on a stale line (24 Dec 14:45): proposed, `npm run test:bindings` joins the quick guards in `AGENTS.md` for a change to the Wasm.

## Open Questions

None for the owner.
