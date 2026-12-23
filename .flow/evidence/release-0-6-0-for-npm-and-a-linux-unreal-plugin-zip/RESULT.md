# Release preparation: result

23 December 2026. The zip and the npm tarball were built and tried when the versions still said 0.6.0. The owner then made the next release 1.0, so 0.6.0 is never published, and this branch carries master's versions again. The tests below stand for the script, the plugin and the package. `telperion-1-0` repeats them on its own release commit.

Tested with phone, pine, bark, push, leaf outlines, needles, library and stalk colours (master 8e1de3738), before a cut took the fine twigs (#326).

## Checks for the pull request

At 71ea4f1df. No file in the core, render, Wasm, materials, export, FFI or tuning crates differs from master.

| What | Result |
|---|---|
| `scripts/gate.py`, with the graphics card hidden, as on CI | green: every Rust suite, the package check, the core without geometry, the TypeScript tests |
| The render and tuning crates on the RTX 3080, driver 620.85.02 | all pass but five. `lobe_shade`, `petal_white`, `prefix_lod` and `thinning` were known. `concurrent_request` is new: it asks for 64 devices and does not end within 120 s, nor within 400 s alone |
| `tests.yml`'s native FFI and C++ harness, `site:build`, `studio:export:verify` | pass |
| The migration guide's code block, run from the guide against this build | all eight 0.5.0 presets grow and draw through `telperion/three`; Telperion and Laurelin keep flowers |
| Studio's export dialog at 1280×900 and 390×844 | looked at; the new section reads well on both. The tree behind it was a stand-in |

`concurrent_request` is not among the four failures of #326's last local run, and the device code has not changed since. The graphics driver has, so it is the likely cause. Not proven.

## The code as tried

| What | Result |
|---|---|
| Linux zip from 6a3445ee1 | made in 418 s at 3.2 GiB |
| That zip in a new project from Unreal's Blank Blueprint template, plugin switched on, both variables unset | oak, pine and cherry grow and draw; no error in the editor's log |
| npm package: build, size limits, `test:dist` | pass; Wasm 1,363,972 of 1,400,000 bytes, `three.js` 15,975 of 16,000 |
| npm tarball in an empty Vite and TypeScript project with three 0.187 | type-checks, builds, and draws oak, pine and cherry in wind with no console error |
| The migration guide's function on all eight 0.5.0 presets | every one grows, keeps its live parameters and draws through `telperion/three`; Telperion and Laurelin keep their flowers |

![Unreal: oak, pine and cherry; oak bark close up; pine at half the distance](final-unreal.jpg)

Above, the three trees from the zip. Below left, the oak's bark at 2.5 m: furrows and lobed leaves on a twig. Below right, the pine closer up, where its outer shoots are plain spikes without needles. The zip made before #327 draws the same spikes, so this is not new. It is named as a known limit.

![three.js from the tarball: oak, pine and cherry; one leaf of oak, maple and beech, one pine shoot](final-npm.jpg)

The oak has its lobes, the maple its fingers, the beech its teeth, and the pine's needles are open.

## Phase 1, before the last fixes

| What | Result |
|---|---|
| Linux zip from `scripts/ue-release-zip.sh`, commit 6a166536d | made in 601 s at 3.2 GiB; 11.6 MB, 128 files |
| That zip in a new project from Unreal's Blank Blueprint template, both variables unset | both libraries load from the project's own `Plugins` folder; a tree grows |
| That project as it is, packaged with `BuildCookRun -build` | **fails**: "no targets have been found" |
| The same project with a C++ module and two targets, written by hand as New C++ Class writes them | packaged in 482 s at 3.3 GiB with no warning or error; the packaged game runs and grows the tree, but logged one engine error (fixed since, see below) |
| The same project without C++, with `"EnabledByDefault": false` in the plugin's descriptor and the plugin enabled in the project (in this branch since the parent agreed) | packaged in 330 s at 3.4 GiB; the game runs and grows the tree, with the same engine error (fixed since) |
| npm tarball in an empty Vite and TypeScript project with three 0.187, before #317 and #318 | compiles, builds and draws an oak through `telperion/three` |
| `npm run test:dist`, before #317 and #318 | pass |

![Oregon white oak, age 30, seed 42, in the empty project](empty-project-oak.jpg)

The picture shows a leaning oak with pale bark, a root flare, a lit green crown and its shadow on the ground. A few small leaf clusters beside the lower trunk hang in the air with no visible twig.

Three faults came up and are fixed here:

- The plugin did not compile for any game, only for the editor, because one include was missing. No CI job builds the plugin.
- A library linked on the build machine needed glibc 2.43. The script links it with Unreal's toolchain, and it now needs 2.28.

- A packaged Development game logged "Ensure condition failed: ... UVChannelData.bInitialized" once, just after the first tree appeared. The plugin now marks that data as set, with densities of zero, as the editor itself does.

**Proof, from the zip built from fca895b85:** a new Blueprint project with no C++ class, the plugin switched on in the project, packaged in 276 s at 3.4 GiB. The game ran for 62 frames, grew the tree and exited with 0. Its whole log of 1,711 lines holds no error and no ensure. It holds four engine warnings, none about the plugin: two on Vulkan bindless, one on a profiler toolset, and one on memory still held at exit.

Unreal's `BuildPlugin` removes `EnabledByDefault` from the plugin it packages, so a first zip still could not be packaged from a Blueprint project. `scripts/ue-release-zip.sh` puts the setting back and refuses a zip without it.

## Leaves without lobes (fixed by #324)

![Oak and maple leaves in 0.5.0, telperion/three, the Studio and Unreal](leaf-lobes.jpg)

#232 (d29c3c36a) moved the outline from the mesh into the material. The family still holds the lobes. The Studio renderer and the Unreal plugin drew them; `telperion/three` and the GLB export drew the uncut mesh until #324. #232's spec records this as a known follow-up. The oak leaf fell from 172 to 60 triangles. The maple, new since 0.5.0, has 120 for a pair of leaves.

## Leaves that hang in the air in Unreal

![The same tree in Unreal as shipped, in Unreal without coarse wood, and in the Studio](floating-leaves.jpg)

The twig is in the grown tree: limb 343, about 5 mm thick, with 9 leaves, each within 22 mm of its wood. Unreal's coarser wood levels leave out all wood under 20 mm (then 52 mm) thick, and the coarsest is in use as soon as the whole tree is in view. The leaves stay. With `bEnableMultiLodWood` off, or in the Studio, the twig is there.

| Oak wood in Unreal, triangles | Age 30 | Age 40 |
|---|---:|---:|
| Finest level, every twig | 453,736 | 914,674 |
| Without wood under 20 mm | 43,775 | 85,952 |
| Without wood under 52 mm, used for a whole tree in view | 10,940 | 23,240 |
| Every twig, rings of three sides | 124,472 | 259,964 |
