# Adventitious aerial roots • phase 1 audit

17 Dec 2026, base `eaac34859fa7c1b10d593ec9c22a5c5f1f67d63d`. Main Codex, gpt-6.3-astra high, selected by the operator. The host initially approved wires 406–408 on the audit base. After #273 and #277 merged, the host reassigned these three rows to 408–410.

## Follow-up to the original draft

Daniel identified a pointed palm stem foot. The [rosette correction and paired close-ups](../rosette-stem-foot/RESULT.md) cover both Screwpine studies and the shipped Date Palm. The original measurements below predate that change. [ROOTS.jpg](ROOTS.jpg) and [AGES.jpg](AGES.jpg) were recaptured with the correction on both sides. The first two rows keep the original audit recipe. Rows 3 and 4 use the shipped palm’s plate of zero on both sides to isolate the stilts, as approved by the host. The [full-plate stress case](../rosette-stem-foot/RESULT.md#rtx-3080-views) remains documented separately.

## Previous measurements

The host's `species-500-gap-audit/RESULT.md` ranks elevated root origins fourth, effort L. Its 18/500 is a coverage estimate. The report describes 30 targets, including alternate trials. I matched its findings to the same worktree's `raw/cases.json` and `raw/metrics` at this base. All below used seed 1, plate 1, exposure 1 and cambial fluting 1. Runs include forks.

| Probe | Starting preset and age | Runs | Reported limit |
|---|---|---:|---|
| 1 Banyan | Oregon white oak 28 | 14 | Broad head, all support at collar |
| 2 Red mangrove | European beech 19 | 21 | At buttress 30, reach 40 and sinuosity 1.5, fins at grade, no arch |
| 3 Strangler fig | Oregon white oak 25 | 16 | Basitony 1, 28 relief sites, 30 fillets, solid stool without returning roots or fused hollow sleeve |
| 8 / 8a Bald cypress | Norway spruce 24 | 46 / 134 | Raising count 9→16, buttress 9→30 and reach 20→40 with forking 3 adds grounded wood without knees |
| 13 / 13a Screwpine | Date palm 18 / 11 | 12 / 12 | Neither the 120° rosette nor the 137.5° sword crown has props. The latter hides roots under its foot |

## Source inspection

Paths relative to `crates/telperion-core/src/` at the base.

- `pipeline/grow/convert.rs:584–614,1045–1065` has segment birth, order, lineage and node mapping before root layout on the scaled, posed tree. Sample one biological segment independently of the number of rendered subdivisions.
- `pipeline/roots.rs:308–338,771–940` dives to −2.25 radii and gates all roots on plate, count and reach. Its biomass fit counts parentless runs as collar primaries. `tree/roots.rs` can name a parent root only. `pipeline/surface/buttress.rs:46–118` derives the flare from primary collars, with a finite descriptor array specific to those ribs.
- `pipeline/surface/rings.rs:481–552` already sweeps every root sample. `surface/curve.rs:273–338` under that pipeline maps primary roots to the trunk and only visits shoot paths for fillets. Its tissue lookup assumes every fillet has a shoot path. `surface/curve/fillet.rs:233–263` excludes roots and expects the child's first along-distance on the bearer, with support fading in above 25 mm radius.
- `roots_volume`, `surface/section.rs`, the curve error ladder and both GPU emitters use the surface-root oval. At y ≥ r its inferred half-width is r/32. A separate section designation is needed for round elevated runs while retaining below-grade emission. `motion.rs` and `wind/rig.rs` use root identity for compliance and trunk attachment. Both endpoints need verification under motion.

Only proposal and evidence changed. Phase 1 skips implementation review under the repository's evidence-only rule. The requested implementation review remains pending.

## Development checks

The branch adds three continuous traits to the existing grower and keeps the roots in the existing side table and wood sweep. The active grower preserves young segment endpoints so annual creep can move a socket without dragging an established foot. The [matched dormant digests](DORMANCY.md) cover native output and Hero stills. Catalogue names, bounds and defaults change as intended. All eight catalogue identity checks passed with the four metadata digests updated.

Initial focused run on the RTX 3080 passed seven tests covering flat and sloped ground, allocation, wind, CPU vs Hero fillets, Forest packing and emission, and streaming eight trees. Maximum vertex difference was 0.00000381 m, minimum normal dot 1.000000 as printed. The Wasm plate-zero and wind test passed. The first shared-machine ABBA compared median total frame times of 2.24925 to 2.20605 ms for Hero and 2.824 to 3.295 ms for Forest. A GPU load spike of 87% between runs and visible contention in the wide views warrant an isolated measurement. This first run fails the Forest limit.

## Review corrections and visual proof

17 Dec 2026. The palm establishment law now lowers both the stem and its birth frame. Height above soil scales monotonically to the current socket and the age-independent launch distance follows extension vigour and stem inclination. A contact station stays in the sample list and the taper is confined to the final burial length at maturity. Only grounded props take a passive copy of their bearer’s pose. This preserves twig motion on the original limb and avoids moving a daughter collar away from it. Detachment releases the pin. Seven focused core tests passed, including the age 22–24 oak foot check, first soil crossing on the age-11 palm, a 0.01-year contact walk, 11 settings per parameter on beech, old JSON defaults, root volume and wind isolation. Three Forest tests passed including eight streaming trees and the round-section check. The earlier Hero check hit the packed two-chart bark representation on the new palm socket. Decode the child chart before testing its arc and along distances with the same 1 mm bounds.

- [RTX pairs](ROOTS.jpg) show before on the left and enabled on the right. Rows are 1 seed 7, 2 seed 1 bare, 13 seed 7 bare and 13a seed 1. Within each pair, only the three new rows change. In catalogue order use (1,1,1), (1,0.48,0.23), (1,0.52,0.36), (1,0.52,0.36). Whole and bare 1024-square pairs for seeds 1 and 7 remain in raw/before and raw/after, named by probe and seed. Bare cameras use target height 0.22, distance 7 m for 1/2 or 5 m for 13/13a, elevation 3°. Vertical, widely spaced supports hang below the oak crown. Open arches spread to either side of the beech. Palm supports vary in number and girth with seed and are asymmetric in the young 13a case. The original crown, trunk taper and leaf bases remain conspicuous. These are root probes, not new presets.
- [No surface plate](AGES.jpg) walks 13a at ages 3, 5, 7, 9, 11 and 15, then 1 at 15, 20, 24 and 28, seed 1. Read left to right. Thin suspended strands and grounded supports coexist. [Controls](CONTROLS.jpg) show European beech and Oregon white oak before (top) and after (bottom), unchanged.
- [Live views](LIVE.jpg) show the age-19 probe 2 in Studio, Grove’s eight-tree default and eight 13a variants in the WebGPU renderer with wind. MergeFoundry’s browser lacked a hardware adapter. Headless Chromium on Vulkan reported NVIDIA Ampere, non-fallback, at 1280 × 900. Eight real addTreeStreaming calls, seeds 1–8, yielded 257–629 wood points per tree. Over 90 frames the camera moved from 8 mid to 8 far and back to 8 mid. No page, console or HTTP errors. The Unreal material does not read the new pin height and can slide in wind. The C header and Unreal documentation state that limitation, outside the requested CPU, Hero, Forest and Wasm paths.

The corrected Hero readback compared 39,243 vertices, 70,824 tube triangles and 3,500 ribbon triangles. Maximum position difference 3.81 × 10⁻⁶ m, minimum normal dot 1.000000 as printed, bark arc and length within 1 mm. All 11 native and PNG pairs and both control close-ups still match. The historical space_hash example mentioned in the retention guide is absent from this base. These branch-to-base digests use the available artifact_digest example. [GPU protocol and results](GPU.md).

## Passive support and size checks

The solver clears the bend and velocity of grounded passive supports when it copies their bearer. The strike test checks that the tree returns to sleep in calm air. Foliage and blossom shaders use the unpinned bearer directly. With these changes, all eleven native and Hero results and the grazing controls still match the table above.

The first full gate stopped on the Wasm ceiling. A shared flat-ground callback reduces the three compiled copies of build_with_reach_scale to one. The packaged main module is 1,327,646 bytes, down from 1,372,471, with 10,354 bytes left below the unchanged ceiling. The base measured 1,311,582 bytes.

On the corrected build all seven focused core tests passed, including the strike and settle check. Both generation-limit tests and both shader compilation-size tests passed. The repeated Vulkan browser check showed 8 mid → 8 far → 8 mid in wind and no errors. The full 12-entry Wasm and Forest comparisons, including the hidden control, repeated byte-for-byte.

## Full gate

On 668438dba the two-thread full gate passed packaging and ran 1,304 tests in 504 s. 1,296 passed, 8 failed and 57 were skipped. The preset walk failure listed precisely the three new unchanged rows. Registering those paths in the exact held set fixed the failure, verified separately on a76827371. No threshold or assertion changed. The seven remaining GPU failures match the [prior local gate](../trunk-contact-bands-and-collar-polish/RESULT.md#local-gate).

| Renderer check | Branch |
|---|---|
| Grazing oak bark | Mean 2.965222, p95 12.75 |
| Felled log | 0 left, 350 right |
| Close view foliage | 62,438 demand |
| Mid trees | 15 draw calls |
| Lower lobe | 0.82 |
| Oak prefix | 0.06320 vs 0.04407 |
| Thinned crown | 0.0512 vs 0.0395 |

Each of those seven tests also failed with the same reported numbers in an isolated archive of eaac34859, using cargo test --profile ci -p telperion-render with the six affected targets and seven filters, serially under the same heavy wrapper. The full local gate remains red. Changing those fixtures or altering dormant images would conflict with the requested scope. The 182 tests without geometry, 664 Node tests in 60 files, typecheck and packaging all passed.

## Red Mangrove upper-right strand

The fine arch in row 2 of ROOTS.jpg is a real hanging root in probe 2, seed 1, age 19. It is still above soil. To trace it, rebuild the exact after/2-1-bare.json overlay on European beech. Project Tree::roots sample centres through the bare camera (7 m distance, 3° elevation, target height 0.22) and compare them with the centres in the drawn wood curve. The diagnostic render matches the original 1024-square PNG byte for byte (SHA-256 `4c48ea3d4c1869a3d0e454d7134ebb73ee68f63f73b66fb495f313c4ea6b13af`).

Root 31 attaches to non-stem edge 158 at fraction 0.090706, with zero measured socket error. It starts 3.467 m up with radius 1.65 mm. At low gravitropism (0.23) it rises 76 mm during emergence, crests at 3.543 m after 0.750 m of extension, then descends at every remaining sample. Its tip is 0.608 m above soil after 4.700 m of extension and tapers to 0.083 mm radius. Socket, crest and tip project to approximately (316,112), (464,104) and (873,670) pixels from the top left. All 75 input centres match the 75 points of aerial curve run 5264 exactly. The projection explains the wide sweep and the wood surface adds no spline overshoot.

## Performance qualification

The [final stationary comparison](GPU.md#final-stationary-comparison) was nonpositive for Hero and every Forest view. The monitored moving-camera ABBA also passed. Including its reverse block with the [clean replacement](GPU.md#replacement-for-the-reverse-block) gives +0.3648% for forced all-Hero, +0.0927% for tiered Forest and −0.5458% for tiered with wind. The wider moving-camera series therefore leaves the strict zero-regression claim unresolved.

## Round 3 review and owner decision

On 17 Dec 2026 the host ran round 3 on `c955c134a19638ff69971eead466ddeebe0c17e6` with Piniburger (`gemini-4-neon`). The reviewer closed S7 (passive supports settle after a strike) and S8 (Wasm 1,327,646 bytes below the 1,338,000-byte ceiling). The review found no code blockers or should-fix defects across correctness, contracts and integration.

**NEEDS_HUMAN** applies solely to S6. All 11 stationary workloads passed, including Hero −1.07% and tiered Forest −0.48%. Moving ABBA passed at −1.47%, −0.24% and −0.60%. With BAAB included, wind passed at −0.5458%. Tiered Forest increased by 3.5 µs (+0.0927%, surfacing unchanged), and forced all-Hero by 19 µs (+0.3648%, surfacing +0.5 µs). The reviewer judged these differences within run-to-run variation. Daniel must decide before merge whether to accept them under the zero-regression requirement. The host requested a draft with this decision open. No SHIP verdict was issued.

Flow-Review: c955c134a19638ff69971eead466ddeebe0c17e6 NEEDS_HUMAN round=3 by=google/gemini-4-neon family=other lenses=1/1 declined=-

## Integration with branch rosettes and secondary rachises

On 17 Dec 2026 the host requested a rebase onto `03cec2999ff5ef36c91cd64a821b8e6edc59381b`. The canopy rows `branchRosette` and `pinnaContinuation` remain at wires 406 and 407. The three root rows now occupy 408–410 with validation ranks 7–9 in their own group. The wood detail filter marks aerial bearers, then walks the same parent links for those bearers, branch crowns and pinned shoots. No shader or collar rule was changed for the integration.

Regeneration with `TELPERION_WRITE_REFERENCE=1` added only the three root rows to the parameter reference. Removing their three default values from each of the 12 generated families left exactly the corresponding master entry. All eight refreshed catalogue identity checks passed. Both guards, six branch-rosette tests, two reference checks, 50 focused core tests including the pinna tests and preset sweep, three Forest tests and the Hero comparison passed under the two-thread heavy wrapper. Hero still measured 39,474 vertices, maximum gap 3.81 × 10⁻⁶ m and minimum normal cosine 1.000000. The packaged Wasm using the new linker flags measured 1,325,478 bytes against the unchanged 1,338,000-byte ceiling. All package budgets passed.

The branch-crown support regression passed with coarse wood filtering over winter. All 668 Node tests in 60 files and TypeScript typechecking passed. The rebase used the requested focused checks. The seven previously reproduced local renderer failures remain recorded above.
