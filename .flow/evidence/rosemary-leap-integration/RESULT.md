# Tuscan Blue rosemary at year seven

The [study recipe](../../../crates/telperion-core/tests/rosemary.json) overlays European beech on a single growth cycle. It changes form, foliage, bark and natural bloom. The only wood override is the study’s evergreen retention setting. This is a visual study of Salvia rosmarinus, outside the shipped catalogue.

[Gratani and Varone (2006), p. 164](https://ps.ueb.cas.cz/pdfs/phs/2006/02/01.pdf#page=4) measured individual rosemary leaf lives of 9 ± 2 months in Mediterranean maquis. Overlapping cohorts can keep a shoot green through the year. In this annual model the host chose `leafYears = 3` for the study, the first value at which `twig_steer::leaf_persistence` reaches 1. This models full evergreen shoot retention. The measured life of an individual leaf remains much shorter.

## Matte foliage and regular spacing

Daniel asked for wider needles, less crowding, deeper greens and less gloss after inspecting the first whole-shrub view. The blade measures 26 × 5.45 mm before rolling, with margin roll −0.74, axillary flush 0.23 and apical tuft 0.25. The visible width varies with the view. Branch readiness is 1.85, fine shoot leaf area 0.0065 m² and twig reach 93 mm. Front RGB is (0.017, 0.043, 0.013). Pubescence is 0.30, sky occlusion 0.50, crown shading 0.47, gloss zero and leaf reflectance 0.015.

The first matte study at 5dddcc422 still crowded pairs together and left bare green tips. On that revision, the synthetic test measured 5.625 mm between nodes. Two equally weighted spans of length 4 and 0.72 times the spray axis each received six sprays. With the new placement they receive five evenly spaced sprays and one fitted to the tip, respectively. The last peg reaches the end within 0.1 mm. The target pair spacing is 9 mm before rounding the pair count and fitting the spray to the branch.

The first tiled plant still had 29.54 mm of wood past the highest bearing span. At the intermediate evergreen setting of 2 the last chord carried no foliage. With full persistence the seed 1 test measures coverage all the way to the highest node. Flowering 0.83 and three florets keep the blue clusters visible despite the smaller number of axillary sites. At the same age the number of foliage instances fell from 19,670 to 5,477 on seed 1 and from 17,220 to 4,454 on seed 7. Each instance can carry several blades.

## RTX 3080

Hero is on the left and streamed Forest on the right. Each half is a full 1024² capture. The Forest test adds the same grown mesh through add_tree_streaming, submits its full detail, renders five frames and checks a promoted Hero with no frame error.

| Seed | Wood height | Lowest non-stool lateral | Basal feet | Cane samples 4–15 mm below 10 cm | Foliage instances |
| --- | --- | --- | --- | --- | --- |
| [1](whole-1.jpg) | 1.093 m | 3.35 cm | 7 | 4 | 5,477 |
| [7](whole-7.jpg) | 1.127 m | 3.10 cm | 6 | 3 | 4,454 |

The fork measurement uses the growth arena. Stem and basal renewal centre points cleared flat ground and all sampled hydraulic conductances, sapwood, sections, node coordinates and radii were finite. Ground clearance here covers cane centres, not every triangle at the root contact.

- [Collar](collar-1.jpg) shows the bare lower wood. The host-approved 4.5 mm maturity threshold and 0.75 exfoliation show longitudinal streaks and flecks. Warm longitudinal strips stand out against grey-brown outer bark. Individual fibres are subtle in the shade.
- [Sprig](sprig-1.jpg) shows the upright shoot, paired blades and silver undersides. Relative to the three supplied Tuscan Blue reference photos, the shrub has more open space between its outer shoots. The central sprig now has paired leaves at the rounded tip. The former long green extension is gone in both views. Some side shoots still have visible lengths of bare stem, particularly on the upper left of seed 1. The brightest leaf backs still catch the light. At the allowed minimum of 0.2 for both tip sharpness and base fullness, several leaves still look more pointed than the reference. The whole views show seed 1’s wider spread and seed 7’s narrower crown.
- [Flowering shoot](flower-1.jpg) and [close view](lip-1.jpg) show blue flowers on 2.5 mm stalks around the upper leaf station with supernatural growth off. The blue lips read clearly, with some stamens visible in profile. A foreground blade overlaps the central cluster in projection, and the macro view shows a leaf across part of the left flower. The photos show denser clusters of unopened buds. Neither the images nor the local seat tests prove global collision freedom.
- [Studio at 1280 × 900](studio.jpg) shows seed 1 next to the scale figure. The session browser returned no adapter. Headless Chromium on Vulkan reported Ampere, with no console errors, failed requests or page exceptions. Open the recipe as query parameters on /tree/european-beech with seed=1 and age=7, using each slash path as the parameter name, hide the panel and zoom out.

Run the ignored gallery with ROSEMARY_DIR set to the absolute raw directory under this folder. Use flock /tmp/telperion-gpu.lock telperion-heavy 8 --threads 2 -- cargo test --profile ci -p telperion-render --test rosemary -- --ignored --nocapture. The additional lip camera used the same seed and recipe. I inspected each PNG at full resolution.

## Decussate needle sprays

On the original study the positive rosette cap bypassed composite geometry. The rendered element had 572 vertices, one fascicle. Changing only that cap to zero produced 24,036 vertices before the pairing correction. The woody recipe now uses a zero cap. A separate small-blade test reproduced the actual composite defect on 0c04223fe with `paired 31 spiral 31`. Full opposite share now targets 9 mm between paired nodes, alternating across X and Z, with adaxial faces turned toward the shoot tip. The first pair crosses X at the bud seat. Scale and fan weights recede as pairing rises. No new wire or species test is involved.

The first composite views still showed tip bunching. The span test on 8b1316732 measured `bare gap 23.14793621728839 mm` for six sprays on a bearing four spray lengths long. Linear placement along the available wood now passes the gap check. It preserves each spray’s original bearing and the older single-leaf path. The spray tests cover both rosette settings, first-pair alignment, face normals, count transitions and span coverage.

The additional contribution from length-based allocation rises linearly from zero at a target-to-blade area ratio of 7.5 to the full opposite share at 12. The test sweeps both inputs and checks the knees. The existing geometry family selection at 7.5 and integer instance counts remain discrete. The weighting uses the undivided reference blade. Orientation still follows the leaf section. A lone spray sits at the distal end. Longer spans share the available run evenly within the botanical size bound. Basal and seasonal loss still apply.

Review round three retained the field fix. S2 exposed 5,088 indices instead of 4,656 just below full pairing in a real rosemary blade. The extra copy passed triangle validation in that case, but its scale was below float resolution. The spray now applies the same cutoff as axillary flush. The test validates both free and appressed sprays.

On 514f17faa the appressed shoot flipped direction at full pairing (S3), and a flattened fan reassigned surviving blades at 1/17 pairing. Applying appression before turning the blades and keeping their original fan slots fixed both jumps. The tests compare vertices across every blade count change. Neither correction changes the pictured full-pair study, whose appression and fan weights are zero.

## Composition

On 41fd2c9af the new axil test failed at 35% basal shedding with a 17% foliage prefix. A detail-only skip ran before the axil capture. The fix keeps permanent basal rejection first and postpones the detail skip until after bud capture. Seasonal leaf fall still permits out-of-season buds as specified in #291. Tests match every collapsed flower to a retained station and compare packed flower transforms across prefixes at three shedding values.

The non-carried station path builds the fascicle frame from the tucked primary. The synthetic test compares plan, count and placed blades with shedding and flush enabled. The carried path uses the same undivided reference element during coverage and placement. The owner audit found zero bare ends tapered across three seasonal retention levels with fascicles enabled.

Round one of review found a single issue across the three lenses. On 3ba6ce5a0 field-only growth skipped coverage even when the field read axillary flowers. This changed 156 flower cells on the 32³ grid. Sharing the predicate with placement brought the difference to zero. The 16 focused checks included the non-axillary skip and all three rosemary tests.

## Verification

- Both guards passed after classifying the six numerical blend and indexing expressions in the generation limits inventory. The RTX gallery, 8 catalogue identity checks and 161 focused core tests passed on the tiled study.
- The earlier integration passed 190 core tests without default features and 675 npm tests including 12 native/Wasm structure comparisons, legacy hydration, Studio MCP search and natural flowering. [Draft #296](https://github.com/DanielKillenberger/telperion/pull/296) records the rerun and hosted checks for this revision. Typecheck, npm run build and artifact budgets passed. telperion.wasm measured 1,318,713 bytes and three.js 15,973.
- The [seed 42 Wasm probe](../fused-tubular-and-bilateral-corolla/wasm.mjs) matched all 12 [e33c4a721 digests](../botanical-axillary-flowering/RESULT.md). It hashes the returned typed arrays for surface, foliage, structure and organs. The seven zero-valued fields intentionally change catalogue serialization.

The host chose focused checks and hosted CI for the draft, deferring the full local gate. A merge-tree check against ec54504ee produced no conflicts.
