# Tuscan Blue rosemary at year seven

The [study recipe](../../../crates/telperion-core/tests/rosemary.json) overlays European beech on a single growth cycle. It changes form, foliage, bark and natural bloom. The only wood override is the study’s evergreen retention setting. This is a visual study of Salvia rosmarinus, outside the shipped catalogue.

[Gratani and Varone (2006), p. 164](https://ps.ueb.cas.cz/pdfs/phs/2006/02/01.pdf#page=4) measured individual rosemary leaf lives of 9 ± 2 months in Mediterranean maquis. The host chose `leafYears = 2` as an annual-model approximation for overlapping evergreen cohorts. It makes young lateral wood eligible for continued clothing in `twigs.rs`. The number represents retention across growth years and should not be read as a measured two-year leaf lifespan.

## Matte foliage study

Daniel asked for wider needles, less crowding, deeper greens and less gloss after inspecting the first whole-shrub view. The blade measures 26 × 5.45 mm before rolling, with margin roll −0.74 and axillary flush 0.43. The visible width varies with the view. Branch readiness is 1.85, fine shoot leaf area 0.0065 m² and twig reach 93 mm. Front RGB is (0.017, 0.043, 0.013). Pubescence is 0.30, sky occlusion 0.50, crown shading 0.47, gloss zero and leaf reflectance 0.015.

I compared the whole shrub and sprig against the supplied Tuscan Blue photographs. The first trial exposed long bare stems. A denser trial filled the tips but hid most of the flowering cluster, as did a final cross-check with intermediate settings. The third trial had the clearest flower view and distinct dark gaps between uprights, so I kept it. Seed 1 went from 40,555 to 19,670 foliage instances and seed 7 from 34,866 to 17,220. These counts measure placed foliage elements, each of which can carry several blades.

## RTX 3080

Hero is on the left and streamed Forest on the right. Each half is a full 1024² capture. The Forest test adds the same grown mesh through add_tree_streaming, submits its full detail, renders five frames and checks a promoted Hero with no frame error.

| Seed | Wood height | Lowest non-stool lateral | Basal feet | Cane samples 4–15 mm below 10 cm | Foliage instances |
| --- | --- | --- | --- | --- | --- |
| [1](whole-1.jpg) | 1.089 m | 3.35 cm | 7 | 4 | 19,670 |
| [7](whole-7.jpg) | 1.126 m | 3.10 cm | 6 | 3 | 17,220 |

The fork measurement uses the growth arena. Stem and basal renewal centre points cleared flat ground and all sampled hydraulic conductances, sapwood, sections, node coordinates and radii were finite. Ground clearance here covers cane centres, not every triangle at the root contact.

- [Collar](collar-1.jpg) shows the bare lower wood. The host-approved 4.5 mm maturity threshold and 0.75 exfoliation show longitudinal streaks and flecks. Warm longitudinal strips stand out against grey-brown outer bark. Individual fibres are subtle in the shade.
- [Sprig](sprig-1.jpg) shows the upright shoot, paired blades and silver undersides. Relative to the three supplied Tuscan Blue reference photos, the shrub has more open space between its outer shoots. The central sprig ends in a conspicuous rounded green extension above its highest blades. A few more bare lengths show at the crown edges. The brightest leaf backs still catch the light. At the allowed minimum of 0.2 for both tip sharpness and base fullness, several leaves still look more pointed than the reference. The whole views show seed 1’s wider spread and seed 7’s narrower crown.
- [Flowering shoot](flower-1.jpg) and [close view](lip-1.jpg) show blue flowers on 2.5 mm stalks around the upper leaf station with supernatural growth off. In the macro view the upper lip and stamens are visible, and a blade crosses the upper flower in projection. The photos show denser clusters of unopened buds. Neither the images nor the local seat tests prove global collision freedom.
- [Studio at 1280 × 900](studio.jpg) shows seed 1 next to the scale figure. The session browser returned no adapter. Headless Chromium on Vulkan reported Ampere, with no console errors, failed requests or page exceptions. Open the recipe as query parameters on /tree/european-beech with seed=1 and age=7, using each slash path as the parameter name, hide the panel and zoom out.

Run the ignored gallery with ROSEMARY_DIR set to the absolute raw directory under this folder. Use flock /tmp/telperion-gpu.lock telperion-heavy 8 --threads 2 -- cargo test --profile ci -p telperion-render --test rosemary -- --ignored --nocapture. The additional lip camera used the same seed and recipe. I inspected each PNG at full resolution.

## Decussate needle sprays

On the original study the positive rosette cap bypassed composite geometry. The rendered element had 572 vertices, one fascicle. Changing only that cap to zero produced 24,036 vertices before the pairing correction. The woody recipe now uses a zero cap. A separate small-blade test reproduced the actual composite defect on 0c04223fe with `paired 31 spiral 31`. Full opposite share now spaces paired nodes about 6 mm apart, alternating across X and Z, with adaxial faces turned toward the shoot tip. The first pair crosses X at the bud seat. Scale and fan weights recede as pairing rises. No new wire or species test is involved.

The first composite views still showed tip bunching. The span test on 8b1316732 measured `bare gap 23.14793621728839 mm` for six sprays on a bearing four spray lengths long. Linear placement along the available wood now passes the gap check. It preserves each spray’s original bearing and the older single-leaf path. The spray tests cover both rosette settings, first-pair alignment, face normals, count transitions and span coverage.

Review round three retained the field fix. S2 exposed 5,088 indices instead of 4,656 just below full pairing in a real rosemary blade. The extra copy passed triangle validation in that case, but its scale was below float resolution. The spray now applies the same cutoff as axillary flush. The test validates both free and appressed sprays.

On 514f17faa the appressed shoot flipped direction at full pairing (S3), and a flattened fan reassigned surviving blades at 1/17 pairing. Applying appression before turning the blades and keeping their original fan slots fixed both jumps. The tests compare vertices across every blade count change. Neither correction changes the pictured full-pair study, whose appression and fan weights are zero.

## Composition

On 41fd2c9af the new axil test failed at 35% basal shedding with a 17% foliage prefix. A detail-only skip ran before the axil capture. The fix keeps permanent basal rejection first and postpones the detail skip until after bud capture. Seasonal leaf fall still permits out-of-season buds as specified in #291. Tests match every collapsed flower to a retained station and compare packed flower transforms across prefixes at three shedding values.

The non-carried station path builds the fascicle frame from the tucked primary. The synthetic test compares plan, count and placed blades with shedding and flush enabled. The carried path uses the same undivided reference element during coverage and placement. The owner audit found zero bare ends tapered across three seasonal retention levels with fascicles enabled.

Round one of review found a single issue across the three lenses. On 3ba6ce5a0 field-only growth skipped coverage even when the field read axillary flowers. This changed 156 flower cells on the 32³ grid. Sharing the predicate with placement brought the difference to zero. The 16 focused checks included the non-axillary skip and all three rosemary tests.

## Verification

- The matte pass changed only the study JSON and its evidence. All ten tests selected by `cargo test --profile ci -p telperion-core --lib -- rosemary decussate_tests` passed on the new recipe, as did the RTX gallery. I inspected the 12 native captures and the new Studio screenshot. The operator skipped another code review for this fixture-only change. The engine and shaders retain the round-four SHIP on b44229d82.
- On the reviewed integration, both guards passed, as did 8 catalogue identity tests, 143 focused core tests plus the three new continuity checks and 190 core tests without default features. All ten study and spray tests passed on the final recipe.
- npm test passed 675 tests including 12 native/Wasm structure comparisons, legacy hydration and Studio MCP search and natural flowering. Typecheck, npm run build and artifact budgets passed. telperion.wasm measured 1,317,646 bytes and three.js 15,973.
- The [seed 42 Wasm probe](../fused-tubular-and-bilateral-corolla/wasm.mjs) matched all 12 [e33c4a721 digests](../botanical-axillary-flowering/RESULT.md). It hashes the returned typed arrays for surface, foliage, structure and organs. The seven zero-valued fields intentionally change catalogue serialization.

The host chose focused checks and hosted CI for the draft, deferring the full local gate. A merge-tree check against ec54504ee produced no conflicts.
