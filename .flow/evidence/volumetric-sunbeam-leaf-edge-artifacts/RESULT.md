# Fog at thin silhouettes

18 Dec 2026 · NVIDIA GeForce RTX 3080 · native wgpu · 1920 × 1080 · 4× MSAA · e33c4a721 → 7122d2f5f

[Before and after](before-after.jpg) · [Outer crown at 4×](crown-4x.jpg)

The upper left twig had black ends where all nine depth weights vanished. Those ends now fade into the same air as the branch. The 4× sheet enlarges a 188 × 140 pixel region at (473, 16) without interpolation. No dark fringe or bright sky outline was visible on inspection of the revised crop, the near trunk or the lighting comparisons.

## Measurements

Count of pixels with every RGB channel ≤ 20 in each 1080p PNG before JPEG encoding. The threshold follows the reported dark values. It distinguishes outliers against dense fog. In lighter fog legitimate foreground shadows can also be this dark.

| View | Density | Base | Revised |
| --- | ---: | ---: | ---: |
| High fog | 1.0 | 100 | 0 |
| Native stress | 4.0 | 91 | 0 |
| Backlight | 0.82 | 178 | 0 |
| Low sun | 0.76 | 220 | 0 |
| Landscape Golden Hour | 0.12 | 332 | 319 |
| Near trunk | 1.0 | 1,616 | 1,280 |

The minimum of max(R,G,B) over the high fog frame rose from 0 to 72. Both fog-off PNGs have SHA-256 `659fbc09e6d5654d018e985e06ad38d9ea2b538bc1b59860936b4a523a17f27d`.

## Reproduction

Use the European beech preset at age 40, seed 42, no figure. The captures used the same native renderer and geometry on each revision, with the GPU lock taken before telperion-heavy. Shot fields below are azimuth, elevation, fill, targetHeight and fov.

- High, off and stress use Backlight with sun elevation 9°, height 200 m and the respective density. Shot (124, 1, 0.99, 0.49, 24). The screenshot guided the pose. Its exact settings were unavailable.
- Studio Backlight (134, −8, 1.25, 0.39, 44) and Low sun (236, −8, 1.25, 0.39, 44) use their original patches. Near trunk uses Backlight with density 1 and (125, 0, 10, 0.13, 44).
- Golden Hour uses the [eight-tree placement and camera](../shadowed-volumetric-sunbeams-and-multi-mip-kawase-bloom/RESULT.md) with landscape_scene_row, wind strength zero and cinema grade. Install with add_tree_streaming and supply requested heroes before rendering. This is a native still, with no claim about interactive browser motion.

## Regression and checks

The new HDR fixture compares a one-pixel twig with a 12 m reference and checks coverage where sample zero alone sees sky. It compares another isolated surface at 20 cm with a broad foreground control within five green levels at densities 1 and 4. Zero density restores every byte. The base failed with `twig 0, branch 30`. The same test passed on the revision.

The march and estimate share the same camera ray and reach. The depth cap of 65,000 stays finite in half precision and rounding error is below the bilateral tolerance. Sky depth follows the camera far plane up to that cap. The existing pass already loads each MSAA depth and blends premultiplied light before bloom and AgX. The matched renders and fixture required no changes there. The estimate assumes the nearest tap's mean extinction along the path, so strong variations in density or shadow can still affect local accuracy.

- HDR and shader_tests including Naga passed 24, ignored two (dump and separate Tint release check). generation_limit_guard and compile_size each passed two with one ignored.
- npm run build and node scripts/artifact-budgets.mjs passed local ceilings. dist/telperion.wasm was identical by cmp at 1,322,571 bytes (+0 B), SHA-256 `bbf394e2690b0b6843137de0c13d79903a4003dc132591e8bf55edb4f92d58a7`.
- Host approved skipping local gate.py --full under contention. GitHub CI covers the full matrix. No dedicated security review for this shader change.
