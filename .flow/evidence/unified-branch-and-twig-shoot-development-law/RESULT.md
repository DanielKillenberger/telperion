# Unified shoot development

## Protocol

Compare the same Linux CPU, seed 101, `ci` profile and four-thread queue against
`59361fe059a5111082f4b754a17309e72245311e`. Copy [measure.rs](measure.rs) to
`crates/telperion-core/examples/shoot_measure.rs` in each checkout, build with
`cargo build --profile ci -p telperion-core --features json --example shoot_measure`
and invoke the executable with a preset ID and age. Use `rosemary 7` for the
study from `crates/telperion-core/tests/rosemary.json` over European beech.
Run each specimen in a fresh process, three rounds alternating base and change.
Time only `mesh::build` after loading parameters. Report median elapsed
microseconds and maximum process VmHWM in KiB.

## Cost

| Specimen and age | Base µs | New µs | Ratio | Base KiB | New KiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| oregon-white-oak 80 | 498468 | 489714 | 0.982 | 131316 | 131260 |
| norway-spruce 40 | 223063 | 189145 | 0.848 | 68740 | 51704 |
| scots-pine 76 | 616092 | 577109 | 0.937 | 97544 | 58512 |
| european-beech 80 | 1362298 | 936834 | 0.688 | 351512 | 174364 |
| silver-birch 60 | 345218 | 314326 | 0.911 | 107384 | 90668 |
| rosemary 7 | 25791 | 24128 | 0.936 | 11132 | 10420 |

At age 50, seed 101, a 14 mm floor and a 25% foliage prefix retained
13.8% of oak curve points, 14.4% of birch, 24.8% of beech and 22.5% of
spruce. The same runs kept 13,469 of 53,593 oak sprays, 11,960 of 47,643
birch, 22,240 of 88,530 beech and 11,758 of 50,427 spruce.

## Reproducibility

`retire_bit_identity` still verifies all five hashes of the complete
zero-fluting mesh per preset, using the same seed and checks. Regenerated
curve, wood, foliage and bounds/motion pins for all twelve catalogue entries,
including Date Palm because conversion changes structural coordinates.
Only Yoshino cherry, Telperion and Laurelin have changed organ hashes.
All ten age-20 fluting dormancy mesh pins also changed.
No preset table changed. The historical `space_hash` example is absent
from the base. The exhaustive mesh hashes serve as the reproducible pins.

Structural digests in `crown_tests` and `umbellate_tests` changed with the
new annual gravity response. Ten of eleven crown pins and eleven of twelve
15-year umbrella pins changed. Both Date Palm structural digests stayed
identical. The synthetic decurrent fixture now explicitly sets both droop
parameters to zero to isolate its original structural experiment. Its two
seeded shape checks, stock and flow tolerances and dormancy assertions
remain in force. The late-spring test identifies all emitted stations of
each segment, checks the nearest parent and still verifies a distinct
rendered run for each interior-anchored child.

The paired crown-clearance fixture sets both droop endpoints to zero for
both species and both treatments. The measured quantity is foliage in a
fixed 4.2–8 m band, which includes shoots hanging down from above. With
structural droop active the birch retained 20.76 of 148.20 m². With droop
isolated it retained 8.73 of 147.84 m² and spruce 18.43 of 270.46 m².
The original 10% limit, seed, heights, ages and clearing inputs remain.

The wind test applies the same 6 N·s strike across the regenerated bough.
The C++ harness selects an upper secondary by height and transverse bending
leverage (length squared over radius). All three solvers start with 360
identical static-tilt steps to isolate impact from the initial rotation.
The same impact lasts 21 frames. Peak angles across 180 frames were
11.29° struck and 5.93° control, with 24.2 cm downward displacement and
a final 4.79° bend. All seven C++ checks and eight Rust FFI tests passed.

## Contact and refinement

The attachment suite compares the actual indexed bases of sprays with
the drawn wood, sampling curved spans in 32 intervals. For the eleven
cauline presets at age eight, seed 101, the maximum exposed gap was
0.00000 mm at both full and 14 mm floors. Date Palm bears a rosette.
The sweep includes intermediate floors for spruce and birch, a 1.5 mm
axis check, direct Rosemary stems, and the short zero-fork boundary.
The new first-chord check on structural branches found zero reversals.
Before rigid translation, it caught a downward first chord at European
beech node 69 and a reversal at birch node 3056.

Pre-thinning spruce spray counts at full and 14 mm floors respectively
were 344 / 342 at age eight, 6,270 / 5,966 at 25 and 50,427 / 46,856 at 50.
With 5 cm reach, both floors produced 166, 2,833 and 22,171 respectively
with either zero or 0.94 fork propensity. At age 25, the spruce axis
check saw 3,751 forks at full, 1,012 at 1.5 mm and zero at 14 mm.

## Verification

Run `cargo test --profile ci -p telperion-core --lib -- mesh::detail_tests
crown_tests umbellate_tests opposite_attachment_tests pipeline::grow::tests::
attachment_tests twig_shape_tests twig_steer shoot::tests subshrub_tests
opposite_fork_threshold_tests basitony_tests spray_lod_tests tiling_tests
pipeline::executor::tests pipeline::grow::uncapped_tests sky_visibility_tests
wind::twig_flex_tests parenchyma_tests across_seed_diversity_tests fluting_dormancy_tests`.
The same profile covers the five active `organic_twigs` tests and integration tests `generation_limit_guard`,
`catalogue_identity`, `parameter_reference`, `retire_bit_identity`, render
`compile_size` and `evergreen`, and the core without default features
filtered to `shoot::tests subshrub_tests twig_steer`. The package checks
are `npm run build`, `node scripts/artifact-budgets.mjs`, `npm run test:dist`,
`npm run test:bindings` and `npm run test:three`. The final integrated
branch will run the local full gate after retuning.

The focused core run passed 192 tests including 48 zero-gap measurements.
Both guards passed two tests each. Keeping the shared whip-length calculation
out of its Wasm callers reduced the binary from 1,338,251 to 1,335,759 bytes.
The native build keeps its original inlining policy. The package build and byte budgets passed
at 1,335,759 bytes for telperion.wasm and 15,973 bytes for three.js.
