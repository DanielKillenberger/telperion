# Vascular corridors at zero grain

The independent review of 4d2ab4b5a rejected two almost vertical channels. This follow-up supersedes the previous gallery measurements. It keeps the European beech proxy, seeds, lights, cameras and full-detail settings of the [original protocol](../vascular-strand-cambial-fluting/RESULT.md). The local raw directory is .flow/evidence/vascular-strand-cambial-fluting/raw. The vetoed draft is under raw/round1/after.

## Geometry

The seed-13 regression failed on the unchanged implementation with `straight corridor at 3.09 m`. The same test now passes. It follows the maximum of each of the four major outlets over 17 stations and 512 azimuths. Excursions at 2.79, 3.09, 3.37 and 5.49 m forks are 0.417, 0.528, 0.466 and 0.393 rad. The whole signed profile at heights 0, 0.75, 1.50 and 2.25 m spans 32.62%, 32.52%, 34.55% and 33.38% of nominal radius with the gate fully open.

Broader root affinity includes the forward collar fan. Bearing and length set complementary bends so even a radial branch can have an S-shaped route. The quartic envelope pins displacement and velocity at both ends. The additional axial derivative includes the product with the changing sign of the bend. CPU and shared GPU evaluation still use the same eight floats.

## Image measurements

From each unmodified 1024 × 1024 PNG, follow a continuous dark channel through local grayscale minima of a 9 × 9 mean at 50-row intervals. These are image features, not material identifiers. The test above checks individual anatomical trajectories independently.

| View and rows | Draft x coordinates | Revised x coordinates | Excursion |
| --- | --- | --- | --- |
| walk_fluting_100_collar_bare, 400–800 | 494 493 491 491 492 494 494 494 494 | 530 523 516 508 507 510 520 533 552 | 3 → 45 px |
| sector_300_bare, 350–750 | 514 516 512 509 508 507 508 508 510 | 541 542 538 532 530 524 519 514 509 | 9 → 33 px |

At 0°, 60° and 120° neighboring channels deflect around different exits. At 180° the brighter face is smoother than the shaded side. At 240° and 300° cords visibly diverge on the way up. Both legendary trunks retain relief. Clay is more diffuse than bare bark.

## Transverse bands

Each triplet is the grayscale mean over seven pixels across at y−6, y and y+6. A denser control multiplies the resolved strand subdivision weight by ten, keeping the vetoed geometry. The last column uses the revised geometry with contact shading temporarily disabled for diagnosis only.

| Probe | Fourier | Vetoed | Denser control | Revised | No contact control |
| --- | --- | --- | --- | --- | --- |
| sector_120 (525,87) | 103/103/100 | 141/106/140 | 141/106/140 | 136/105/134 | 137/135/134 |
| sector_180 (480,88) | 21/21/20 | 52/29/38 | 52/29/38 | 46/23/19 | 47/46/41 |
| Laurelin (380,383) | 34/29/33 | 34/31/41 | 42/29/40 | 30/30/32 | 49/51/53 |
| Laurelin (625,679) | 135/136/135 | 138/124/136 | 137/123/133 | 124/120/123 | 156/152/155 |

The transverse mark already exists at the fork in Fourier. Its position and intensity change with the geometry, so fixed pixels are not identical. The denser control did not remove the mark and exceeded the Telperion collar geometry budget. The contact control removed the sharp dip. The host retained the original shading and axial sampling. These observations do not establish that every possible view is free of bands.

## Verification

The RTX 3080 gallery at 6be7611dc and a separate 74c34ff2e build produced 49 matched 1024 × 1024 pairs at scale one with no overrun. The same grade, sun and cameras were used. All five zero-strength pairs were byte-identical. The spiral sequence now contains neg80, neg60, 000, pos60 and pos80. The 98 file hashes are in raw/sha256.txt. Absolute paths for all 98 PNGs and 12 sheets are in raw/PNG-PATHS.txt.

All 41 focused core checks, 12 zeroed preset hashes, nine Hero device comparisons and 14 renderer checks passed, including shader size, 176-byte ForestTreeGpu, wire validation and Forest profile parity. The asynchronous upload test and export detail check passed separately. The local full gate started by rerunning the previous failures and two new tests. Both new tests and the four relevant earlier failures passed. The seven remaining local failures match the results already reproduced on 74c34ff2e in the original protocol. This stops the wider native suite. The package size check passed at 1,281,551 of 1,338,000 bytes for telperion.wasm.

The cockpit browser lacked WebGPU. The standalone headless Vulkan runner passed all 12 Studio presets, two timing and orbit sessions and three views. Forest showed a sapling at 2.581 s and grew 256 trees in 21.80 s. It recorded 27 uploads during growth, 12 in motion and zero errors. Moving p95 was 16.8 ms, with a worst frame of 166.6 ms.

The alternating 120-frame active timing sequence in raw/timing.log was Fourier, revised, revised, Fourier. All four Hero sessions were valid at scale one and zero overrun. In milliseconds, Hero surfacing p50 was 2.628, 4.524, 4.523, 2.647. Total p50 was 5.686, 8.221, 7.679, 5.728. Eight-tree Forest vegetation p50 was 14.796, 14.700, 14.689, 14.793. These numbers include concurrent local compilation.

The same sessions with fluting zero (raw/dormant-timing.log) yielded Hero surfacing p50 of 1.3755, 1.3647, 1.3676 and 1.3701 ms. No slowdown was measurable at this resolution.
