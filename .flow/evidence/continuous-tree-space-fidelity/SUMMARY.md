# Stage 0 proof

On 12 Dec 2026, the native headless example built with the ci profile on 7f09dbab8 and the first integrated renderer produced 13 byte-identical PNGs on an RTX 3080. Each run uses one tree, 768×768, 4 samples, seed 7, age 16 (an explicit small-tree override), no figure. The files stay local in [raw/baseline/](raw/baseline/). Run the same headless example with the following settings to reproduce.

| Suffix | View | Camera | Scene |
|---|---|---|---|
| bark | bare | distance 0.55, elevation 0, targetHeight 0.08, azimuth 90 | default |
| junction | bare | distance 2, elevation 0, targetHeight 0.37, azimuth 105 | default |
| backlit | leaf | elevation 0, azimuth 15 | sunAzimuth 195, sunElevation 20 |
| smoke | whole | default | default |

Use silver-birch, oregon-white-oak, norway-spruce and european-beech for the first three rows and date-palm for smoke. File names are `<preset>-<suffix>.png`. The bark views resolve the stem, junction views show lateral attachments, leaf views isolate the element against the light and the palm shows the whole tree. These are comparison poses, with no mature-species fidelity claim.
