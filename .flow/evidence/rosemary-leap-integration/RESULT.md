# A flowering rosemary at year seven

The [study recipe](../../../crates/telperion-core/tests/rosemary.json) overlays European beech on a single growth cycle. It keeps the wood physiology of that baseline and changes form, foliage, bark and natural bloom. This is a visual study of Salvia rosmarinus, outside the shipped catalogue.

## RTX 3080

Hero is on the left and streamed Forest on the right. Each half is a full 1024² capture. The Forest test adds the same grown mesh through add_tree_streaming, submits its full detail, renders five frames and checks a promoted Hero with no frame error.

| Seed | Wood height | Lowest non-stool lateral | Basal feet | Cane samples 4–15 mm below 10 cm | Foliage instances |
| --- | --- | --- | --- | --- | --- |
| [1](whole-1.jpg) | 1.037 m | 1.15 cm | 7 | 6 | 195,324 |
| [7](whole-7.jpg) | 1.131 m | 0.87 cm | 6 | 4 | 170,029 |

The fork measurement uses the growth arena. Stem and basal renewal centre points cleared flat ground and all sampled hydraulic conductances, sapwood, sections, node coordinates and radii were finite. Ground clearance here covers cane centres, not every triangle at the root contact.

- [Collar](collar-1.jpg) shows the bare lower wood. The host-approved 4.5 mm maturity threshold and 0.75 exfoliation show longitudinal streaks and flecks. Warm longitudinal strips stand out against grey-brown outer bark. Individual fibres are subtle in the shade.
- [Sprig](sprig-1.jpg) shows the silver backs, small folded terminal leaves and a neighbouring bare shoot with a rounded end. The first recipe left many dark bare shoots. I reduced twig forking, increased leaf area and gave young wood a green tint. Some bare green ends still extend past nearby fascicles.
- [Flowering shoot](flower-1.jpg) and [single corolla](lip-1.jpg) show pale violet lips on opposite axils, including paired filaments. Shorter petals and a 13 mm stalk relieved crowding in the initial study. I saw no leaf piercing the focal corolla. Nearby foliage obscures some flowers. The view and local clearance tests do not establish global collision freedom across neighbouring shoots.
- [Studio at 1280 × 900](studio.jpg) shows seed 1 next to the scale figure. The session browser returned no adapter. Headless Chromium on Vulkan reported Ampere, with no console errors, failed requests or page exceptions. Open the recipe as query parameters on /tree/european-beech with seed=1 and age=7, using each slash path as the parameter name, hide the panel and zoom out.

Run the ignored gallery with ROSEMARY_DIR set to the absolute raw directory under this folder. Use flock /tmp/telperion-gpu.lock telperion-heavy 8 --threads 2 -- cargo test --profile ci -p telperion-render --test rosemary -- --ignored --nocapture. The additional lip camera used the same seed and recipe. I inspected each PNG at full resolution.

## Composition

On 41fd2c9af the new axil test failed at 35% basal shedding with a 17% foliage prefix. A detail-only skip ran before the axil capture. The fix keeps permanent basal rejection first and postpones the detail skip until after bud capture. Seasonal leaf fall still permits out-of-season buds as specified in #291. Tests match every collapsed flower to a retained station and compare packed flower transforms across prefixes at three shedding values.

The non-carried station path builds the fascicle frame from the tucked primary. The synthetic test compares plan, count and placed blades with shedding and flush enabled. The carried path uses the same undivided reference element during coverage and placement. The owner audit found zero bare ends tapered across three seasonal retention levels with fascicles enabled.

Round one of review found a single issue across the three lenses. On 3ba6ce5a0 field-only growth skipped coverage even when the field read axillary flowers. This changed 156 flower cells on the 32³ grid. Sharing the predicate with placement brought the difference to zero. The 16 focused checks included the non-axillary skip and all three rosemary tests.

## Verification

- Both guards passed, as did 8 catalogue identity tests, 125 focused core tests and 190 core tests without default features. All three rosemary tests passed on the final recipe.
- npm test passed 675 tests including 12 native/Wasm structure comparisons, legacy hydration and Studio MCP search and natural flowering. Typecheck, npm run build and artifact budgets passed. telperion.wasm measured 1,316,709 bytes and three.js 15,973.
- The [seed 42 Wasm probe](../fused-tubular-and-bilateral-corolla/wasm.mjs) matched all 12 [e33c4a721 digests](../botanical-axillary-flowering/RESULT.md). It hashes the returned typed arrays for surface, foliage, structure and organs. The seven zero-valued fields intentionally change catalogue serialization.

The host chose focused checks and hosted CI for the draft, deferring the full local gate. A merge-tree check against ec54504ee produced no conflicts.
