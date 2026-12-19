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
