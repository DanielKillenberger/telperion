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

## Moving-camera series while other jobs were active

For both builds, use the first three views of forest_grove with its original 16 warmup frames. During the 60 timed frames offset camera x by 1.5 × sin(0.27 i) m, i = 0…59. The displacement forces selection and fresh wood emission. Each build uses the same small harness change, in distinct build directories. The GPU footprint reported by both builds is 262.34 MB including 39.95 MB wood.

These totals and surfacing measurements include all twelve moving launches (ABBA, BAAB, ABBA). Even with three idle samples, runs 3, 4, 10 and 11 had elevated frame times. A separate pan process was visible on the card during the comparison. Use these as diagnostics only.

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 5.28100 (5.257–11.396) | 5.47500 (5.223–13.35) | +3.6735% |
| establishing-tiered | 3.84250 (3.827–5.011) | 3.84000 (3.797–4.398) | -0.0651% |
| establishing-tiered-wind | 3.97800 (3.954–5.18) | 3.96650 (3.935–4.01) | -0.2891% |

Surfacing alone, ms

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 0.84750 (0.836–1.345) | 0.84950 (0.841–1.575) | +0.2360% |
| establishing-tiered | 0.67650 (0.673–0.68) | 0.67500 (0.669–0.682) | -0.2217% |
| establishing-tiered-wind | 0.67750 (0.67–0.68) | 0.67450 (0.668–0.682) | -0.4428% |

## Final stationary comparison

After the competing GPU capture job ended, run BAAB then ABBA. Require the same idle observations before each launch and check for active motion, pan or rendering processes. The full gate was also running on the host, so this is a pre-launch idle check, not exclusive GPU access. All eight Hero results reported valid. Keep every p50, including the 4.372 ms wind sample in A. The table shows medians of per-run p50s with ranges in parentheses. All eleven total-frame deltas are nonpositive. These results demonstrate no observed slowdown under this protocol. Tiny differences do not establish a speedup.

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 4.20300 (4.036–4.353) | 4.00700 (4.0–4.013) | -4.6633% |
| establishing-tiered | 2.83200 (2.808–2.843) | 2.81850 (2.815–2.824) | -0.4767% |
| establishing-tiered-wind | 3.15300 (3.142–4.372) | 3.13900 (3.131–3.151) | -0.4440% |
| wide-all-hero | 1.78400 (1.755–1.796) | 1.75450 (1.748–1.764) | -1.6536% |
| wide-tiered | 1.03150 (1.027–1.036) | 1.02600 (1.026–1.03) | -0.5332% |
| wide-all-mid | 1.27550 (1.267–1.276) | 1.26500 (1.264–1.27) | -0.8232% |
| wide-all-far | 0.97350 (0.97–0.976) | 0.96950 (0.967–0.974) | -0.4109% |
| close-hero-oak | 2.84050 (2.823–2.844) | 2.84000 (2.818–2.841) | -0.0176% |
| close-hero-birch | 4.03150 (4.029–4.035) | 4.02700 (4.005–4.027) | -0.1116% |
| close-hero-spruce | 7.30600 (7.268–7.662) | 7.26300 (7.249–7.315) | -0.5886% |
| Hero | 2.25025 (2.1801–2.3342) | 2.22620 (2.1481–2.3032) | -1.0688% |

## Moving-camera comparison after competing captures ended

Run ABBA and BAAB with the same pre-launch checks. In the first block established all-Hero rose 1.5910%, tiered 0.2498%, tiered with wind 0.1395%. For both blocks combined, the forced high-detail view still rises. Its total and a small increase in surfacing time warrant reducing the shader work for ordinary wood. The table includes all eight launches.

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 5.24500 (5.189–5.433) | 5.39550 (5.239–5.613) | +2.8694% |
| establishing-tiered | 3.82450 (3.781–3.847) | 3.81850 (3.809–3.822) | -0.1569% |
| establishing-tiered-wind | 3.95750 (3.921–3.975) | 3.95350 (3.946–3.962) | -0.1011% |

Surfacing alone, ms

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 0.83850 (0.831–0.851) | 0.85750 (0.844–0.886) | +2.2660% |
| establishing-tiered | 0.67200 (0.672–0.672) | 0.67350 (0.671–0.676) | +0.2232% |
| establishing-tiered-wind | 0.67100 (0.67–0.673) | 0.67200 (0.669–0.675) | +0.1490% |

## Testing the root flag inside the surface-root calculation

A scratch variant passes the existing packed flags to the ring emitter, uses the original surface-root branch, and only evaluates the aerial designation within it. The first eight runs overlapped other renderer suites and a pinna timing harness. The 14 ms maximum and 4 ms surfacing value on B preclude treating these as idle proof. These are the full results of that diagnostic.

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 6.18150 (5.293–8.283) | 5.60300 (5.27–14.011) | -9.3586% |
| establishing-tiered | 4.00350 (3.807–7.832) | 3.85400 (3.832–4.554) | -3.7342% |
| establishing-tiered-wind | 3.98050 (3.951–5.007) | 3.99150 (3.974–4.69) | +0.2763% |

Surfacing alone, ms

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 0.84750 (0.838–1.048) | 0.84950 (0.836–4.076) | +0.2360% |
| establishing-tiered | 0.67750 (0.672–0.691) | 0.67800 (0.672–0.696) | +0.0738% |
| establishing-tiered-wind | 0.67700 (0.671–0.696) | 0.67750 (0.672–0.696) | +0.0739% |

Next, poll nvidia-smi during each run for other compute + graphics processes at 400 ms intervals. For all eight launches (ABBA and BAAB), total and surfacing times follow.

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 5.29650 (5.223–5.366) | 5.64850 (5.285–6.809) | +6.6459% |
| establishing-tiered | 3.84150 (3.776–3.852) | 3.83800 (3.825–4.247) | -0.0911% |
| establishing-tiered-wind | 3.97900 (3.924–3.986) | 3.98000 (3.966–4.349) | +0.0251% |

Surfacing alone, ms

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 0.85500 (0.845–0.887) | 0.84700 (0.835–0.867) | -0.9357% |
| establishing-tiered | 0.67600 (0.674–0.683) | 0.67850 (0.677–0.68) | +0.3698% |
| establishing-tiered-wind | 0.67500 (0.673–0.682) | 0.67950 (0.678–0.68) | +0.6667% |

Three launches definitely overlapped other work. Repeat those three once each (B at 2, A at 5 and 6, zero-based) using the same criterion on both sides. No overlapping process detected during any of the three replacements. These results do not meet the target and the scratch variant is discarded. Keep the measured production code.

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 5.28600 (5.255–5.366) | 5.33550 (5.285–6.011) | +0.9364% |
| establishing-tiered | 3.82500 (3.805–3.844) | 3.83500 (3.825–4.247) | +0.2614% |
| establishing-tiered-wind | 3.97400 (3.946–3.986) | 3.97600 (3.966–4.349) | +0.0503% |

Surfacing alone, ms

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 0.85500 (0.845–0.887) | 0.85900 (0.835–0.89) | +0.4678% |
| establishing-tiered | 0.67400 (0.67–0.683) | 0.67750 (0.677–0.68) | +0.5193% |
| establishing-tiered-wind | 0.67600 (0.668–0.682) | 0.67850 (0.678–0.68) | +0.3698% |

## Branch moving frames with process monitoring

Restore the committed Forest shader and rebuild. Require three ≤10% readings at one second intervals and no other visible compute or rendering workload, then sample the process list at 400 ms intervals during each launch. The first ABBA block had no observed competing renderer. The following table measures total frame GPU time.

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 5.28100 (5.176–5.386) | 5.20350 (5.18–5.227) | -1.4675% |
| establishing-tiered | 3.77500 (3.749–3.801) | 3.76600 (3.752–3.78) | -0.2384% |
| establishing-tiered-wind | 3.92750 (3.917–3.938) | 3.90400 (3.889–3.919) | -0.5983% |

Surfacing alone, ms

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 0.86800 (0.84–0.896) | 0.84300 (0.842–0.844) | -2.8802% |
| establishing-tiered | 0.66750 (0.667–0.668) | 0.66800 (0.668–0.668) | +0.0749% |
| establishing-tiered-wind | 0.67000 (0.668–0.672) | 0.66700 (0.666–0.668) | -0.4478% |

The subsequent BAAB block had a renderer test overlap its last B. Combined results with all eight retained follow.

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 5.20900 (5.176–5.386) | 5.22800 (5.18–5.248) | +0.3648% |
| establishing-tiered | 3.77750 (3.749–3.801) | 3.78050 (3.752–3.808) | +0.0794% |
| establishing-tiered-wind | 3.93950 (3.917–3.942) | 3.92000 (3.889–3.938) | -0.4950% |

Surfacing alone, ms

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 0.84250 (0.84–0.896) | 0.84300 (0.84–0.854) | +0.0593% |
| establishing-tiered | 0.66800 (0.667–0.669) | 0.66800 (0.666–0.668) | +0.0000% |
| establishing-tiered-wind | 0.67200 (0.668–0.672) | 0.66700 (0.666–0.668) | -0.7440% |

## Replacement for the reverse block

The last B from BAAB was the only launch in the branch series with a detected competing renderer. Repeat it once with the committed shader, identical camera motion and the same monitoring. Three consecutive 0% readings preceded launch and no competing renderer was detected during the sample. Its total frame p50 values were 5.256, 3.782 and 3.917 ms respectively. With that one replacement the full eight launches yield the following results.

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 5.20900 (5.176–5.386) | 5.22800 (5.18–5.256) | +0.3648% |
| establishing-tiered | 3.77750 (3.749–3.801) | 3.78100 (3.752–3.808) | +0.0927% |
| establishing-tiered-wind | 3.93950 (3.917–3.942) | 3.91800 (3.889–3.938) | -0.5458% |

Surfacing alone, ms

| View | A median (min–max) | B median (min–max) | Change |
|---|---:|---:|---:|
| establishing-all-hero | 0.84250 (0.84–0.896) | 0.84300 (0.84–0.858) | +0.0593% |
| establishing-tiered | 0.66800 (0.667–0.669) | 0.66800 (0.668–0.668) | +0.0000% |
| establishing-tiered-wind | 0.67200 (0.668–0.672) | 0.66800 (0.666–0.668) | -0.5952% |

The monitored ABBA block by itself passes the frame-time target. The combined moving-camera sample exceeds zero in two modes by 0.019 and 0.0035 ms. The ranges overlap, so these differences do not establish a causal slowdown. They also do not demonstrate a nonpositive delta across every measured workload. The fixed-view comparison remains nonpositive in all eleven workloads.
