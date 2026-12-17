# Idle RTX timings

NVIDIA GeForce RTX 3080, Vulkan, driver 620.85.02. The exploratory shared-machine run is recorded separately in [RESULT.md](RESULT.md). For each measurement below require three consecutive one-second-separated readings of GPU utilisation ≤10% from nvidia-smi before each executable. Use the same camera, build profile and workload per pair, with the same two-thread heavy wrapper. Numbers are milliseconds of total frame GPU time, including surfacing. Report even small positive deltas. Within-run noise precludes attributing the small changes to the generator.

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
