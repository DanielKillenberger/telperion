# Shared foliage proof

Measured on an RTX 3080, driver 620.85.02, Vulkan, 4× MSAA, 1920×1080. Compared a53cd4e34 against this branch. Each GPU job used the requested exclusive lock and disabled implicit Vulkan layers. The Studio renderer's native headless timing session conditions and warms eight frames each, then measures 120 static frames with cached shadows. Total includes selection and wood surfacing. This measures steady-state GPU cost. Atlas creation and browser presentation are outside the measurement.

## Reproduction

Build the headless example with the ci profile. For each preset use seed 1, default age, --no-figure and --size 1920x1080. Use --view whole --timing for the default hero camera. Use --view leaf with camera azimuth 5°, elevation −6° and sun azimuth 179°, elevation 13°. For the Yoshino blossom, isolate one preset organ and its rachis with the floret facing +Z at (0,1,0), camera 56 mm away at 38° vertical field of view, sun azimuth 171° and elevation 18°. All comparisons put the base on the left. Full-resolution pairs and capture drivers live in /tmp/telperion-gallery/shared-pbr-foliage/.

## Inspection

I inspected all nine paired renders with the local image viewer. Backlit cherry and beech have finer connected cells and darker veins against greener blades. Maple retains red pigment with distinct, darker secondary veins. Oak shows the strongest web. Some veins still kink across deep lobe notches where the blade coordinates stretch. The cherry blossom has brighter pink-white petal ends and a pink throat without the leaf pattern. All four whole crowns keep their original silhouette and broad colour. At that scale the changes are subtle. These materials leave the angular outlines of the preset meshes intact.

## GPU medians in milliseconds

| Preset | Vegetation before → after | Δ | Total before → after | Δ |
| --- | ---: | ---: | ---: | ---: |
| european-beech | 2.1893 → 2.1944 | +0.0051 | 3.4066 → 3.2371 | -0.1695 |
| japanese-maple | 1.6527 → 1.6138 | -0.0389 | 2.6767 → 2.6373 | -0.0394 |
| oregon-white-oak | 0.5816 → 0.5898 | +0.0082 | 1.4313 → 1.4387 | +0.0074 |
| yoshino-cherry | 0.9083 → 0.9226 | +0.0143 | 1.6794 → 1.7034 | +0.0240 |

All eight sessions returned valid. The largest measured total increase was 0.0240 ms. Treat decreases as run variation. A preliminary calibration had a coarser and darker cellular pattern, and its maple run was contended. The table uses a fresh run of all four after refining that pattern.

## Checks

cargo fmt --check, npm run build, node scripts/artifact-budgets.mjs, npm run typecheck and npm test passed (539 tests in 52 files). The local image reader is named view_image in this session.

The ci profile passed generation_limit_guard (2), compile_size, shader_tests and the material_atlas::leaf GPU probes (10 across those last three filters). Existing release, inventory and measurement helpers stayed ignored. The probe compares the actual bake function at a 1/512 texel centre and its four 1/1024 sub-texel centres, including rib contrast. Production atlas allocation remains at 512. The GPU tests also check Hero against batched Forest and verify that changes to leaf veins, grain and margins leave flowers unchanged.

Reproduced and fixed two review regressions. The selection vocabulary check and the GPU diffuse endpoint failed on 5096bfd44 and passed after the fixes. The final focused suite also passed blade_colour, bloom_form, canopy_light, canopy_terms, leaf_detail, petal_white, transmission and wind_motion. This brings the local total to 32 distinct passing Rust tests, including the selection vocabulary check.
