# Two Trees of Valinor

13 Dec 2026 · [spec and literary sources](../../specs/two-trees-tolkien-redesign.md) · [inspected gallery](gallery.jpg)

## R1 and R2 — growth and light

RTX 3080, Vulkan, NVIDIA 620.85.02, 4 samples. Seed 1, mature preset ages, same annual pipeline. Single ci observations include growth and mesh construction. Organ counts include supporting stems.

| Tree | Age | Highest point | Leaves | Organ instances | Build |
| --- | ---: | ---: | ---: | ---: | ---: |
| Telperion | 82 | 39.15 m | 147,020 | 27,019 | 998 ms |
| Laurelin | 80 | 32.82 m | 178,461 | 31,820 | 1,157 ms |

The baseline at ae0ec1115 has two matching crowns. In the new silver hero the pale trunk divides into rising limbs, with open space underneath. The close view resolves a dark blade beside its silver reverse and open white five-petal cups. The gold hero has lower arches and pendant sprays. The detail shows flared yellow horns, translucent young leaves and reflective gold edges. Individual edges and petals need the close camera. Bright white tips can clip at peak. At 7 s the two light pools meet beneath the crowns. At 0 and 14 s the weaker crown recedes, especially the silver silhouette at gold peak.

Reproduce with `cargo run --profile ci -p telperion-render --example two_trees -- .flow/evidence/two-trees-tolkien-redesign/raw` after creating the directory. For the baseline use the old headless example with `--preset telperion --beside laurelin --seed 1 --time 7 --size 2560x1440` and the same twilight scene as the example. Framing adapts to each pair's size. The local copies in `/tmp/telperion-gallery/two-trees-redesign/` and ignored `raw/` are:

- 2560×1440 — `before.png`, `silver.png`, `mingling.png`, `gold.png`
- 1920×1920 — `telperion.png`, `laurelin.png`
- 2160×1440 — `telperion-detail.png`, `laurelin-detail.png`

## R3 — compatibility

At seed 1, the default headless scene at 512×512 produced byte-identical PNGs against ae0ec1115 for ordinary, Oregon white oak, Norway spruce, European beech, silver birch and date palm. Compared with `cmp` and inspected all twelve images. No natural value file or wood physiology row changed. Reference regeneration produced 449 catalogue entries, revision `fc102f2cf0153069`. The values writer caught redundant defaults. Removed those lines, updated the catalogue identity and walking tests, and remeasured age-80 crown references at the original tolerances.

The first gate exposed a test-only interpolation problem. At the exact end of a morph, evaluating `a + (b - a) * 1` moved one rounded coordinate from 23 to 22. The CPU test now matches WGSL mix, `a * (1 - s) + b * s`. Neither production morphs nor the equality assertion changed.

NVIDIA refused 103 device requests with `Parent device is lost` in the first gate overlapping another checkout. A cold Wasm boundary compilation also crossed 120 s. The driver also refused some individual still requests. The gallery uses a single shared device.

On 0c03b931c, both guards passed before the serialized `NEXTEST_TEST_THREADS=1 telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full`. The failed-set preflight passed 108/109, including the boundary and shader selection checks. The sole failure was `concurrent_request`, which requests eight devices together inside one test. The gate stops before rerunning the rest of the Rust suites when that preflight fails. At 15:28:56 on the previous isolated run the kernel logged `NV_ERR_STATE_IN_USE` during the same failure. See the [base report](../directional-light-phototropism/RESULT.md). No driver reset, test skip, changed time budget or relaxed assertion.

Passed 157 tests without geometry and 335 Node tests, TypeScript, package build and artifact ceilings (941,131 bytes of 1,338,000 for the core Wasm). The binding and Wasm field browser suites passed. The built distribution passed all 24 combinations of original and redesigned presets with seeds 1, 7 and 42. The largest of the six new cases occupied 139 MiB. The refusal and recovery check also passed.

## R4 — Studio and review

[G1 live Studio sheet](studio.jpg). MergeFoundry reported no WebGPU adapter. The standalone headless Chromium 153 `npm run test:render` could not draw the first frame and is inconclusive. The driver refused Vulkan device creation. Headless Firefox 155 with WebGPU enabled and software **page compositing** successfully drew the trees on the RTX 3080 (non-fallback WebGPU adapter, Firefox visible in nvidia-smi). Built and served the production Studio with Vite. Starting at `/?species=laurelin&seed=1`, switched to Telperion, opened “View the Two Trees together”, checked Silver, Mingling and Gold, resized to 390×844 and 375×812, then closed. Inspected each capture. Both crowns fit at 1280×900 and both phone sizes. No page errors. This verifies the redesigned flow, without claiming Chromium orbit timings.

Review found two distinct issues across three lenses. Studio now fills just the three missing defaults in older library entries before validation. Tested an old entry through validation and a share-link round trip. The camera previously fitted only height. It now fits both axes and a regression projects the two outer crown edges on four viewport shapes. No streaming or LOD behavior changed (G2 and G3). Existing async streaming tests ran directly.
