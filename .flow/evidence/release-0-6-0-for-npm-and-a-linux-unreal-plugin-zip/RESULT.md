# Release 0.6.0: result of phase 1

23 December 2026. Phase 1 tests the way to the release. The final tarball and zip are made and tested again from the release commit, once push, bark and stalk colours are on master.

| What | Result |
|---|---|
| Linux zip from `scripts/ue-release-zip.sh`, commit 6a166536d | made in 601 s at 3.2 GiB; 11.6 MB, 128 files |
| That zip in a new project from Unreal's Blank Blueprint template, both variables unset | both libraries load from the project's own `Plugins` folder; a tree grows |
| That project as it is, packaged with `BuildCookRun -build` | **fails**: "no targets have been found" |
| The same project with a C++ module and two targets, written by hand as New C++ Class writes them | packaged in 482 s at 3.3 GiB with no warning or error; the packaged game runs and grows the tree |
| The same project without C++, with `"EnabledByDefault": false` in the plugin's descriptor and the plugin enabled in the project (a trial, not in this branch) | packaged in 330 s at 3.4 GiB; the game was not run |
| npm tarball in an empty Vite and TypeScript project with three 0.187, before #317 and #318 | compiles, builds and draws an oak through `telperion/three` |
| `npm run test:dist`, before #317 and #318 | pass |

![Oregon white oak, age 30, seed 42, in the empty project](empty-project-oak.jpg)

The picture shows a leaning oak with pale bark, a root flare, a lit green crown and its shadow on the ground. A few small leaf clusters beside the lower trunk hang in the air with no visible twig.

Two faults came up and are fixed here:

- The plugin did not compile for any game, only for the editor, because one include was missing. No CI job builds the plugin.
- A library linked on the build machine needed glibc 2.43. The script links it with Unreal's toolchain, and it now needs 2.28.

Not run yet: the full local gate, the native FFI and C++ harness job, and review.
