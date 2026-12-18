# Upright rosemary, age seven

The [study](../../../crates/telperion-core/tests/rosemary.json) overlays European beech. It keeps the existing evergreen retention and changes no shipped recipe. The first study grew to 0.999 m with a narrow crown and sparse needles. Wider lateral insertion (0.71 radians) reached 0.94 m across but hooked the leaders. The selected 0.39 radians and moderate basal lean (0.52 with stool spread 0.24) leave the centre upright and allow arching lower branches. Near the tips, the rolled 26 × 6.6 mm blades open from cupped pairs. Axillary flush is 0.98.

## What the tests measured

At seed 1 the same growth cycle produced these weighted bearing lengths in metres. Each chord contributes its length times its weight, before fitting or basal shedding. Old and thick stems retain twigs.

| Stem share | Direct | Lateral |
|---|---:|---:|
| 0 | 0 | 218.546721 |
| 0.000000001 | 0.000000055 | 218.546720 |
| 0.5 | 27.620284 | 57.666458 |
| 1 | 55.240568 | 47.425597 |

Above 35 cm, 0.564 of 52.175 m of direct wood (1.08%) was at or below the 9.5 mm fit threshold. Including short spans, 1.736 m (3.33%) had no seat. The highest chord carried foliage to its end. The packer keeps the length threshold. Discrete placement and changing cohort counts do not imply continuously varying integer counts.

At orthotropy 0, 0.5 and 1 the share of terminal lateral length rising at least 75 degrees was 13.9%, 33.3% and 48.9%. The splay sweep checks both spiral and paired mature blades at 75–85 degrees and terminal blades at 25–35 degrees at full strength. At tip sharpness 0.02, 0.11 and just below 0.2, the rolled blade has finite nonzero face normals, opposite winding on shared edges and the expected open margin. The blade closes at a single tip.

At full orthotropy the first conversion attached mature laterals to the end of each parent shoot. On seed 1 the worst downward skeletal edge measured 147.46 mm even with the corrected launch direction. Sliding each socket to the actual bud brought that to 0.23 mm. For both seeds the remaining offsets are smaller than the local wood radius. This check excludes the internal attachments of fine twigs.

## Direct photo comparison

I compared both halves of each 1024² pair and the live 1280 × 900 Studio still with Daniel's rosemary and all three Tuscan photos under rosemary-leap-wip/raw. Left is Hero and right is streamed Forest with full detail submitted, five settling draws, one promotion and no frame error. RTX 3080, identical cameras within each pair.

| View | Observations |
|---|---|
| [Whole 1](whole-1.jpg) | 1.041 m, 4,996 foliage instances. Pale vertical wands with a broader left shoulder. More open at the base than Daniel’s shrub. |
| [Whole 7](whole-7.jpg) | 1.129 m, 4,945 instances. Tighter and more upright than seed 1. Both plants are narrower than Daniel’s full mound. |
| [Collar](collar-1.jpg) | Longitudinal bark strips, three basal feet on seed 1 and four on seed 7. Ground clips the near wood differently in Forest. The trunks now leave one compact crown. |
| [Sprig](sprig-1.jpg) | The paired green blades and bright silver backs now wrap the stem. The tips look blunter than the first trial, but the edges still show facets at this distance. |
| [Flower](flower-1.jpg) and [lip](lip-1.jpg) | Pale blue clusters sit among the paired blades. The central lip is clear against the silver undersides. Tuscan 1 and 3 show softer, more varied clusters. Tuscan 2 has a denser mass of flowering shoots. |
| [Studio](studio.jpg) | A brighter silver crown than the native views. The compact crown below the foliage remains more exposed than in the photographs. |

The session browser returned no adapter. Playwright’s headless Chromium shell with Vulkan and ANGLE reported NVIDIA Ampere. The Studio recipe used /tree/european-beech with age 7, seed 1 and the study values as slash paths. Hide the panel and zoom out one step. No console errors, failed requests or exceptions. For the native gallery compile the ignored rosemary integration test first, then run its binary from crates/telperion-render with ROSEMARY_DIR set to an absolute output directory. Enter the heavy queue before locking the GPU.

## Cost and verification

Locked RTX 3080 ABBA, Norway spruce at age 40, seed 1. Each cell is the upper median of 120 frames after 40 warmups with readback at 1024². The same [test](wand_timing.rs) compiled against c87204c2a and the candidate in separate target directories. Each block ran inside the queue under the GPU lock. The first block overlapped local builds and showed +3.8% Forest with 6.5% variation between base runs. Four more blocks ran together under one lock. All five blocks are included below.

| ms | Base | Candidate | Candidate | Base |
|---|---:|---:|---:|---:|
| Hero | 2.0004 | 1.9770 | 1.9211 | 2.0710 |
| Hero | 1.9354 | 1.7520 | 1.7704 | 1.7294 |
| Hero | 1.7766 | 1.7648 | 1.7113 | 1.8586 |
| Hero | 1.7737 | 1.7452 | 1.8044 | 1.7460 |
| Hero | 1.8026 | 1.7663 | 1.8538 | 1.8040 |
| Forest | 2.1682 | 2.2375 | 2.1228 | 2.0312 |
| Forest | 2.0182 | 1.9892 | 2.0020 | 1.9901 |
| Forest | 2.0158 | 1.9956 | 2.0064 | 2.0154 |
| Forest | 1.9889 | 1.9884 | 2.0279 | 1.9468 |
| Forest | 2.2431 | 2.0048 | 2.0760 | 2.0399 |

Across ten runs per build the medians were Hero 1.8033 to 1.7683 ms (-1.94%) and Forest 2.0170 to 2.0056 ms (-0.57%). The spread of the samples limits precision. This measures one default preset. The seed-42 [array comparison](identity.mjs) covers ordinary and all 11 named presets. After npm run build it matched all 12 [baseline hashes](baseline.sha256) for surface, structure and foliage. Four catalogue text digests changed for the added zero fields and wider tip range. The retired space_hash example is absent.

A 5 mm detail floor removed bearing node 1454 from path 284 after separating skeletal curvature from the twig pins. The regression reproduced that failure and now checks every direct bearer against its full path, with the same run count in the untracked draw. The detail filter now retains supporting wood and its ancestors. This affects reduced detail only. The studies and timings use full detail.

53 focused core tests plus three wood attachment tests, eight catalogue identity checks, two reference checks and 75 Studio and library tests passed. Both guards passed after classifying curvature, fractional and outline calculations. Package budgets passed at 1,333,322 bytes for telperion.wasm and 15,973 for three.js. The host reserved the full local gate for landing and independent visual review for the draft after hosted CI.

Hosted run 50396399582 exposed two stale test lists. The sweep now requires the three new rows to remain fixed across all shipped presets. The frozen benchmark asserts both new canopy defaults and the form default are zero. Both exact tests passed in isolation without changing a frozen recipe.

## Flower macro diagnosis at b9036e529

Independent visual QA flagged missing stems behind the central flower. The 1024² Hero still reproduced byte for byte in the gallery sequence and on a new renderer. All six draws of each flower view gave the same counts. The two renderer implementations use different wood allocations. Forest kept the stems visible. The renderer sources match c87204c2a. At the same eye, target, 38° field of view and 0.5 mm near plane, master’s earlier specimen surfaced 398,700 vertices and 797,352 triangles on both CPU and GPU at scale 1 without overrun.

| Hero, frame 6 | Scale | Overrun | Vertices | Tube triangles | Ribbon triangles | Tube index demand at scale 1 | Tube index budget |
|---|---:|---:|---:|---:|---:|---:|---:|
| Whole 1 | 1 | 0 | 95,155 | 142,224 | 17,972 | 426,672 | 533,340 |
| Collar 1 | 1 | 0 | 297,730 | 594,300 | 136 | 1,782,900 | 2,228,625 |
| Sprig 1 | 1 | 0 | 96,152 | 192,192 | 0 | 576,576 | 2,228,625 |
| Flower 1, reused and fresh | 8 | 3 | 1,176,029 | 2,352,054 | 0 | 17,733,420 | 10,485,760 |
| Lip 1 | 2 | 0 | 1,719,440 | 3,438,828 | 0 | 10,697,148 | 10,485,760 |
| Whole 7 | 1 | 0 | 85,773 | 123,336 | 18,164 | 370,008 | 462,510 |

At the flower camera, CPU tessellation produced finite positions and normals with valid indices, 2,955,616 vertices, 5,911,140 tube and 4 ribbon triangles. GPU demand agreed on vertices and indices. The long cane clusters pass the sphere test but include stretches behind the eye. The perspective calculation clamps their depth to the near plane, making those stretches unusually expensive. Even at scale 8 the first surviving cluster (index 1) used 7,056,162 indices with no vertices in the frustum. Cluster 2 needed another 8,287,128. The cumulative count already exceeded the ten tube indices per pixel that Budget::for_pixels permits. In curve.wgsl, choose_coarse sets bit 1 when no scale fits, then rings sets bit 2 and skips cluster 2 and all later clusters. The surviving GPU count exactly matches cluster 1. Feedback cannot grow beyond this ceiling.

A diagnostic with the eye still 67 mm from the flower and the near plane at 13.4 mm drew 1,467,328 vertices, 2,934,564 tube and 4 ribbon triangles on CPU and GPU. Hero reported scale 1, overrun 0. At (495,695), (437,640) and (591,292) every RGB channel was within two levels of Forest. This camera result leaves the general Hero budget limitation at very small near planes open.

## Recapture after visual review

The host approved setting the study camera’s near plane to the smaller of 20% of the eye-to-target distance and 100 mm. The camera positions, targets and field of view stay fixed. The new settled Hero assertions failed on the original flower view with overrun 3. With the scaled near plane the RTX 3080 gallery passed on both seeds. These are the final frame reports at 1024².

| Hero | Near mm | Scale | Overrun | Vertices | Tube triangles | Ribbon triangles | Tube indices requested / budget |
|---|---:|---:|---:|---:|---:|---:|---:|
| Whole 1 | 100 | 1 | 0 | 95,155 | 142,224 | 17,972 | 426,672 / 533,340 |
| Collar 1 | 52 | 1 | 0 | 297,730 | 594,300 | 136 | 1,782,900 / 2,228,625 |
| Sprig 1 | 24 | 1 | 0 | 96,104 | 192,096 | 0 | 576,288 / 2,228,625 |
| Flower 1 | 13.4 | 1 | 0 | 1,467,328 | 2,934,564 | 4 | 8,803,692 / 10,485,760 |
| Lip 1 | 4.4 | 1 | 0 | 1,744,100 | 3,488,148 | 0 | 10,464,444 / 10,485,760 |
| Whole 7 | 100 | 1 | 0 | 85,773 | 123,336 | 18,164 | 370,008 / 462,510 |

In the refreshed [flower pair](flower-1.jpg), both engines show the brown central stem, green fork, upper twig and right background twigs. The three sampled Hero pixels were (173,161,142), (5,11,3) and (110,124,69), against (173,161,143), (7,13,4) and (111,125,70) in Forest. All six pairs and Studio were compared again with the four photographs. The narrower crown and more visible base remain. No production camera, renderer or growth code changed in this correction.
