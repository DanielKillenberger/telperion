# Fruit form, weight and cuticle

Daniel approved the follow-up to the visual veto on 17538639f. This
record supersedes the original ornamental recipes for judging realism.
The earlier [results](RESULT.md) retain the original study and V1.
The host owns delta review and independent visual QA on the new head.
The earlier Fable verdict applies only to the original implementation.

## What changed

The 12 intervals of the meridian still share 24 azimuth samples and
two single poles, 266 skin vertices and 528 triangles. They now resolve
a recessed pedicel seat, broadening shoulders and an inward blossom
basin. The last ring carries persistent, irregular sepal tips. Axial
growth extends a neck. Lateral expansion fills its sides and, with
elongation, develops longitudinal ribs. Whole floral orders interpolate
through fractional petal counts without an azimuth seam. The lineage
frame rolls the unequal sides. Individuals share the same template,
with different orientations, sizes, loading and pigmentation.

Volume relative to a 20 mm radius fruit multiplied by the stalk lever
sets the moment M. The bend takes M / (M + 0.025) of the available
angle to gravity, including a seeded plane for an upright shoot. Distal
florets fan toward the free end under crowding. A load-bearing stalk
has three extra interior rings to bow between fixed endpoints and a
widened button where it enters the basin. A bark-supported shoulder
leans away from the limb as it swells. The same flex response lifts
a bending pedicel from the short-stalk socket. The correction vanishes
for sessile berries and for stalks outside that socket.

The active Hero and promoted Forest shader differentiates filtered
cuticle height along two screen tangents and applies the world-space
gradient to direct light, gloss and reflections. Unresolved glands
skip the samples. Directional streaks, sparse lenticels and seeded
maturity vary at full ripeness. Inward-facing normals control cavity
occlusion, including in neutral clay. All this uses the existing
development record and draw. No new parameter or preset ships.
The external Three adapter continues using its own standard materials.

## How to repeat

Run Rust, Wasm and GPU work inside `telperion-heavy 8 --threads 2 --`.
Copy [study.rs](study.rs) temporarily to
`crates/telperion-render/examples/fruit_study.rs`. Build with
`cargo build --profile ci -p telperion-render --example fruit_study --example headless`
and remove the temporary example. Run `python3 .flow/evidence/botanical-fruit-maturation/realism.py final`.
The [recipes](realism.py) grow a complete tree for seeds 1 and 7,
then locate real florets by their placement indices. The camera moves,
with all geometry including intervening foliage retained. Trial
sheets are exploratory. Use the 1024² originals in `raw/realism/final`
for inspection.

All studies use the same compact broadleaf starting family derived
from European beech, with shorter shoots, wider laterals and changed
leaf area. This controls the supporting scaffold. They are fruit
studies, not species fits. Rowans use pinnate leaves, figs a lobed
blade and citrus a smooth blade. Apple and citrus have no flowering
on older wood. The two trunk studies have zero terminal flowering.
The nominal diameter is twice petal length times radial expansion.
Growth, set, scatter and the noncircular cross sections vary actual
diameters.

| Study | Nominal mm | Florets per bud | Wood competence |
| --- | ---: | ---: | ---: |
| Apple | 71 | 1 | 0 |
| Citrus | 75 | 1 | 0 |
| Rowan | 9.4 | 18 | 0 |
| Jabuticaba | 28 | 2.7 | 0.97 |
| Cacao | 92 | 1 | 0.22 |
| Fig | 50 | 1 | 0 |

## Verification on 17 Dec 2026

The RTX 3080 produced 46 PNGs at 1024 × 1024. See the neutral
`apple-clay.jpg`, `fruit-studies.jpg`, `crowns.jpg` and the six
`*-proofs.jpg` sheets in `raw/realism/`. Seed 7 shows a nominal
70.76 mm apple from the side and above and a 73.15 mm apple from
below. The citrus rind views frame 72.11 and 74.74 mm fruit.
Rowan cluster targets measure 10.10 and 10.23 mm. Jabuticaba
cluster targets measure 26.07 and 30.24 mm. The cacao side view
shows a stalk and longitudinal ridges. The fig views show the
extended neck and rounded distal body. The original V1 recipe
still closes the green and ripe contact at x=442, y=865–869.
See `raw/realism/contact.png`. Unselected angles, including a pod
hidden behind a limb, remain with the trial cameras.

- All 32 tests selected by `foliage::bloom` passed. Before adjusting
  proximal expansion and socket flex, the new short-stalk test found
  vertices inside the limb. All skin vertices in the fixture now clear
  its tangent plane. Mesh checks require opposite directed edges,
  nondegenerate faces and positive volume, allowing the two concavities.
- Both guards passed. Shader parsing and validation, the shared HLSL
  mirror check, formatting and the streaming regression passed.
- `npm run build`, the local artifact ceilings and `npm run test:dist`
  passed, including all 33 package cases and the separate Three contract.
  The Wasm binding grew from 1,304,804 to 1,308,228 bytes against
  1,338,000. Three remains 15,925 bytes.
- The cockpit browser lacked WebGPU. The [headless check](live.mjs)
  used the repository's Chromium Vulkan flags on NVIDIA Ampere.
  An initial run promoted eight trees but produced black frames.
  Dawn diagnosed nonuniform control flow around a derivative after a
  second clay return. Shading now uses the original single clay return.
  The harness rejects WGSL warnings and a blank Forest frame.
  After `npm run render:build`, run the harness against the Vite site
  origin with `raw/realism/apple.json` as the second argument using
  the path from the repository root. Studio showed 16,065 foliage
  instances. Forest streamed eight trees through the worker, all
  eight promoted from mid to Hero. 72 sampled frames rendered promoted
  detail, ending with 120,274 foliage instances and 131 draws.
  No page or shader errors. See `live-studio.png` and `live-forest.png`.
- Repeated the [original digest and shader protocols](RESULT.md).
  All eleven shipped tree SHA-256 hashes and Ordinary matched eaac34859.
  Three paired Yoshino images matched exactly, both whole-tree seeds
  and the seed 1 close-up. Both compacted SPIR-V files measured
  113,136 bytes with SHA-256
  `c34074c9d4d8a08568aea260d2e8ef2f6ba456c1b09f5d251da8ba271b97039c`.
  The Hero control uses the same instance data, bindings and draws.
  Timing reports and control images are under `raw/realism-controls/raw/`.
- The earlier full local gate remains red on the seven unrelated
  [inherited GPU tests](RESULT.md#local-renderer-failures-on-both-commits).
  The host requested that their thresholds and tests remain unchanged.
  This follow-up ran focused checks and both guards locally.

## Dormant RTX timing

The 25 predeclared ABBA blocks used the same [timing protocol](timing.py)
as the original study. Run its dormant portion in a separate output
directory and add `--confirm` for blocks 6–25. The last three idle
prechecks read 1/4/8% and 10/8/8%. All 100 renderer reports were valid.

| Blocks | Base median ms | Head median ms | Change |
| --- | ---: | ---: | ---: |
| 1–5 | 2.15640 | 2.15615 | −0.01159% |
| 6–25 | 2.16370 | 2.16650 | +0.12941% |
| All | 2.16090 | 2.16375 | +0.13189% |

The aggregate misses the ≤0% target and exceeds the previously accepted
0.1% jitter allowance. Both binaries have samples above 2.3 ms in the
latter portion. The median of within-block differences between the
two candidate and two base averages was −0.10 µs. This diagnostic
does not replace the declared aggregate. No sample was removed.
Every run reported 5,858,629 triangles, 34,224 instances and 28 draws.
All 100 PNGs have SHA-256
`3248d6ce327fd87a1bae20031c44881ad0806029ef3ffab18955e646c36d339d`.
