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
| oregon-white-oak 80 | 585176 | 478258 | 0.817 | 132864 | 92072 |
| norway-spruce 40 | 251564 | 237521 | 0.944 | 68948 | 45224 |
| scots-pine 76 | 728270 | 635619 | 0.873 | 97752 | 49748 |
| european-beech 80 | 1554320 | 1097378 | 0.706 | 351980 | 177700 |
| silver-birch 60 | 393609 | 356314 | 0.905 | 105976 | 89144 |
| rosemary 7 | 28053 | 23755 | 0.847 | 11608 | 10080 |

At age 50, seed 101, a 14 mm floor and a 25% foliage prefix retained
21.4% of oak curve points, 14.3% of birch, 24.6% of beech and 24.1% of
spruce. The same runs kept 13,671 of 54,285 oak sprays, 12,551 of 49,653
birch, 22,387 of 89,306 beech and 10,352 of 46,768 spruce.

## Reproducibility

`retire_bit_identity` still verifies all five hashes of the complete
zero-fluting mesh per preset, using the same seed and checks. Regenerated
curve, wood, foliage and bounds/motion pins for all twelve catalogue entries,
including Date Palm because conversion changes structural coordinates.
Only Yoshino cherry, Telperion and Laurelin have changed organ hashes.
No preset table changed. The historical `space_hash` example is absent
from the base. The exhaustive mesh hashes serve as the reproducible pins.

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
were 201 / 186 at age eight, 6,169 / 5,559 at 25 and 46,768 / 41,438 at 50.
With 5 cm reach, both floors produced 90, 2,620 and 19,609 respectively
with either zero or 0.94 fork propensity. At age 25, the spruce axis
check saw 3,543 forks at full, 858 at 1.5 mm and zero at 14 mm.

## Verification

Run `cargo test --profile ci -p telperion-core --lib -- mesh::detail_tests
attachment_tests twig_shape_tests twig_steer shoot::tests subshrub_tests
opposite_fork_threshold_tests basitony_tests spray_lod_tests tiling_tests
pipeline::executor::tests pipeline::grow::tests::old_tree pipeline::grow::uncapped_tests`.
The same profile covers integration tests `generation_limit_guard`,
`catalogue_identity`, `parameter_reference`, `retire_bit_identity`, render
`compile_size` and `evergreen`, and the core without default features
filtered to `shoot::tests subshrub_tests twig_steer`. The package checks
are `npm run build`, `node scripts/artifact-budgets.mjs`, `npm run test:dist`,
`npm run test:bindings` and `npm run test:three`. The final integrated
branch will run the local full gate after retuning.

The focused core run passed 110 tests including 48 zero-gap measurements.
Both guards passed two tests each. The package build and byte budgets passed
at 1,336,743 bytes for telperion.wasm and 15,973 bytes for three.js.
