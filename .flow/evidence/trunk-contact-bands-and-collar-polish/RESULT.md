# Base investigation, 17 December 2026

On omarchy at ef5b4b354 the ignored fillets::junctions test in umbellate_crown_release_gallery (ci profile, RTX 3080 asserted) passed and produced 48 PNGs at 1024². Set JUNCTION_DIR to the absolute raw/before path. The test renders both sides of the largest primary bough and whole and distant views. Local paths are in raw/PNG-PATHS.txt.

[Diagnostic sheet](diagnostic.jpg) shows base, socket disabled, and amplified absolute difference across each row. Rows are Laurelin left bare, Madagascar 07 distant and Telperion left bare. [Lower collar](channel.jpg) is the 480 × 436 crop at (120,288) in Telperion. The right column is a diagnostic only. The second run used a disposable copy of the same gallery executable with the embedded socket_contact return expression replaced by a space-padded return of 0.0. Production files are untouched.

| Base vs disabled, RGB 0–255 | Crop at x,y | Mean absolute change | Max |
|---|---|---:|---:|
| Telperion left bare | 120×240 at 300,784 | 8.97 | 32 |
| Laurelin left bare | 160×120 at 500,80 | 3.65 | 36 |
| Madagascar 07 distant | 130×440 at 442,435 | 0 | 0 |

The legends show hard horizontal bars across the grooves and vertical strips ending at ring edges. Disabling contact clears those bars and the abrupt end of the dark channel at Telperion’s lower collar. It also removes wanted crevice shade, so it is unsuitable as a fix. The Madagascar 07 belly shows a dark bulge that does not respond to this ablation. The #266 retained distant PNG shows a narrower crown than the current gallery. The old result records 15,689 runs and the present gallery reports 20,198. No reproduction of a socket-caused band on this distant trunk.

One initial build each measured Telperion 1,769.8 ms (1,430 collars) and Laurelin 1,556.6 ms (686 collars). These samples confirm the workload only.

## Geometry and CPU preparation

Compare the same ci gallery driver at 3ab4ff7c9 (before production edits) and 2f6d68ccf. The subsequent shader revisions do not enter mesh::drawn. Run the ignored collar_preparation test with JUNCTION_DIR set to raw/before or raw/after. Each row gives five builds per version in milliseconds, ABBA ABBA AB order, with four threads per binary on a shared host. The columns show the full spread. The medians are descriptive. Overlapping ranges and concurrent builds limit claims of a repeatable speedup.

| Family | Base ms | Localized ms | Medians |
|---|---|---|---|
| european_beech | 612.413, 546.598, 532.432, 531.662, 545.462 | 514.739, 559.132, 528.076, 517.118, 512.925 | 545.462 → 517.118 (-5.20%) |
| musclewood | 596.816, 603.325, 545.925, 530.091, 552.321 | 542.914, 580.048, 548.368, 531.13, 533.678 | 552.321 → 542.914 (-1.70%) |
| oregon_white_oak | 64.822, 61.852, 61.051, 62.073, 60.428 | 59.339, 65.197, 57.89, 57.226, 57.298 | 61.852 → 57.89 (-6.41%) |
| mediterranean_olive | 2091.953, 1853.53, 1715.33, 1712.623, 1747.144 | 1747.808, 1914.033, 1828.26, 1724.39, 1653.326 | 1747.14 → 1747.81 (+0.04%) |
| madagascar_07 | 4445.148, 4175.34, 4022.143, 4097.808, 4006.265 | 4039.293, 4331.654, 3981.822, 4040.744, 3870.215 | 4097.81 → 4039.29 (-1.43%) |
| african_baobab | 689.97, 699.391, 650.698, 664.746, 643.731 | 659.5, 730.604, 650.289, 644.661, 619.066 | 664.746 → 650.289 (-2.17%) |
| telperion | 2047.276, 1867.604, 1886.679, 1924.583, 1877.167 | 1849.396, 1883.707, 1860.034, 1780.368, 1693.267 | 1886.68 → 1849.4 (-1.98%) |
| laurelin | 2110.073, 1623.128, 1660.692, 1640.531, 1659.909 | 1681.79, 1582.078, 1604.197, 1613.319, 1532.823 | 1659.91 → 1604.2 (-3.36%) |

Every *.fillets pair matched with cmp. The projected span and along coordinate match exhaustive evaluation for the curved and doubled-back fixtures with coincident endpoints, a degenerate chord and large translations. The local query in the test visits 8 of 42 spans. Each search checks all remaining block bounds, even past a run’s return. The native burls::dormant SHA-256 hashes over the complete mesh debug representations match for all 12 presets. Hashing the 12 lines beginning with native gives dd8b63c87981948a7517be7eeb7a3da6a69db4fc88ebc01bd47b6efbafc54d22 on both builds.

## GPU trials

The first version multiplied curvature by the support envelope in each chart. The next skipped the calculation for zero support. Neither cleared the strict median threshold on both workloads. The third shares one curvature between charts, keeping their individual radius scaling. Measurements are milliseconds from the ignored vascular_timing test on Vulkan, NVIDIA 620.85.02, seed 13 musclewood at 1024². Five run medians per build, ABBA ABBA AB, 120 GPU timestamps per run after warmup. Hero includes surfacing. Forest measures the vegetation pass for eight placements. Changes inside the run spread establish no measurable speedup.

| Trial and workload | Base | Candidate | Medians |
|---|---|---|---|
| First Hero | 7.8077, 7.8129, 7.8188, 7.863, 8.0205 | 7.8318, 7.8154, 7.8605, 7.8638, 7.8582 | 7.8188 → 7.8582 (+0.50%) |
| First Forest | 15.37024, 15.686656, 15.36512, 15.404032, 15.698944 | 15.876096, 15.369216, 15.363072, 15.382528, 15.881216 | 15.404 → 15.3825 (-0.14%) |
| Early return Hero | 7.7591, 7.8308, 7.819, 7.8205, 7.8175 | 7.8034, 7.967, 7.8141, 7.81, 7.8162 | 7.819 → 7.8141 (-0.06%) |
| Early return Forest | 15.277056, 15.280128, 15.305728, 15.434752, 15.4368 | 15.286272, 15.768576, 15.356928, 15.3856, 15.39072 | 15.3057 → 15.3856 (+0.52%) |
| Shared Hero | 7.7865, 7.8113, 7.8106, 7.8328, 7.8707 | 7.7256, 7.7816, 7.7811, 7.9974, 8.3571 | 7.8113 → 7.7816 (-0.38%) |
| Shared Forest | 15.58528, 15.37024, 15.371264, 15.56992, 15.849472 | 15.222784, 15.214592, 15.331328, 15.337472, 15.705088 | 15.5699 → 15.3313 (-1.53%) |

## Final visual checks on d1d97b755

The [bare](bare.jpg), [clay](clay.jpg) and [whole](whole.jpg) sheets pair base then candidate for each angle. Rows are Telperion, Laurelin, musclewood, Oregon white oak, Madagascar 07, African 01, European beech and Mediterranean olive. Whole shows foliage then distant bare. The [catalogue](catalogue.jpg) pairs all 12 shipped presets in alphabetical ID order. The local raw/PNG-PATHS.txt contains 120 absolute PNG paths. The same junctions and burls::dormant tests produced both sides.

The rectangular strips across the legends and beech are gone. The vertical dark stripe below Telperion’s lower junction now eases into the curved grain. A light boundary on Laurelin's right arm remains with contact disabled. The olive, African 01 and beech retain cast shadows and foreground occlusions. The circular cuts in the beech foreground occur in both camera sets. The distant Madagascar trunk crop is byte-identical in RGB. All 16 clay PNG pairs are byte-identical. The [catalogue](catalogue.jpg) shows no apparent shape or crown changes.

On the crops above, the final mean differences from the disabled control are 0.768, 0 and 0 respectively. Across each full left bare view the maximum channel differences from that control are 28 on Telperion, 29 on Laurelin and 47 on oak. Inspection of those difference images shows contact concentrated at the forks. The unchanged oak socket_cavity test passed under sky (4,367,855 → 4,361,891) and sun (7,895,515 → 7,883,665) with relief disabled. Contact on unsupported wood is zero by design. Supported sockets retain shade, with less total darkening than the base crop.

The 12 exported Wasm geometry hashes match the [base record](../cambial-burls-and-compression-wrinkles/RESULT.md) using its length-prefixed buffer and chunk protocol. The eight fillet files have matching sorted SHA-256 manifests (directory prefix stripped), digest 7c096d72ea44ec502e190cb1bd9a413927de5de043598a11c7b5115c37847bb9. All eight focused fillet tests, three GPU table tests including the 176-byte row, both generation limit checks and both shader compile-size checks passed.

## Live verification

The cockpit returned no hardware WebGPU adapter for either page. On the same Vite server the headless Vulkan landscape harness passed with zero errors, a nonblank result, 4.33 s to first tree, 256 mature trees in 22.80 s, 23 growth uploads and 11 motion uploads. The camera tour ran 21.52 s with 16.7/16.8/166.6 ms median/p95/maximum and 123 skipped frames of 1,210. Settled memory was 790.88 MB.

Studio's default Chromium channel could not obtain hardware. With RENDER_HEADLESS=1 and CHROMIUM_EXECUTABLE set to the Playwright Chromium 1243 headless shell, test:render passed all 12 presets, age, three views and two orbits with 601 frames each (oak and spruce wall p95 16.7 and 16.8 ms). Spruce's separate still timing was contended. The optional clockless orbit skipped on software. GPU qualification uses the native paired timestamps above. The full workspace gate is separate.
