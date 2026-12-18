# Botanical flowering

The reference is e33c4a721. The two new bloom shares default to zero. The preset metadata gains two fields and all original preset values stay in place. The four catalogue text digests now include the fields, walks, overrides and named refusals. No shipped preset table or renderer changed.

## Dormant byte comparison

Run [the corolla Wasm probe](../fused-tubular-and-bilateral-corolla/wasm.mjs) on an esbuild Node ESM bundle of src/browser/core.ts and the same revision’s dist/telperion.wasm. It builds surface, foliage, organs and structure at seed 42, hashes all returned typed arrays including lengths in sorted property order, and checks the active corolla changes the Yoshino organ. The base and candidate gave the same twelve SHA-256 records below. Package Wasm went from 1,322,571 to 1,324,962 bytes (+2,391). Three.js stayed at 15,973 bytes.

```text
ordinary d0c2931cddff0a16af8f8fe28dad6403410caa74e0fb62a31cc5f5f44dc11caf
oregon-white-oak 69a1bac5323d265ea97a7a12d89fb5ca399d76b184665fabad8e2edec1726dd8
norway-spruce 4f0894a720224af77ce99eda327fcd3729e99af9665cab4daeae215b743b4a15
scots-pine 70fb9b3644d9ef24c89c9856628f458a651f5427b057eefcfdfe2b8f94e39461
japanese-maple 3f45df2d3ea34d15d723da8b6adbd07d25cd07536de466459136f85de15ec81f
european-beech fd3a2d6f25103f80d5ff58803aae2bfcf2b0efa30f4cb27f17213720f69d0ba3
silver-birch 4a5da5facb94512cd83fc00c02ac983c159479e728890087f996ff22104f4a2e
weeping-willow 4fbe8fc46481d6cde876f6618a218b8f10659da05425c86725beaa90de4c9309
date-palm b77b1c84a551605300c9ffd7091bc51ead67fddbecd0d92e8bcd11cbcbf16660
yoshino-cherry 9a94594110f105341b15bb196372dc80f340172a738d9142a33441daa8464b50
telperion 18c16ee65ede9ddf993c8944b39eb3617845021b237eb5fac390c40f319dd5c7
laurelin 2aac12f9282d15bc974032d11d470ecc1a3003bb887d60cbee90911d8796dd2d
```

## Tests

The 52 bloom checks passed, including all #281 weld, curvature, intersection, filament and endpoint checks. The axil tests check precedence including explicit zero, leaf contact within packed spacing, paired and alternate placement, field-only equivalence, foliage prefix independence, the seasonal gap, a ten-interval seating walk and near-ground clearance. Both guards, eight identity checks and the two generated references passed.

The three new checks failed on 07b6ce019 and passed on 4061befd6. A 1% blend from 0.8 natural flowering towards an explicit zero now flowers at 0.792. Removing all carried leaves keeps the same flower instances. A field-only request on a handed tree without carried stations emits no leaf or organ output. All 11 supernatural checks passed. The gallery and browser captures predate these fixes. They use full foliage, no blending and a carried crown, outside all three corrected cases.

## RTX 3080 gallery

The [capture source](gallery.rs) runs as a temporary telperion-render example under the ci profile. Arguments are the destination and optional study names. These are flower studies on the Yoshino host at seed 42, with the four natural studies grown at age 14 and supernatural disabled. They are not new species presets. For each, the images show front, profile, oblique, shoot detail, and streamed Forest oblique after add_tree_streaming and Hero promotion. Full-resolution 1024² source PNGs remain under raw/. The camera selects an exterior, forward-facing floret. The first needle-sized leaf study produced dense sprays that obscured the blossoms. The revised study uses a broader blade to inspect opposing axils. The geometry uses a short positive rachis because the existing zero-length case receives leaf curl in the renderer, as recorded in the corolla proof.

The [corolla comparison](bilateral.jpg) repeats the earlier bilateral, trumpet and redbud fixtures. The upper lobes rise behind the filaments and the broad lower lip on the first row. The trumpet rim remains round and the redbud’s upper lobes remain distinct. The Forest and Hero obliques show the same form.

[Rosemary](rosemary.jpg) uses ANGLE=4 and raw/gallery4. Top row shows front, profile and the view across opposite clusters. Below are Hero and Forest obliques and shoot detail. Two clusters of two develop from the same station, one on either side of the twig. A leaf partly covers the lower petal in both obliques. Hero and Forest differ in the nearby leaf silhouette. [Natural flowering](natural.jpg) uses raw/gallery for Yoshino and forsythia and raw/gallery0 (ANGLE=0) for jasmine. Yoshino retains terminal clusters, forsythia shows opposing yellow four-lobed flowers, and jasmine shows separate white axillary flowers. Nearby leaves cross parts of the Yoshino and forsythia flowers. The bilateral, trumpet and redbud comparison uses raw/gallery. Each of the seven Forest views promoted one Hero.

## Local verification

The two reference checks, 10 catalogue checks, preset wire walk, 15 opposite attachment checks, 15 scale spray checks and 183 core library checks without default features passed. The Node suite passed 675 tests after the MCP help was corrected to explain both natural and legacy flowering. The package build, artifact budgets and typecheck passed. The full local gate is deferred to integration by host direction.

The MergeFoundry browser and system Chromium could not obtain a WebGPU adapter. With Playwright’s bundled headless shell and Vulkan, the Studio harness passed 11 presets, age changes, views, two timing sessions and two orbits. Its optional five-minute soak was off. A focused live test opened Yoshino, turned supernatural effects off, and set Flowering and Axillary share to 0.8 in Sculpt. Each edit redrew without an alert. The labels and controls fit the Flowers panel at 1280×900, 390×844 and 375×812.
