# Leaf verification

Matched headless Studio captures under the GPU lock on NVIDIA GeForce RTX 3080, driver 620.85.02, Vulkan, 1920×1080 at 4× MSAA. Seed 1, whole view, 8 conditioning and 8 warmup frames, 120 measured samples each, cached shadows. Baseline ce16eb8c4. Values in milliseconds from the timing JSON. The total includes selection and surfacing.

| Preset | Foliage before | After | Delta | Total before | After | Delta |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Japanese maple | 1.6026 | 1.8565 | +0.2539 | 2.6186 | 2.8667 | +0.2481 |
| Oregon white oak | 0.5663 | 0.6902 | +0.1239 | 1.3420 | 1.4620 | +0.1200 |
| Yoshino cherry | 0.9073 | 0.9779 | +0.0706 | 1.6758 | 1.7452 | +0.0694 |
| European beech | 2.2036 | 2.3480 | +0.1444 | 3.3830 | 3.3823 | -0.0007 |
| Norway spruce | 1.2073 | 1.6230 | +0.4157 | 2.3063 | 2.6319 | +0.3256 |

The local gallery at `/tmp/telperion-gallery/path-b-sdf-leaves/` contains the capture script, timing JSON, 32 PNGs, 16 paired JPEGs and three overview sheets. Leaf camera azimuth 5°, elevation −6°, sun azimuth 35° or 175° at elevation 18°. Each pair has the baseline on the left. Inspected both lighting angles and crowns for each species plus Yoshino bloom. Maple has seven spreading rays, oak has rounded ends and deep sinuses, and cherry and beech have fine margins. Veins catch light and show through the blade. The maple and oak crowns look more open in these views. Spruce retains its narrow shafts. Restoring the petal coordinate convention kept flowers separate. Tightening the broadleaf carrier reduced overdraw after the first beech measurement exceeded budget.

## Checks

The isolated leaf draw used 216 → 120 triangles for maple, 172 → 60 for oak, 280 → 104 for cherry, 132 → 108 for beech and 2336 → 2336 for spruce. These are the entire selected spray in each run. The number of blades per spray can change. The carrier uses the same section topology with equal or fewer stations per blade. The optical-area estimate discounts missing material between fingers, tooth tips and rounded sinuses. This also changes the distribution of sprays and can move woody twig placements.

- In the ci profile, generation_limit_guard passed 2 checks. The core library filters foliage::, spray_lod, catalogue::, presets:: and params::tests passed 105. catalogue_identity, parameter_reference and preset_values passed 15. The family, walk, override and refusal digests now include wires 460–462 and the five authored families.
- The locked render library filters compile_size, shader_tests, material_atlas::bark, material_atlas::leaf, scene::band, material_atlas::tests, forest::wire, streamed_atlas_shares and foliage::tests passed 42. The shader dump and external release checks stayed ignored per their annotations. The new GPU probe counts seven rays and five lobes and checks spruce opacity. Each leaf layer now takes 11,184,808 bytes with both mip chains.
- cargo fmt --all --check, npm run build, node scripts/artifact-budgets.mjs, npm run typecheck and npm test passed. Node ran 539 tests in 52 files with TMPDIR inside target. Artifact growth against the base runs in CI. The local full gate was omitted at Daniel's request.
- The native stills cover Studio. The isolated-element GPU test compares Studio and Forest. No browser streaming or interactive-motion claim is made.
