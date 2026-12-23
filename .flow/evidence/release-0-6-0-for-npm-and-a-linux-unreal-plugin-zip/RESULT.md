# Release 0.6.0: result of phase 1

23 December 2026. Phase 1 tests the way to the release. The final tarball and zip are made and tested again from the release commit, once push, bark and stalk colours are on master.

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

## Leaves without lobes

![Oak and maple leaves in 0.5.0, telperion/three, the Studio and Unreal](leaf-lobes.jpg)

#232 (d29c3c36a) moved the outline from the mesh into the material. The family still holds the lobes. The Studio renderer and the Unreal plugin draw them; `telperion/three` and the GLB export draw the uncut mesh. #232's spec records this as a known follow-up. The oak leaf fell from 172 to 60 triangles. The maple, new in 0.6.0, has 120 for a pair of leaves.

## Leaves that hang in the air in Unreal

![The same tree in Unreal as shipped, in Unreal without coarse wood, and in the Studio](floating-leaves.jpg)

The twig is in the grown tree: limb 343, about 5 mm thick, with 9 leaves, each within 22 mm of its wood. Unreal's coarser wood levels leave out all wood under 20 mm (then 52 mm) thick, and the coarsest is in use as soon as the whole tree is in view. The leaves stay. With `bEnableMultiLodWood` off, or in the Studio, the twig is there.

| Oak wood in Unreal, triangles | Age 30 | Age 40 |
|---|---:|---:|
| Finest level, every twig | 453,736 | 914,674 |
| Without wood under 20 mm | 43,775 | 85,952 |
| Without wood under 52 mm, used for a whole tree in view | 10,940 | 23,240 |
| Every twig, rings of three sides | 124,472 | 259,964 |

Not run yet: the full local gate, the native FFI and C++ harness job, and review.
