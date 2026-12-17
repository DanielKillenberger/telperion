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

### Same search comparison on the revised branch relief

Use the same gallery driver and vascular.rs in an independent checkout at ef5b4b354 with the original exhaustive scan. Compare to indexed preparation on the revised geometry. This second series overlapped builds and captures. The large spread especially on the first build precludes attributing the full observed difference to projection.

| Family | Exhaustive ms | Localized ms | Medians |
|---|---|---|---|
| european_beech | 796.175, 530.975, 524.154, 625.413, 609.537 | 585.354, 860.139, 515.925, 510.939, 577.557 | 609.537 → 577.557 (-5.25%) |
| musclewood | 843.388, 523.917, 538.658, 697.88, 616.831 | 654.963, 801.498, 529.768, 521.673, 579.091 | 616.831 → 579.091 (-6.12%) |
| oregon_white_oak | 98.826, 57.988, 59.526, 74.461, 74.102 | 80.641, 78.401, 57.115, 59.229, 57.084 | 74.102 → 59.229 (-20.07%) |
| mediterranean_olive | 2380.457, 1787.533, 1745.586, 2172.527, 2114.995 | 2431.09, 1904.298, 1754.608, 1723.678, 1825.75 | 2114.99 → 1825.75 (-13.68%) |
| madagascar_07 | 4931.14, 4073.307, 4371.743, 4750.367, 4358.147 | 4665.866, 4401.123, 4022.209, 4259.956, 4239.022 | 4371.74 → 4259.96 (-2.56%) |
| african_baobab | 1215.765, 666.922, 654.949, 765.816, 716.701 | 692.056, 706.394, 641.449, 711.238, 711.303 | 716.701 → 706.394 (-1.44%) |
| telperion | 3376.85, 1813.036, 1880.446, 2212.586, 2043.325 | 1960.874, 1812.011, 1723.437, 1823.948, 1909.178 | 2043.33 → 1823.95 (-10.74%) |
| laurelin | 2157.449, 1599.847, 1614.762, 1841.345, 1780.246 | 2190.548, 1564.385, 1539.012, 1896.951, 1582.86 | 1780.25 → 1582.86 (-11.09%) |

All eight serialized fillet files matched using cmp in each comparison. The sorted SHA-256 manifest digest on revised geometry is 9c4d2355bccc4c453e1d3faef9f8e6100a4a8e062589a9d6bd55b4c6b397b295. The projected span and along coordinate match exhaustive evaluation for the curved and doubled-back fixtures with coincident endpoints, a degenerate chord and large translations. The local query in the test visits 8 of 42 spans. Each search checks all remaining block bounds, even past a run’s return.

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
| Final Hero | 7.8019, 7.809, 7.8098, 7.809, 7.8085 | 7.7271, 7.7757, 7.7757, 7.7722, 7.774 | 7.809 → 7.774 (-0.45%) |
| Final Forest | 15.373312, 15.347712, 15.377408, 15.44704, 15.465472 | 15.264768, 15.266816, 15.234048, 15.279104, 15.328256 | 15.3774 → 15.2668 (-0.72%) |

## Review and contact controls

The first review identified a straight strip under the Telperion collar. Gating curvature eliminated the trunk grid but left a vertical patch inside chart support. Changing the curvature direction and saturation failed. The host approved removing normal derivatives from contact.

[Lower collar](lower.jpg) pairs the reviewed and revised builds. Each is followed by its own absolute difference from contact disabled, amplified eight times. Crops are 260 × 250 at (260,615) on the left and (408,615) on the right. [Fork controls](forks.jpg) show final, difference ×5 and revised geometry with socket_contact returning zero. Rows are Telperion left and right, Laurelin left and right, then musclewood left.

A −2 to −0.25 radius transition removed the straight strip but failed oak sky with a luminance drop below 0.001%. Widening to −5 through −1 gave only 0.048%. At −7 through −2.5 it passed sky and sun but shaded a wide arc around large boughs. A narrow branch can travel several child radii through its bearer before emerging.

[Oak controls](oak.jpg) show base, base difference ×5, revised, revised difference ×5 and contact disabled. Rows one and two reproduce the socket_cavity camera under sky and sun. The last two show both sides of an unfilleted 22.2 mm radius branch on a 125.5 mm bearer, Oregon white oak seed 7, first point 1067. The dark crease at the actual intersection remains in the disabled view. The large rectangular bands on the convex wall disappear. An uncharted branch gets no additional socket term. Geometric shadows remain active.

| Central 256² weighted sum | Cavity off | Strength 0.8 | Drop |
|---|---:|---:|---:|
| Base sky | 4358944 | 4320114 | 0.891% |
| Base sun | 7884834 | 7815988 | 0.873% |
| Revised sky | 4367556 | 4360751 | 0.156% |
| Revised sun | 7895119 | 7881118 | 0.177% |

Both exceed the unchanged 0.1% requirement. The original sum included vertical trunk strips and horizontal bands visible in the base difference column. The new term darkens the neck, reducing overall darkening across the crop. To allow small laterals to emerge, shift the transition by four times the excess bearer radius above 1.65 child radii. The shift is zero on comparable branches. It changes the transition continuously and stays inside the existing support envelope. No additional packed bits or normal perturbation.

## Geometry and gallery controls

The seven focused vascular tests pass. The 14 cm bearer fixture failed before the change with amplitude 3.43 and a narrow ridge. The revised site stores a fraction 0.04 + 0.96 × smoothstep(0.11, 0.37, r) of the demand before shared normalization, with r the bearing branch radius in metres at the outlet. Its concentration eases from 20 to the full 40 − 18 × share. Trunks keep the original response. The same site fields drive the CPU and both shaders. Inherited wall samples and the handoff still use the existing Hermite blend.

[Background branch](branch.jpg) pairs the 441 × 563 crop at (532,461) from Telperion left bare at native resolution. The narrow raised ribbon on the lower bend has become a broader swelling. The heavy bough remains strongly modeled. The [bare](bare.jpg), [clay](clay.jpg) and [whole](whole.jpg) sheets pair base then candidate for each angle. Rows are Telperion, Laurelin, musclewood, Oregon white oak, Madagascar 07, African 01, European beech and Mediterranean olive. Whole shows foliage then distant bare. [Catalogue](catalogue.jpg) pairs all 12 shipped presets in alphabetical ID order. The local raw/PNG-PATHS.txt lists 120 absolute PNG paths. The same junctions and burls::dormant tests produced both sides.

The Wasm comparison uses the [base record](../cambial-burls-and-compression-wrinkles/RESULT.md) and its SHA-256 protocol over length-prefixed buffers 0–34 and all surface chunks. Only the two fluted catalogue presets change.

| Revised specimen | Wasm SHA-256 |
|---|---|
| Telperion | 973451821e7c1565d904aa91c85a5d3252c6f5f6cda44428ea834cc76aa07ebf |
| Laurelin | 6c107ddfda30f9040043e7c100571dc4a3efa1e1986de4e847130154ec434a80 |

## Local gate

The full workspace gate on d1d97b755 before the later contact and relief revisions ran 1,293 tests in 589 s with 1,286 passes, 7 failures and 57 skips. All 180 no-default-feature tests passed. The seven failures are also present in the [preceding work](../cambial-burls-and-compression-wrinkles/RESULT.md) and the same source tree's retained gate log. No thresholds or existing assertions changed. The local GPU gate remains red.

| Existing failure | Full local run |
|---|---|
| Grazing oak | Mean 2.96401, p95 12.75 against 12 |
| Fallen log | 0 left, 350 right |
| Close foliage | 62,438 vs 64k |
| Mid-tree draw count | 15 vs 14 |
| Lower lobe | 0.82 |
| Oak prefix | 0.06320 / 0.04406 |
| Thinning | 0.0512 vs 0.0395 |

The grazing mean and prefix coverage move slightly across builds. Their failures precede this work. Resolving those unrelated thresholds, workloads or product behavior is outside the approved scope.

On revised sources both generation guards, both compile-size checks, eight fillet tests, eleven shader tests and the async_streaming motion test passed. The prior three GPU table checks include the unchanged 176 B row. Complete native mesh debug hashes also match all ten unfluted presets. The new native SHA-256 values are deafbaac0b6626809a3f488bc702a90c7e682458016840cec142eb917802eb52 for Telperion and e72c301c29cefbf73a708306be59ea05a62d12a131c62ffba4789d9ed60ff6b2 for Laurelin.

The formerly isolated dark strip has disappeared on both sides of the lower collar. Vertical fluting continues into the pale fork. The lighter right arm on Laurelin also shows with contact disabled. Foreground cuts on beech and cast shadows on African 01 and olive are present on both builds. The Madagascar 07 distant trunk crop has zero RGB delta. The ten unfluted clay pairs are byte-identical across five gallery families. The six clay pairs on the fluted trees change. The whole views show no obvious crown changes.

The incremental gate on 4f1fc85e5 reran the seven failures first and stopped its Rust pool there, marking rust-tune, rust-wasm, rust-render and rust-core incomplete. Oak grazing was 2.96522 mean and 12.75 p95 and the prefix coverage was 0.06320 / 0.04407. The other five values were unchanged. Package and budget checks, 180 core tests without geometry and 651 Node tests in 58 files passed.

## Live verification on the revised build

The cockpit returned no hardware WebGPU adapter for either page. The local headless Vulkan fallback using the installed Playwright Chromium 1243 headless shell passed both npm run test:landscape and npm run test:render on Vite port 5813. The forest reported zero errors and a nonblank result. First tree arrived in 4.33 s, all 256 matured in 21.33 s, with 24 growth uploads and 10 motion uploads. The 21.55 s tour recorded 16.7 / 16.8 / 83.3 ms median, p95 and maximum, skipping 101 of 1,190 frames. Settled memory was 738.4 MB.

Studio passed all 12 presets, age and three views, and two orbit sessions of 601 frames with wall p95 16.7 ms each. The separate oak still timing reported contention. The optional clockless orbit skipped on a software-only adapter. Native paired timestamps above are the GPU performance proof.

Main Claude Fable 5.2 resolved both review themes on 4f1fc85e5 and returned SHIP. The final notes clarify the strand weights and remove comments about obsolete curvature shading. Independent visual QA remains open.
