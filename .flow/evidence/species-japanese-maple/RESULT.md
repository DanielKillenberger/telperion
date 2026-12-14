# Japanese maple · 14 Dec 2026

> On `master` this summary stands alone. The stills, scripts and data it names are at `aef270243` on `goal/living-forest-cinema` (PR #226), under `.flow/evidence/species-japanese-maple/`: `git show aef270243:.flow/evidence/species-japanese-maple/<file>`.

The tree at ABI 11 has a broad ruby crown with a curved trunk, low forks and open tiers. The close-up still fails the palmate leaf target. This build adds a table and registry entries only to the product. It keeps all wood physiology at the family defaults.

## What the leaf can express

The red garden form takes its colour and blade scale from [NC State Extension](https://plants.ces.ncsu.edu/plants/acer-palmatum-bloodgood/). The [RHS description](https://www.rhs.org.uk/plants/90785/acer-palmatum-bloodgood-a/details) calls for five to seven slender points. The [detail sheet](detail.jpg) shows the actual two-blade spray. Each blade has three pairs of lateral projections and a tip. The projections sit in rows, with broad ends. They cannot radiate from the base.

In `pipeline/foliage/outline.rs`, `half_width` returns one width at each distance along a midrib. `element.rs` fills the entire section between those margins. The 67 × 81 mm nominal blade uses 24 axial segments, three crests per side and depth 0.96. Each internal sinus retains 20.32% of the local envelope. In the first blade of the age-48 mesh, the distances between opposite edge vertices at stations 4, 8, 12, 16 and 20 measured **49.108, 14.035, 68.744, 10.540 and 24.770 mm**. The two narrowings occur a third and two thirds along the blade. Trials with two crests or more axial stations changed the contour but kept those lateral bands. A radial fan would require a different shared outline capability. No maple-specific geometry was added.

## Shape and proof

The first trial had a long straight leader and foliage down to 0.31 m on seed 42. Lower apical control, more wander, upright young branches and declining distal pitch produced the open fork and flatter tips. The winter view still shows a central stem through the crown. Reduced transmission kept a dark burgundy interior under the bright red tips.

Core species metrics from the mesh request at age 48, metres throughout.

| Seed | Height | Crown width | Crown base | Diameter at breast height |
| --- | ---: | ---: | ---: | ---: |
| 42 | 5.262 | 7.738 | 1.055 | 0.321 |
| 1 | 5.777 | 8.525 | 0.841 | 0.275 |
| 7 | 5.653 | 8.612 | 0.772 | 0.306 |

I inspected each native still from the rebuilt preset. The headless example ran under `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan` on RTX 3080 at four samples per pixel, seed 42, no figure, fill 0.84. Angles below are camera azimuth and elevation in degrees.

- [Sapling](sapling.jpg) at 145/7, age 7. A slim bent stem with sparse basal shoots.
- [Mature](mature.jpg) at 272/5, sun elevation 24°. The light catches the upper and outer tiers. The tree carries 32,101 spray instances.
- [Detail](detail.jpg) at 86/7 from 3.8 m, target height fraction 0.21. The left panel shows grey-brown bark, flare and exposed roots. The right shows the leaf view at 5/10, level 0.
- [Winter](winter.jpg) at 105/5. Bare view hides foliage on the same mature tree and reveals fine horizontal sprays.

## Verification

Formatting, generation guard, compile size, catalogue identity, preset values, parameter reference, capability, catalogue row bounds, preset sweeps, forest geomorph endpoints and the maple GLB round trip passed. The two catalogue digests include the new family and its walks. All 31 focused Studio and browser preset tests passed after building the render and Studio export bindings. Browser bindings checked leaf anatomy, deterministic builds and identity. The dist suite built all 30 cases, using 22, 22 and 19 MiB for maple seeds 1, 7 and 42. The Three.js motion test passed on SwiftShader. A separate mature maple through telperion/three yielded seven meshes and 0.376 m of tip displacement after 90 wind updates.

The regenerated browser catalogue and package build passed. Local size ceilings passed with 1,060,270 of 1,338,000 bytes for telperion.wasm and 112,974 of 200,000 for presets.js. Growth against a PR base was outside this check.

Two ci-profile generation_digest runs on seed 42 matched byte for byte.

```json
{"fieldOnly":{"field":"9abb3c0f22eedf5d","leaves":"669b18c6d2d9c95b","plan":"f5571a351db5f4e5"},"mesh":"8fb32173d6e4e84f","pipeline":{"element":"7c566fe2205c01ab","field":"9abb3c0f22eedf5d","leaves":"c3c0081c8696bbac","plan":"f5571a351db5f4e5","structure":"2316d8b4dd3fce2f","tree":"a04c6964abf55c43","wood":"b9eff6e49e9ee40c"},"preset":"japanese-maple","seed":42}
```

## Review round 1

Reproduced S1–S4 on 1716352ea. Both material lists omitted Scots pine and Japanese maple. MCP and public library tests expected eight entries and received ten. The corrected lists preserve the native wire comparisons, and both counts now follow the compiled catalogue. All five material tests and 35 MCP and public library tests passed after the changes. Formatting passed.
