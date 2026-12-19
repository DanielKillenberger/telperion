# Integration checks

Worker files matched the eleven named commit blobs byte for byte. All 12 ages and all wood rows match 59361fe05 in both the source tables and the regenerated TypeScript catalogue. Ordinary was unchanged. No rosemary.values exists on either branch. Both Rosemary JSON studies are unchanged.

| Preset | Source |
| --- | --- |
| norway-spruce | 1b694a3a9 |
| scots-pine | afe7e6cab |
| oregon-white-oak | 64a63076b |
| silver-birch | 313dd1de7 |
| weeping-willow | 077b32a72 |
| japanese-maple | eadf1a3f2 |
| european-beech | 2fd461595 |
| yoshino-cherry | 755ab7841 |
| date-palm | 4f348f16a |
| telperion | f5a202070 |
| laurelin | a0ec17d58 |

## Cost

Seed 101 at full detail. Three alternating four-thread CI-profile runs per specimen per build, following the [original protocol](../unified-branch-and-twig-shoot-development-law/RESULT.md). Pairs show 59361fe05 → final generator. Wall is median CPU grow plus mesh time. VmHWM is maximum process peak RSS. The 1.05× bound applies with unchanged inputs. The second comparison includes intentional changes in geometry. Spruce grows a denser crown and oak more wood, with comparable time per curve point. Rosemary uses an unchanged study overlay and inherits the base family.

### Generator with unchanged presets

| Tree | Wall µs | × | VmHWM KiB |
|---|---:|---:|---:|
|Oak 80|503803→488586|0.970|130432→132936|
|Spruce 40|224723→191519|0.852|68596→51144|
|Pine 76|618582→566350|0.916|97028→59632|
|Beech 80|1363327→947304|0.695|346440→176892|
|Birch 60|343022→309600|0.903|107548→89252|
|Rosemary 7|26455→23970|0.906|11740→10512|

### Integrated retunes

| Tree | Wall µs | × | VmHWM KiB | Points | Wood triangles | Instances | ns/point |
|---|---:|---:|---:|---:|---:|---:|---:|
|Oak 80|503803→515565|1.023|130432→148900|191169→209381|3682976→4755334|146584→130837|2635→2462|
|Spruce 40|224723→421236|1.874|68596→119332|105215→191205|1737458→2902952|29899→63414|2136→2203|
|Pine 76|618582→498324|0.806|97028→56496|139994→60496|1884616→1136408|34700→19502|4419→8237|
|Beech 80|1363327→281832|0.207|346440→75732|549833→118506|10423246→2278688|190869→62318|2480→2378|
|Birch 60|343022→326607|0.952|107548→83604|170374→126736|3073914→2194814|61179→71983|2013→2577|
|Rosemary 7|26455→20671|0.781|11740→10128|9082→5228|122886→75144|4978→4755|2913→3954|

## Initial preflight

127 passed, 17 failed, 2 measurement helpers ignored. The three catalogue digests also changed. The geometry checks below require investigation before updating any pins.

- Japanese maple age 25, fork 2780 starts below 75% of parent radius.
- Norway spruce at 50 m, forest 0.35 px mode, L0 green coverage 1.941 px versus 2.531 px at L3 (76.7%, required 80%). The age-eight leaf-years walk also moved from 57 to 46 instances between 1.0 and 1.05.
- Date palm seed 42 retained a 38.183 m stem at age 200 but no positive leaf area at age 250 in the annual arena.
- The nested seat check failed after spruce. Its stride assumes one simple blade, while the next catalogue entry, Scots pine, now carries paired leaflets. A measured exposed gap has not been established.

## Targeted follow-up

After the projected-width change, the new compound seat test measures 0.00000 mm at all 22 preset/floor pairs. The maple fork started at 1.514 mm off a 2.073 mm bearer because secondary bud amplitude reduced its socket too. Keeping the fork socket on at least three quarters of its bearer fixes the full-catalogue taper test. Including the side projection in diagonal L0 planes raised spruce forest coverage to 2.100 / 2.531 px. Easing the internode spacing response changed the spruce 1.0–1.05 leaf-years counts to 57 → 59. The palm stopped extending at 238 years when potential extension fell to 9.863 mm, despite positive net assimilation. Allowing the rosette to renew on its current bearer while it covers costs kept 118.02 m² alive at age 250. Thirteen focused tests passed, including the diagnostic trace.

Paired RTX 3080 captures at default age and seed 42 (640 × 768, four samples) retained matching curve-point and foliage-instance counts for Norway spruce, Scots pine, Japanese maple and date palm. Whole-tree silhouettes appeared unchanged. Keeping the shared internode-spacing polynomial out of line on Wasm brought the package to 1,337,644 B and Three.js to 15,973 B.

## Studio integration conflict

Laurelin's approved light depth is 0.88 and Telperion's is 0.98. Both periods remain 28 seconds and the shapes match at 0.32, half a cycle apart. The Studio currently requires identical depth to name peaks and Minglings. Three of nine Studio cycle tests failed because the named checkpoints disappeared. No Studio or light parameters changed during diagnosis.

## Integration changes

The two cycling lights now use equal periods and shapes with opposite phases. Depth affects brightness independently. The unequal-depth test and all four checkpoint seeks passed on the live Vite /two-trees page in headless Playwright Chromium with Vulkan on NVIDIA Ampere. Silver Peak was at 0 seconds, First Mingling at 7, Gold Peak at 14, Second Mingling at 21. Inspected 1280 × 900, 390 × 844 and 375 × 812. The built-in browser had no WebGPU adapter.

Refreshed the catalogue, retire-bit, age-80 crown, crown maturation, umbellate and fluting pins. Controlled walks isolate the prior crown, basal release, twig, and cantilever responses. Pairing and basitony assertions now check adoption as well as dormant controls. Cherry flower tests cover the active per-petal state. Both guards and 31 focused tests including compound seats and basal renewal passed.

## Full gate findings at d53b889c0

The full gate exposed a conflict between canonical writer output and exact worker bytes. European beech alone explicitly sets five default rows that the writer drops (insertionRad, boughUpturn, twigPlagiotropy, twigLightSeek, twigForkProb). No tables have been edited.

Other failures include the oak seed 3 lean of 1.70 m over 9.53 m (17.9%, limit 15%), maple 66,929 full curve points against 56,000 and 1.43 shoot-to-twig base ratio, willow at the coarse floor with a reported 0.7135 mm gap, and pine scale step 0.1 with a 151.34 mm vertex jump. Matched FFI impact peaks were 13.61345° and 8.80044°, a 4.81301° delta against >5°, with −267 mm displacement. The gate also flagged palm fixture assumptions, light response, promotion, side effects of new crown habits, capability and flower pins. These require investigation before shipping.

## Canonicalization and diagnostics

Piniburger R5 reviewed d53b889c005a35cd07a0795fb5386700dd4a28ae and returned SHIP with no findings. Review predates the following changes. The existing writer removed 43 redundant default rows across ten files. Date palm and Ordinary did not change. For all twelve inputs the decoded Debug bytes before and after matched their compiled families and a second write was identical. Rebuilding with TELPERION_WRITE_REFERENCE=1 produced exactly the d53b889c0 TypeScript catalogue (cmp). Wasm 1,336,940 B, Three.js 15,973 B.

The existing N=16 diagnostic measured maximum stem displacement as 18.5% of height in oak, 24.3% in beech, 11.5% in birch, 13.5% in maple and 1.3% in spruce. Birch's mean crown mass offset is 3.1% of width. This measures order-zero tips including the upper crown.

The existing six-species report at age 40 seed 42 shows maple at 66,929 full points, 15,622 coarse points, 246,501 whole-view vertices and 289,608 triangles. Spruce reaches 208,695 / 44,840 points, 665,875 vertices and 674,156 triangles. Birch has 10,890 coarse points. The median shoot-base to minimum twig ratios are 1.43 maple and 1.51 willow. Minimum twig diameters are 2.14 and 4.93 mm respectively.

Willow seed 42 age 12 carries the failing peg on structural edge 120 at 3.698 m height. The 5% direct stem share seats it on a straight chord, while the actual emitted cubic differs by more than its radius. The 0.71352 mm gap persists in a full search. Pine's 151 mm jump involves a proxy past the last indexed fine vertex (6385). The fine vertices alone still move up to 20.17 mm between 0.6 and 0.7.

## Post-review repairs

The 48 focused attachment observations all returned 0.00000 mm, including compound fascicles. The age-12 willow test also passed. On a thin direct stem, the outermost Hermite tangent contribution (4/27 of chord length times transverse direction) can exceed stem radius. Those stems now follow the bearing chord. Pine uses the open blade's projected roll reference to avoid rolling through the axis. Its 0.1-step scale walk now stays inside the unchanged 15 mm bound for every fine vertex.

Tests under crates/telperion-core/tests/shoot_controls preserve the numeric rows from 9a8fd210c separately from live catalogue inputs. Both groups pass the six-species curvature and geometry checks. The old controls retain every original ceiling. The catalogue checks hold the measured point, triangle and vertex counts with about 5% headroom. Other measured differences are oak 33.6° of turn over the test span, beech 68 median lengths per diameter and 11% spurs. All five species retain the 15% bole limit. Above the first major fork, decurrent oak and beech have separate 20% and 25% wandering leader limits. Both groups passed the 16-seed diversity test. The oak atlas resolves five islands at normalized transverse coordinates 0.75–0.78 at both 32 and 64 samples. Use the middle 0.765 on all three backends.

The C++ probe selects the most compliant secondary from midpoint acceleration transverse to its axis, weighted by L/r as in wind/rig.rs. Measured peaks 13.2059° and 8.0638° gave a 5.1421° delta with −177.9 mm vertical displacement and an end bend of 6.1287°. The later oak surface winding check measured 99.87866% outward area versus >99.9%. All 205 inward triangles are at the foot below 10 cm, 0.005096 m² in total. Cherry wood measured 99.96889%. The retuned date-palm hero matches the CPU reference but the close view differs by 138 vertices (51,253 vs 51,391), 252 tube triangles and 16 ribbon triangles. The batched forest draws 17 calls vs a four-bucket limit of 14.

RTX 3080, seed 42, 640 × 768, four samples, at the catalogue ages. Compared d53b889c0 to the chord and roll fixes. Pine matched pixel for pixel. Willow's outline and hanging habit were visually unchanged. Both retained their exact curve point and foliage counts (willow 68,591 and 32,801, pine 74,775 and 25,886). The live oak brush test now targets the outermost twig more than one brush radius from all solver limb chords. The held and released picture and sun-map assertions pass.

### Independent local GPU baseline

Built an unmodified archive of 9a8fd210c under its own target directory. Ran the seven named render integration tests in the CI profile under the RTX lock. The first six failures also occur on this previously green hosted commit. This does not establish that the new inputs preserve the measured values.

| Probe | 9a8fd210c | Integration |
|---|---|---|
| Oak grazing mean / p95 | 3.038469 / 13 | 3.038469 / 13 on fixed control, live p95 21.25 |
| Batched Mid draws | 15 | 17 live, 16 with axillary flush off |
| Lower lobe retained light | 0.82 | 0.82 |
| Backlit white petals | 201, 205, 190 | 201, 205, 190 on fixed control, live 197, 200, 186 |
| First failing oak prefix | 25% ratio 1.322 | 6% ratio 1.515 |
| Ordinary thinned / fine coverage | 0.0513 / 0.0390 | 0.0513 / 0.0390 |
| Close date palm device / CPU | 40,468 / 40,468 | 51,253 / 51,391 |

### Root turn and selector diagnosis

The first trial, a horizontal midpoint with quadratic descent, passed winding but failed Ordinary's steep entry. Rejected. The retained turn uses 80% of the oval's buried depth for lift, advancing 0.6 of that lift horizontally while descending 0.9 vertically before the collar. Measured outward wood area rose to 99.92581% oak and 99.99389% cherry. All 13 root tests and the unmodified winding thresholds in the strict C++ suite pass. The paired age-default seed-42 RTX oak views retained 40,152 curve points and 26,096 instances with no visible silhouette difference. Both guards and the package build passed. Wasm measured 1,337,594 bytes and Three.js 15,973 bytes.

The live palm discrepancy is a genuine metadata loss. A ±0.000001 camera fraction change leaves both counts unchanged. Round-tripping the points alone through GPU packing gives 51,415 CPU vertices. In a per-cluster ablation, withholding the run's living-tip bit from the CPU selector on nonterminal fillet clusters removed 60 vertices / 108 tube triangles / 8 ribbon triangles on cluster 740 (run 343) and 78 / 144 / 8 on cluster 767 (run 348). That exactly accounts for every missing device vertex and triangle. The run link is 0x80000000 but the packed mask words are 16368 and 8190 respectively. The packed word has room for the bit because 32 points make at most 31 spans. The GPU tests this bit during subdivision even before the last cluster. The live comparison uses the same camera and all the original assertions.

Every fillet cluster now retains the tip flag in bit 31 alongside up to 31 span bits. The packing regression checks both independently. At the original 0.15 close pose, device and reference now agree on 51,391 vertices, 101,652 tube triangles and 320 ribbon triangles. The maximum position error was 2.86 µm. The whole-tree view agrees at 32,852 vertices. Neither renderer shaders nor the upload layout changed.

The earlier gate's retry marker points to the six known local failures as well as the repaired tests. Archived the marker under ignored raw evidence before the fresh full run so the failed-set shortcut cannot prevent the complete suite from running. No filters or test exclusions were added.

After the corrected root turn, the full run reported stale mesh hashes in fluting_dormancy_tests.rs and retire_bit_identity.rs. Regenerated with their own hash routines. Nine age-20 mesh digests changed. Eleven zero-fluting catalogue entries changed only in curve, wood and bounds/motion. Every foliage and organ hash and all Date Palm hashes were unchanged. Both tests passed against the new values, as did both guards. No executable change accompanied this refresh.

## Final local verification

The host reported independent round-four visual QA acceptance of all 11 retunes. The unchanged catalogue inputs, canonical tables and generated TypeScript checks are recorded above. This integration also passed both guards, the focused fillet packing and live palm comparisons, C++ smoke, 8 FFI tests and 12 material tests. The package build measured 1,337,594 bytes of Wasm and 15,973 bytes of Three.js. The historical space_hash example is absent. The exhaustive retire_bit_identity pins provide field-level hashes.

The four-thread 8 GiB full gate on 48ea8c152 completed the Rust pool in 1,202 s against 1,560 s, with 1,452 passed, 8 failed and 67 skipped. The two stale hash tests passed after the test-only refresh 5eb4ba505. Core without default features passed 196 tests with four ignored. The full gate returned nonzero. The remaining six failures are exactly the same six as on the pristine 9a8fd210c RTX build. No assertion was removed or threshold changed for them.

| RTX check | 9a8fd210c | Final controls |
|---|---|---|
| Oak mean / p95 | 3.038469 / 13 | 3.034062 / 13 |
| Mid draws | 15 | 15 |
| Lower lobe | 0.82 | 0.82 |
| Backlit petals | 200.5, 204.5, 190.5 | 200.6, 204.5, 190.5 |
| Oak at 25% prefix | 0.07065 / 0.05346 | 0.07064 / 0.05346 |
| Thinning | 0.0513 / 0.0390 | 0.0513 / 0.0390 |

A separate clean archive of 5eb4ba505 with only pipeline/roots.rs replaced by the prior version exactly matched all six original measurements. This isolates the small pixel differences above to the corrected root turn. The final build retains the winding correction. Neither the independent archive nor the no-turn comparison was used to count passes.

Node passed 676 tests in 61 files. The gate reported successful Wasm, tune, Node and package suites.

### Review fixes after 61449dc75

S6 reproduced two straight structural spans in one run. A run now splits at adjacent straight spans irrespective of node kind, and sweep, contact and vascular frames share one lookup that accounts for the buried trunk sample. S7 reproduced a 19.145 mm jump on a splayed pine with flattening 0.5 when appression increased from zero to 0.000001. Smoothly introducing the roll projection over the first tenth of appression keeps both flattened and opposite probes below 0.01 mm and the original walk under 15 mm.

Focused reruns passed 64 core tests including both regressions, all 48 contact observations at zero gap, five organic twig tests, the 12-preset identity check without further hash changes, 197 no-default core tests, 12 material tests, eight FFI tests, C++ smoke, both guards and the unchanged GPU palm comparison. The final npm build and budget check measured 1,333,748 bytes of Wasm and 15,973 bytes of Three.js.
