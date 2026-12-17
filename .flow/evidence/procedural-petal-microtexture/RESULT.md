# Procedural petal microtexture

Base eaac34859, shader b5c575d5d, Forest correction e4ff54426. The full dormant timing median was +0.041%, above the requested zero. The active median was +0.079%, within the 2% target.

## Initial RTX 3080 run, 17 Dec 2026

The seed 42, 1024² captures show veins on Hero blossoms. All twelve generated mesh digest lines matched. All ten dormant whole views and six clay views matched byte for byte. The transmission GPU probe, composed shader validation and both guards passed. The standalone GPU capture used add_tree_streaming and submit_hero_mesh with one promoted tree. All six Forest comparisons matched exactly even on open flowers. Forest displayed green petals on Yoshino. In forest/tree.rs, write_hero_organ_uniforms passes the organ buffer as the ordinary tree target and None as the organ target. This bypasses scene/frame.rs organ() and never sets crown_shade.z.

## Forest correction and visual evidence

Forest now supplies the organ target alone. The six promoted views show violet, coral, blush, white and gold flowers with unchanged draw counts. Each reports one Hero. Hero emission remains unmodified. Forest retains its existing default lighting input. Telperion shows less contrast than Yoshino under bright emission. The promoted flower colour regression, both guards, transmission GPU probe and generated UE header drift check passed after the correction.

The 46 matched 1024×1024 PNG pairs are local in raw/before/ and raw/after/. Each active scene has macro, crown, whole, backlit, Forest and clay views. Each control has a whole view. Thirty lit pairs changed. The ten controls and six clay pairs are identical. Jacaranda, Magnolia and Royal Poinciana are bloom colour fixtures on Yoshino geometry with the notch removed. Dormant Yoshino removes the flowering override. The two legendary trees and flowering Yoshino use the shipped rows.

[Capture source](petal_proof.rs) runs as a temporary telperion-render example under the ci profile with arguments OUTPUT_DIRECTORY followed by scene names. MESH=1 digests packed wood buffers, element and reference debug text and packed placement/visibility buffers. The matching files are raw/before.mesh and raw/after.mesh. TIME=1 measures whole-tree GPU vegetation. The Forest-only correction followed the mesh and timing comparisons and did not change those paths. Stills and the GPU footprint probe verify filtering at sampled scales. Continuous motion and live UE rendering were not measured.

## GPU timing

RTX 3080, native wgpu, 1024², seed 42, ABBA, three 120-frame sessions per scene per leg. Each column gives the median of six GPU session medians in milliseconds. Group figures use the median of the per-scene percentage changes.

First run (raw/abba.log), oak 1.339904 → 1.333760 (−0.459%), beech 2.381824 → 2.394112 (+0.516%), flowering Yoshino 1.291264 → 1.295360 (+0.317%). Two-control median +0.029%.

Full run (raw/matrix.log), GPU utilization before each leg 0%, 1%, 0%, 0%. No missing sessions.

| Scene | Before ms | After ms | Change |
|---|---:|---:|---:|
| ordinary | 0.987136 | 0.986624 | -0.052% |
| oregon-white-oak | 1.336832 | 1.341440 | +0.345% |
| european-beech | 2.391040 | 2.401280 | +0.428% |
| silver-birch | 1.546752 | 1.546752 | +0.000% |
| scots-pine | 9.648128 | 9.691648 | +0.451% |
| norway-spruce | 1.172992 | 1.172480 | -0.044% |
| japanese-maple | 1.619968 | 1.621504 | +0.095% |
| weeping-willow | 2.223104 | 2.194944 | -1.267% |
| date-palm | 0.644096 | 0.644096 | +0.000% |
| dormant | 1.249792 | 1.250816 | +0.082% |
| yoshino-cherry | 1.297408 | 1.298432 | +0.079% |
| telperion | 3.768832 | 3.770880 | +0.054% |
| laurelin | 3.180544 | 3.183616 | +0.097% |

## Full gate and baseline isolation

At d04a36ded the full gate exited 1 with rust-render as its only failing suite. Nextest ran 1,294 tests in 453 seconds, 1,287 passed, seven failed and 57 were skipped. The package check, 663 Node tests and 180 core tests without geometry passed.

All seven failures reproduced separately against an archive of eaac34859 in an isolated target directory with the ci profile. The focused baseline run used cargo test with --no-fail-fast and one test thread. See raw/gate.log and raw/base-check.log. The failures involve grazing bark resolution, fallen log placement, initial close foliage capacity, batched forest draw count, lower lobe lighting, prefix coverage and thinning. The earlier [trunk contact evidence](../trunk-contact-bands-and-collar-polish/RESULT.md) also records these failures. No thresholds or workloads changed for this material update.
