# Upright rosemary, age seven

The [study](../../../crates/telperion-core/tests/rosemary.json) overlays European beech. It keeps the existing evergreen retention and changes no shipped recipe. The first study grew to 0.999 m with a narrow crown and sparse needles. Wider lateral insertion (0.71 radians) reached 0.94 m across but hooked the leaders. The selected 0.39 radians and stronger basal lean leave the centre upright and allow arching lower branches. Near the tips, the rolled 26 × 6.6 mm blades open from cupped pairs. Axillary flush is 0.98.

## What the tests measured

At seed 1 the same growth cycle produced these weighted bearing lengths in metres. Each chord contributes its length times its weight, before fitting or basal shedding. Old and thick stems retain twigs.

| Stem share | Direct | Lateral |
|---|---:|---:|
| 0 | 0 | 219.253095 |
| 0.000000001 | 0.000000063 | 219.253094 |
| 0.5 | 31.415493 | 58.331892 |
| 1 | 62.830985 | 35.237454 |

Above 35 cm, 0.699 of 59.009 m of direct wood (1.18%) was at or below the 9.5 mm fit threshold. Including short spans, 1.650 m (2.80%) had no seat. The highest chord carried foliage to its end. The packer keeps the length threshold. Discrete placement and changing cohort counts do not imply continuously varying integer counts.

At orthotropy 0, 0.5 and 1 the share of terminal lateral length rising at least 75 degrees was 13.2%, 34.7% and 51.2%. The splay sweep checks both spiral and paired mature blades at 75–85 degrees and terminal blades at 25–35 degrees at full strength. At tip sharpness 0.02, 0.11 and just below 0.2, the rolled blade has finite nonzero face normals, opposite winding on shared edges and the expected open margin. The blade closes at a single tip.

## Direct photo comparison

I compared both halves of each 1024² pair and the live 1280 × 900 Studio still with Daniel's rosemary and all three Tuscan photos under rosemary-leap-wip/raw. Left is Hero and right is streamed Forest with full detail submitted, five settling draws, one promotion and no frame error. RTX 3080, identical cameras within each pair.

| View | Observations |
|---|---|
| [Whole 1](whole-1.jpg) | 1.039 m, 4,712 foliage instances. Pale vertical wands with a broader left shoulder. More open at the base than Daniel’s shrub. |
| [Whole 7](whole-7.jpg) | 1.090 m, 4,711 instances. Tighter and more upright than seed 1. Both plants are narrower than Daniel’s full mound. |
| [Collar](collar-1.jpg) | Longitudinal bark strips, six basal feet per seed. Ground clips the near wood differently in Forest. Several bare laterals turn sharply upward. |
| [Sprig](sprig-1.jpg) | The paired green blades and bright silver backs now wrap the stem. The tips look blunter than the first trial, but the edges still show facets at this distance. |
| [Flower](flower-1.jpg) and [lip](lip-1.jpg) | Pale blue clusters sit among the paired blades. A foreground blade partly hides a lower lip. Tuscan 1 and 3 show softer, more varied clusters. Tuscan 2 has a denser mass of flowering shoots. |
| [Studio](studio.jpg) | A brighter silver crown than the native views. The arched wood below the foliage remains more exposed than in the photographs. |

The session browser returned no adapter. Playwright’s headless Chromium shell with Vulkan and ANGLE reported NVIDIA Ampere. The Studio recipe used /tree/european-beech with age 7, seed 1 and the study values as slash paths. Hide the panel and zoom out one step. No console errors, failed requests or exceptions. For the native gallery compile the ignored rosemary integration test first, then run its binary from crates/telperion-render with ROSEMARY_DIR set to an absolute output directory. Enter the heavy queue before locking the GPU.

## Cost and verification

Locked RTX 3080 ABBA, Norway spruce at age 40, seed 1. Each cell is the upper median of 120 frames after 40 warmups with readback at 1024². The same [test](wand_timing.rs) compiled against c87204c2a and the candidate in separate target directories. One GPU lock covered the sequence inside the queue. The starting clocks were 270, 1980, 1980 and 1980 MHz.

| ms | Base | Candidate | Candidate | Base |
|---|---:|---:|---:|---:|
| Hero | 1.8827 | 1.8091 | 1.8432 | 1.7999 |
| Forest | 2.0719 | 2.0334 | 2.0265 | 1.9926 |

Candidate averages differed by −0.82% Hero and −0.11% Forest, within the spread between base runs. This measures one default preset. The seed-42 [array comparison](identity.mjs) covers ordinary and all 11 named presets. After npm run build it matched all 12 [baseline hashes](baseline.sha256) for surface, structure and foliage. Four catalogue text digests changed for the added zero fields and wider tip range. The retired space_hash example is absent.

49 focused core tests, eight catalogue identity checks, two reference checks and 75 Studio and library tests passed. Both guards passed after classifying curvature, fractional and outline calculations. Package budgets passed at 1,328,022 bytes for telperion.wasm and 15,973 for three.js. The host reserved the full local gate for landing and independent visual review for the draft after hosted CI.
