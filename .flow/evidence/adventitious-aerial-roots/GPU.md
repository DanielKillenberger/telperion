# Idle RTX timings

NVIDIA GeForce RTX 3080, Vulkan, driver 620.85.02. The exploratory shared-machine run is recorded separately in [RESULT.md](RESULT.md). For each measurement below require three consecutive one-second-separated readings of GPU utilisation ≤10% from nvidia-smi before each executable. Use the same camera, build profile and workload per pair, with the same two-thread heavy wrapper. Numbers are milliseconds of total frame GPU time. The stationary Forest views reuse cached wood (surfacing p50 zero). Report even small positive deltas. Within-run noise precludes attributing the small changes to the generator.

- Hero uses headless on Oregon white oak seed 1 at 1024 square, 8 conditioning + 8 warmup and 120 timed frames. The active age-28 probe 1 measured 3.7164 ms p50 separately.
- Forest uses forest_grove --no-stills, 8 trees at 1920 × 1080 with 16 warm-up and 60 timed frames per view. The default establishing-tiered workload has 1 Hero, 4 mid, 3 far. Report all auxiliary modes from the same executable too.

## Paired run

| Workload | Base A | Branch B | Branch B | Base A | Median A | Median B | Change |
|---|---:|---:|---:|---:|---:|---:|---:|
| Hero | 2.3188 | 2.1629 | 2.1233 | 2.3583 | 2.33855 | 2.14310 | -8.3577% |
| establishing-all-hero | 4.116 | 4.43 | 4.337 | 4.223 | 4.16950 | 4.38350 | +5.1325% |
| establishing-tiered | 2.833 | 2.801 | 2.821 | 2.804 | 2.81850 | 2.81100 | -0.2661% |
| establishing-tiered-wind | 3.152 | 3.148 | 3.149 | 3.151 | 3.15150 | 3.14850 | -0.0952% |
| wide-all-hero | 1.767 | 1.773 | 1.772 | 1.749 | 1.75800 | 1.77250 | +0.8248% |
| wide-tiered | 1.031 | 1.028 | 1.025 | 1.025 | 1.02800 | 1.02650 | -0.1459% |
| wide-all-mid | 1.273 | 1.27 | 1.269 | 1.264 | 1.26850 | 1.26950 | +0.0788% |
| wide-all-far | 0.974 | 0.969 | 0.97 | 0.968 | 0.97100 | 0.96950 | -0.1545% |
| close-hero-oak | 2.858 | 2.835 | 2.847 | 2.829 | 2.84350 | 2.84100 | -0.0879% |
| close-hero-birch | 4.047 | 4.026 | 4.026 | 4.018 | 4.03250 | 4.02600 | -0.1612% |
| close-hero-spruce | 7.305 | 7.252 | 7.257 | 7.263 | 7.28400 | 7.25450 | -0.4050% |

## Extended stationary Forest sample before the foliage change

Two additional blocks (BAAB, ABBA) completed the twelve-run sample below. Runs 9 and 10 slowed down after the utilisation check. Keep both in the ranges and median. Two forced all-Hero views remained positive. Foliage and shadow foliage always use unpinned bearer poses, so the final shaders call the bearer transform directly there and reserve pin evaluation for wood.

| Workload | A median (range) | B median (range) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 4.31650 (4.116–4.347) | 4.39150 (4.212–6.634) | +1.7375% |
| establishing-tiered | 2.83050 (2.804–3.327) | 2.82750 (2.801–4.939) | -0.1060% |
| establishing-tiered-wind | 3.15450 (3.139–4.362) | 3.15100 (3.128–7.866) | -0.1110% |
| wide-all-hero | 1.76700 (1.732–1.817) | 1.77250 (1.746–5.203) | +0.3113% |
| wide-tiered | 1.03250 (1.023–1.223) | 1.02850 (1.024–4.208) | -0.3874% |
| wide-all-mid | 1.27350 (1.264–1.29) | 1.26950 (1.258–4.668) | -0.3141% |
| wide-all-far | 0.97550 (0.967–0.984) | 0.97000 (0.965–1.561) | -0.5638% |
| close-hero-oak | 2.85400 (2.829–4.04) | 2.84400 (2.83–6.317) | -0.3504% |
| close-hero-birch | 4.04100 (4.018–5.397) | 4.03450 (4.004–7.352) | -0.1609% |
| close-hero-spruce | 7.31300 (7.263–10.284) | 7.28300 (7.252–11.174) | -0.4102% |

## During neighbouring motion captures, after the foliage change

One Hero run reported `contended` (p95 3.4× the median). The other three p50s were 3.5904, 4.8110 and 4.8794 ms in A, B, A order. The companion Forest ABBA below shows interference on both sides. These results cannot prove an idle target. The first moving block also showed a slowdown in the second baseline. For the subsequent BAAB and ABBA blocks, also check the process list for competing motion and rendering jobs before launch.

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 6.46500 (4.389–8.541) | 4.05950 (4.045–4.074) | -37.2080% |
| establishing-tiered | 3.54150 (2.87–4.213) | 2.84550 (2.836–2.855) | -19.6527% |
| establishing-tiered-wind | 3.18650 (3.176–3.197) | 3.25150 (3.163–3.34) | +2.0399% |
| wide-all-hero | 1.77800 (1.764–1.792) | 1.78500 (1.777–1.793) | +0.3937% |
| wide-tiered | 1.03750 (1.034–1.041) | 1.04700 (1.037–1.057) | +0.9157% |
| wide-all-mid | 1.27750 (1.274–1.281) | 1.28500 (1.282–1.288) | +0.5871% |
| wide-all-far | 0.97750 (0.973–0.982) | 0.98300 (0.98–0.986) | +0.5627% |
| close-hero-oak | 2.84950 (2.826–2.873) | 2.88000 (2.878–2.882) | +1.0704% |
| close-hero-birch | 4.07950 (4.071–4.088) | 4.76700 (4.067–5.467) | +16.8526% |
| close-hero-spruce | 7.44400 (7.314–7.574) | 8.97550 (7.403–10.548) | +20.5736% |

Moving-camera total frame time for the first block

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 6.02550 (5.258–6.793) | 5.25900 (5.247–5.271) | -12.7209% |
| establishing-tiered | 4.41950 (3.828–5.011) | 3.79800 (3.797–3.799) | -14.0627% |
| establishing-tiered-wind | 4.56700 (3.954–5.18) | 3.93600 (3.935–3.937) | -13.8165% |
