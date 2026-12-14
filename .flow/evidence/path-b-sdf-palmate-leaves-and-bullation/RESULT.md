# Leaf verification

Matched headless Studio captures under the GPU lock on NVIDIA GeForce RTX 3080, driver 620.85.02, Vulkan, 1920×1080 at 4× MSAA. Seed 1, whole view, 8 conditioning and 8 warmup frames, 120 measured samples each, cached shadows. Baseline ce16eb8c4. Values in milliseconds from the timing JSON. The total includes selection and surfacing.

| Preset | Foliage before | After | Delta | Total before | After | Delta |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Japanese maple | 1.6026 | 1.8719 | +0.2693 | 2.6186 | 3.0956 | +0.4770 |
| Oregon white oak | 0.5663 | 0.6902 | +0.1239 | 1.3420 | 1.4692 | +0.1272 |
| Yoshino cherry | 0.9073 | 0.9830 | +0.0757 | 1.6758 | 1.7564 | +0.0806 |
| European beech | 2.2036 | 2.5856 | +0.3820 | 3.3830 | 3.6311 | +0.2481 |
| Norway spruce | 1.2073 | 1.6210 | +0.4137 | 2.3063 | 2.6394 | +0.3331 |

The local gallery at `/tmp/telperion-gallery/path-b-sdf-leaves/` contains the capture script, timing JSON, 32 PNGs, 16 paired JPEGs and three overview sheets. Leaf camera azimuth 5°, elevation −6°, sun azimuth 35° or 175° at elevation 18°. Each pair has the baseline on the left. Inspected both lighting angles and crowns for each species plus Yoshino bloom. Maple has seven spreading rays, oak has rounded ends and deep sinuses, and cherry and beech have fine margins. Veins catch light and show through the blade. The maple and oak crowns look more open in these views. Spruce retains its narrow shafts. Restoring the petal coordinate convention kept flowers separate. Tightening the broadleaf carrier reduced overdraw after the first beech measurement exceeded budget.

## Checks

The isolated leaf draw used 216 → 120 triangles for maple, 172 → 60 for oak, 280 → 104 for cherry, 132 → 108 for beech and 2336 → 2336 for spruce. These are the entire selected spray in each run. The number of blades per spray can change. The carrier uses the same section topology with equal or fewer stations per blade. The optical-area estimate discounts missing material between fingers, tooth tips and rounded sinuses. This also changes the distribution of sprays and can move woody twig placements.

- In the ci profile, generation_limit_guard passed 2 checks. The core library filters foliage::, spray_lod, catalogue::, presets:: and params::tests passed 106. catalogue_identity, parameter_reference and preset_values passed 15. The family, walk, override and refusal digests now include wires 460–462 and the five authored families.
- The locked render library filters compile_size, shader_tests, material_atlas::bark, material_atlas::leaf, scene::band, material_atlas::tests, forest::wire, streamed_atlas_shares and foliage::tests passed 42. The shader dump and external release checks stayed ignored per their annotations. The new GPU probe counts seven rays and five lobes and checks spruce opacity. Each leaf layer now takes 11,184,808 bytes with both mip chains.
- cargo fmt --all --check, npm run build, node scripts/artifact-budgets.mjs, npm run typecheck and npm test passed. Node ran 540 tests in 53 files with TMPDIR inside target. Artifact growth against the base runs in CI. The local full gate was omitted at Daniel's request.
- The native stills cover Studio. The isolated-element GPU test compares Studio and Forest. No browser streaming or interactive-motion claim is made.
- Additional leaf, bloom, grain, mirror, shadow, transmission and organ integration tests passed 21 checks. The separate rim_at_distance failure measured 0.130 near versus 0.069 far at width 0.1. Normalizing each local transverse section before integration restored 0.130 versus 0.141 and 0.613 versus 0.709 for width 0.5. The unchanged test passed.
- Review found partial alpha in resolved PNGs. Preserving destination alpha while applying coverage fixed it. ImageMagick reports all 16 new PNGs opaque. Re-inspected the pairs and updated the timings above. A new Node test checks the public Wasm geometry has the outline descriptor and signed coordinates.
- The standalone Three.js and GLB paths consume geometry without the Studio field. Those consumers see the carrier. On 14 December the host ruled this geometry-only export limitation outside R1 and declined integration S2. A follow-up would need to preserve silhouettes within the procedural and triangle budgets.
- Integration S1 corrected the far shoot quads to span both signed margins. The regression test checks all three far quads on spruce and pine.
- First Actions run 49299316820 found four mismatches. The legacy geometry protocol now asserts all three new values are neutral before comparing its frozen rows. Silver birch checks 22 fine teeth at depth 0.55 and no axial lobes, so its capability set loses the old lobed-blade entry. The unchanged selection conformance guard caught anatomy-specific helper names, now named for leaves with the same arithmetic. Both core repros, all ten capability tests and five active conformance tests passed locally.
