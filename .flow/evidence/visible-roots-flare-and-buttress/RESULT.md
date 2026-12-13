# Visible Surface Roots, Flare Ridges, and Buttresses — Result

Spec: [visible-roots-flare-and-buttress.md](../../specs/visible-roots-flare-and-buttress.md)

## V6 — Trunk-into-roots azimuthal buttress sculpting

Daniel diagnosed the structural flaw remaining in v2–v5: v2's sculptural, undulating, forked roots were right, while the trunk looked like a circular tube attached to them; warping the roots onto that circular drum (`collar.wgsl`) was backwards. V6 keeps v2's root profiles, forking, and shipped preset values intact, removes the backwards root-side collar normal and bark projection warping, and sculpts the lower trunk cross-section directly from the tree's grown primary root collars (`pipeline/surface/buttress.rs`) across CPU (`tessellate.rs`), standalone GPU (`curve_walk.wgsl`, `curve_emit.wgsl`, `collar.wgsl`), and forest GPU (`forest/curve_arena/pack.rs`, `forest_curve.wgsl`, `forest/wire.rs` v3).

- **Azimuthal buttress ribs & recessed valleys:** Each primary lateral records `RootCollar { azimuth, presence, width_a, height_b }` aimed along its emerging plan-path direction (`d_collar + min(0.18 r0, 0.5 reach)`). `valley_flare_radius` smoothly transfers 92% of `flare_radius - 1` out of the uniform circular bell into root-aligned buttress ribs as `plate_eff = Σ(a_k b_k²) / r0³` rises from `0` to `0.60`, carving concave valleys between roots while staying identically `flare_radius` when `plate = 0`.
- **Smooth vertical & angular profile with exact analytical normals:** Trunk rings evaluate an $L_2$ soft-union of periodic von Mises rib lobes with a quadratic vertical envelope `(1 - clamp(y / rise, 0, 1))²` and exact analytical `∂M/∂θ` and `∂M/∂y` derivatives in `tube_vertex` on CPU and both GPU emitters. Standalone GPU carries up to 16 collars in `Config` uniform (720 B); forest GPU packs `N` collar slots plus one header slot in `points` directly before the trunk's `first.p0` under free segment bit `FLAG_TRUNK_COLLARS = 16` — zero new GPU storage buffers, zero extra per-point words, and zero extra slots on dormant trees.

### Visual inspection (12 RTX 3080 stills vs v2)

I rendered all twelve 1024×768 seed-1 RTX 3080 stills (4× MSAA, exact v2 cameras, serial device use) into `/tmp/telperion-gallery/roots-v6/` and inspected every single full-resolution image individually alongside v2. Each sheet pairs **v2 on the left with v6 on the right**:

- [Oak 120, grazing beech 120, Telperion and Laurelin](collar-v6-mature.jpg). On oak 120 the round drum skirt between the front-right and right roots is carved out into deep shadowed valleys while muscular buttress ribs flow directly into every lateral. Grazing beech 120 loses the wide bulging bell skirt; fluted pillars sweep into the long foreground fork and sinuous side roots. On both Telperion and Laurelin, the conspicuous smooth conical skirt between the front-right roots is gone — silver 7-lobe flutes and amber furrows flow seamlessly down into sculpted root buttresses.
- [Oak 10, oak 40, Norway spruce and ordinary](collar-v6-young.jpg). Oak 10 and oak 40 scale proportionally from delicate sapling flutes to deep mid-age oak buttresses. Norway spruce loses its flat circular cylinder base, splitting cleanly into spreading surface roots. Ordinary's smooth clay material makes the geometry unmistakable: the circular bell skirt is gone, replaced by sculpted buttress ribs flowing into each undulating root (an earlier cubic `(1 - t)³` + `0.95` amplitude trial left a small lip beside the curving front root on `ordinary` and `oak-120`; switching to quadratic `(1 - t)²` and `0.68` amplitude eliminated it cleanly).
- [Preset oak, beech, birch and date palm](collar-v6-presets.jpg). Close-up oak and beech show deep recessed valleys with v2's crisp local root bark restored. Silver birch shows a fluted white base with dark-tipped roots intact under the hanging foliage. The date palm PNG is **byte-identical** (`cmp -s`) to `/tmp/telperion-gallery/roots-v2/preset-date-palm-collar.png`.

### Verification

- **CPU/GPU parity on RTX 3080 (`telperion-render --test curve`):** 7/7 passed, including `trunk_buttress_rings_match_cpu_reference_on_device` (all 5 views on `oregon-white-oak` max gap `9.54e-7 m`, `telperion` max gap `4.41e-6 m`, normal cosine `1.000000`).
- **Forest GPU & wire codec:** `real_oak_gpu_tessellation_scales_continuously_with_distance_and_culls_behind` passed on RTX 3080; `forest::wire` 4/4 (incl. `tree_mesh_wire_round_trips_trunk_buttress_collars`) and `forest_pack_encodes_trunk_collars_and_is_dormant_without_roots` passed.
- **Core, scaling, dormancy, wind, Landscape, export, guards & Wasm:** `pipeline::roots` 13/13 (incl. sapling→mid→mature monotonic scaling, continuous `plate`/`count` walks, and exact `date-palm` dormancy), `pipeline::surface::curve::tessellate` 20/20 (incl. finite-difference analytical normal parity `dot > 0.999999` and unwarped root bark check), `pipeline::surface::parallel` 6/6, `pipeline::surface::attachment` 2/2, `colliders` 7/7, `catalogue_identity` 5/5, `parameter_reference` 2/2, `preset_values` 5/5, `telperion-core --no-default-features --lib` 160/160, `telperion-export` 16/16, `telperion-render` `wind` 17/17, `forest::landscape::stand` 18/18, `shader_tests` 4/4 (storage-buffer limit + WGSL validation), `generation_limit_guard` 2/2, `compile_size` 2/2, `cargo fmt --all --check`.
- **Wasm artifact:** `dist/telperion.wasm` = **993,829 bytes** (ceiling `1,338,000`, 344 KB headroom; +53,338 B over master `940,491`, named in PR `## Decisions`).

## V5 — v2 profiles with the v3 collar

Daniel selected the original undulating roots and forks with the softer trunk join. All shipped value files, catalogue identity pins and regenerated browser presets match `832357cd0` exactly. In `roots.rs` the only changes from v4 are the round height, vertical wave, phase-dependent descent and fork elevation. The v3 inset, 0.30 collar easing factor, finer station grid and bends between engulfed forks remain. No shader, normal, UV, foliage or terrain code changed in v5.

I compared every one of the twelve 1024×768 seed-1 RTX 3080 stills against v2 at full size. Capture used four samples per pixel and one GPU process at a time. Originals are in `/tmp/telperion-gallery/roots-v5/`. Each sheet pairs **v2 on the left with v5 on the right**.

- [Oak 120, grazing beech 120, Telperion and Laurelin](collar-v5-mature.jpg). Oak retains both large front roots, the small split and the left lateral. Its plates now continue over the old pointed shoulders. The grazing beech recovers its full front fork and thin curved neighbour. Both legendary trees keep their long branching ridges. The sharp triangular joins on the silver trunk blend into its flutes.
- [Oak 10, oak 40, Norway spruce and ordinary](collar-v5-young.jpg). The younger oak’s thin curves meet the stem with continuous markings. Oak 40 retains its front split. Spruce recovers the interleaved front tips and long right branch without the pale flat faces at the wall. Ordinary keeps its winding side branch. A soft highlight remains on its smooth front ridge.
- [Preset oak, beech, birch and date palm](collar-v5-presets.jpg). On the closer oak and beech, the previous bright noses merge into the marked trunk. Birch carries dark bars around the collar under the leaves. The palm PNG is byte-identical to v2.

The footprint and branching closely match v2. The finer sampling and eased inset mean this is not pixel identity. I saw no harsh cap breaking through the wall in the matched views. Grain still turns sharply within parts of the bend, particularly on the right sides of the silver and gold trees and the near beech fork. The more distant sides recover local detail. Several tips make pointed cuts at the soil line, as in v2.

### Profile and verification

At seed 1, the farthest primary crest estimates grew from 4.58 to 5.95 stem radii on oak 120, 5.99 to 8.02 on beech 120 and 5.30 to 7.35 on spruce relative to v4. The longest exposed fork on each active default preset reaches a station 49–67% along its own arc beyond the flare. These estimates use sample height plus vertical half-height before fluting. The new tests check contact at the lower extent, submerged ends, the phase-zero wave and the mid-dive height. [R12 and the R3 measurement](../../specs/visible-roots-flare-and-buttress.md#decision-context) explain the retired low-axis limits and the finer walk across a known station.

The 18 core tests, 12 catalogue, reference and value checks, both guards, formatting, two Wasm builds, three Vitest cases and package ceilings passed. The GPU oak, slope and wind checks passed locally. The separate CPU/device comparison hit the NVIDIA driver’s “Parent device is lost” twice during browser contention. The PR records its Actions result.

## V4 — longer roots on the v3 collar

Daniel preferred v2’s spread. The only production changes after `58a681653` are the seven active value files and their generated browser catalogue. They restore reach and forking from `832357cd0` and leave the v3 flare radii, contact projection, flank recovery and burial law intact. Palm remains dormant. The catalogue, interpolation and override digests follow the new numbers. No schema or revision changed.

| Preset | Buttress | Exposure | Reach | Forking | Longest primary, v3 → v4 | Forks beyond flare, v3 → v4 |
|---|---:|---:|---:|---:|---:|---:|
| Ordinary | 1.85 | 0.30 | 6.6 | 0.55 | 3.04 → 4.22 | 0 → 3 |
| Oregon white oak | 1.20 | 0.34 | 7.2 | 0.32 | 3.05 → 4.36 | 1 → 1 |
| European beech | 1.32 | 0.48 | 9.0 | 0.40 | 3.54 → 5.92 | 1 → 4 |
| Norway spruce | 0.70 | 0.40 | 8.4 | 0.58 | 3.45 → 5.30 | 1 → 6 |
| Silver birch | 0.55 | 0.20 | 6.5 | 0.36 | 3.25 → 3.92 | 0 → 1 |
| Telperion | 1.95 | 0.56 | 10.0 | 0.42 | 3.79 → 6.74 | 2 → 16 |
| Laurelin | 1.50 | 0.46 | 9.5 | 0.48 | 3.75 → 6.04 | 2 → 12 |

These seed-1 measurements use the shipped ages. From the skeleton, select samples with centre height plus vertical half-height above grade. The primary column gives the maximum horizontal distance from the stem axis in unflared stem radii. Count each fork with at least one such sample outside the nominal foot. These are estimates before ring orientation, fluting, overlap and camera occlusion. Oak 120 changes from 3.08 to 4.58 with three forks beyond the flare, beech 120 from 3.46 to 5.99 with seven. Both had zero such forks in v3.

The first beech trial at 0.50 moved the default-seed axis 0.116 local radii above grade beyond 2.4 stem radii. The R9 test now supplies the exact three v3 profiles and still checks every original limit. The new R11 regression checks the longer profiles, including fork axes, in units of flared base width. See [Decision Context](../../specs/visible-roots-flare-and-buttress.md#decision-context).

### Visual inspection and checks

I inspected each of the twelve seed-1 RTX 3080 stills in `/tmp/telperion-gallery/roots-v4/` at 1024×768, four samples per pixel, captured serially with the v3 cameras. [Matched v2, v3 and v4 columns](collar-v4-comparison.jpg) show oak 120, grazing beech 120, spruce, Telperion and Laurelin. [Other v4 views](collars-v4.jpg) show the young oaks and all eight presets.

- Oak 120’s front roots run out of frame again. Bark plates continue through the bend, with some compression on the front ridge. The low shoot is unchanged. The grazing beech has a long front-left arc and low side crests. Its foreground fork in v2 is now beneath the surface or out of view.
- The two younger oaks show a curved front root, with a side fork visible at 40 and on the closer preset oak. The beech preset has a more pronounced front split. Spruce has a split on the front and left, with dark plates across the collar. Several shallow soil intersections still look pointed.
- Ordinary’s smooth material shows a faint highlight over the front ridge and a small fork on the right. Birch has a low, narrow white root marked by dark bars under the hanging leaves. Palm retains the fibrous boot pattern and no woody laterals.
- Silver and amber buttresses carry their flutes out into curved, branching roots. The right ridges still stretch the pattern sideways inside the turn. Beyond it, local plates and streaks are distinct on the longer flanks. I saw no long stripe running the length of a lateral or gap beneath an exposed root. The exposed forks are shorter than in v2 because the v3 burial law still applies.

All 18 core, 12 catalogue, reference and value-file checks, three render library tests and one CPU/device parity check passed. Both guards, formatting, both Wasm builds, three Vitest tests and package ceilings passed. The previous local gate record below covers the driver limitation. The PR records v4 Actions and the review verdict.

## V3 follow-up — smaller bends and oak foliage

### Root contact

Daniel flagged a sharp line on young oak and spruce. The former material coordinate came from the small tube, even where the normal already followed the stem. On `a07d2cd6d` the new fixture failed with `scale 0.06: bark at contact was 0.12, 0, 0.006`. At that contact the trunk has height 0.012 m, angle π/2 and radius 0.054 m. The fixture in `93fed05b7` now passes at 6, 24 and 66 cm. The root tube carries the stem’s azimuth and bark maturity through the bend. Subtracting distance from the sloping wall stretched plates on oak 120 in the first trial. Starting radial travel at the foot preserves the plates higher on the stem.

The old 5 cm grid skipped most of the bend on oak 10. Extra samples tied to reach broke the extreme biomass test, and a fixed number of additional stations still left a 0.729-radius gap on one short root. The final fixed plan uses 1 cm intervals near the seed, then 2.5 cm and the prior coarser intervals. The oak test now verifies spacing of at most one fifth of a stem radius across the bend, in addition to the existing plan and growth checks. The newborn-root, short-reach, biomass and 5 mm export checks retain their original tolerances. This changes sampled root geometry without changing the trunk, presets, collar normals or foliage.

Round six found that the first projection stayed active on the outer faces. The new flank test failed on `9bd046049` with bark radius 0.4 m on a 0.05 m tube. It now checks local radius, a 45° turn between vertically separated samples and 5 cm of independent longitudinal travel. The built oak fixture checks the trunk’s frame. Narrow blends squeezed the plates into a stripe, especially across the front of the mature oak. The final transition blends arc distances over 0.75 foot radii and restores the root's own bark scale beyond that band. The grain can still turn across the front of a strongly fluted root.

### Final close-ups and checks

[Original v3 at left, revised v3 at right](collar-v3-small.jpg) shows oak 10, oak 40, Norway spruce, silver birch and ordinary. I checked all twelve full-resolution images individually again after the round-six correction on the RTX 3080 with four samples per pixel and serial device use. The final files are in `/tmp/telperion-gallery/roots-v3/`. [V2 to final v3](collar-v3-comparison.jpg) and [the remaining views](collars-v3.jpg) use the same cameras and seed 1.

- The young oaks and spruce now carry the dark plate pattern across the bend. Spruce keeps a short, crooked front crest. The preset oak repeats the age-40 form from closer in. On birch, the formerly near-white side roots continue the stem’s dark markings, visible through the foliage. Ordinary shows a rounded rise with a faint highlight where the front ridge leaves the wall.
- The mature oak and both beeches keep a broad, low sweep. The front ridge on oak 120 no longer shows the conspicuous stretched patch seen in the first projection trial. Palm keeps its original fibrous base without woody laterals.
- The silver and amber flutes remain prominent. On these strongly fluted trees some texture bends sideways at the right ridge and the soil cuts can still look pointed. The surfaces still overlap. There is no claim of a welded mesh.
- The 17 core checks, 12 catalogue/reference/preset checks, 3 render library checks and the CPU/device curve comparison passed. The latter now checks root bark coordinates to 1 mm along and around. Both guards, formatting, both Wasm builds, package ceilings and 3 Vitest checks passed. See the earlier gate record below and the PR for final Actions.

### Leaves on the front of the oak

[Master and the original v3, side by side](oak-leaf-origin.jpg) show age 120 at seed 1 above and 1001 below. The gallery command used seed 1. The front cluster is visible on master (`bd4f37652`) at that seed. Seed 1001 has different low shoots. Camera target height is relative to the tree bounds, so vertical framing differs slightly.

Using `pipeline::build` with motion and drawn outputs in separate master and branch builds, I compared all 16 float words of every leaf instance matrix by index. All 235,628 matrices for seed 1 and 215,678 for 1001 matched byte for byte on the final code. Run indices differ after sorting. A four-leaf shoot from height 0.669 m to 0.373 m was run 23604 on master and 23647 here, with identical endpoints. Across the 9 and 7 root runs respectively, zero leaves had a root owner and zero shoots had a root parent. The motion test checks both properties on an oak with leaves. Any change to those shoots belongs to separate crown work.

## Earlier V3 — lower crests and a descending collar

Daniel found that v2 still looked like separate tubes resting on the ground.
[Matched v2 and v3 close-ups](collar-v3-comparison.jpg) show oak 120, grazing beech 120, ordinary and Telperion. V2 is on the left.
[Remaining views and preset comparisons](collars-v3.jpg) show oak 10 and 40, ordinary and oak, beech and spruce, birch and palm, Telperion and Laurelin.

### Diagnosis and correction

On v2, the ordinary fixture failed the new regression in `b745fb253` with `Ordinary: initial descent -0.243, outside axis 0.413 radii above ground`. The first step actually rose. Two inset stations now turn steeply down inside the stem along the primary's own plan. Root ridges follow the seeded azimuths. The trunk keeps its authored flute pattern. Both GPU tessellators and the CPU reference blend only the root side of the contact within one local root radius of the lower stem wall. Geometry still uses separate overlapping sweeps. The existing ring record has room for the taper and foot radius without any change to the buffer layout.

The round axis moves from −1 to +0.4 radii over the exposure range. Per-root variation now finishes the dive by 70% of reach, before tip taper starts. Forks inherit the buried fraction and enter earlier. Earlier trials left long exposed forks or stretched the bark by constraining the bend. The final pass preserves the crest-distance calculation and shortens both the lateral and its visible fraction on all seven woody presets. The palm retains zero plate.

### Initial v3 inspection

I rendered the initial v3 geometry at `007448b08` and examined each of the twelve 1024 × 768 PNGs now saved under `/tmp/telperion-gallery/roots-v3-initial/` individually. The same cameras, ages, RTX 3080 and serial four-sample setup as v2 keep the comparisons direct.

- Oak 10 and 40 show a small foot and short crests. The mature oak keeps a substantial front ridge and bark plates across the turn. At grazing height the beech loses the high arch and long fork across the foreground.
- Ordinary has a short rounded front crest and subdued side ridges. The preset oak retains the heavier collar. Beech and spruce show short side extensions. Birch foliage partly covers the pale roots. The palm has no woody laterals.
- Telperion keeps broad silver flutes and Laurelin retains amber furrows. The bases remain wider than those of the natural trees.
- Limits remain visible at this distance. Texture phase can change at the overlap, especially on the pale birch, the front of Telperion and the right of the grazing beech. Some oblique cuts through soil still make pointed outlines. The taper and end caps are below grade.

### Checks

The new regression passes for ordinary, oak and beech. It requires initial downward tangent above 0.8, visible crests, and primary axes at or below grade beyond 2.4 stem radii. An intermediate age comparison caught 11 mm of plan drift after a fork was engulfed. Retaining the grid bends there restored the original tolerance. The terrain callback test checks the displacement of every station to 1e−9 m. The Landscape test found an inset ring 5.27 cm above the terrain on Ridge tree 10011. The 3 cm limit still holds for all exposed rings. Only the first two rings may instead prove that every vertex lies inside the trunk mesh, using a conservative projection against all its side strips at that height.

Formatting and both guards passed. Fifteen focused core checks, five catalogue tests, two reference tests, five preset checks, three render checks (wind, slope and GPU oak), and three Vitest checks (presets and Landscape tour) passed. Both Wasm builds completed. The v3 local gate passed package budgets, 356 Node tests and 159 core tests without geometry. Of the 60 prior failures and new checks nextest selected, 13 passed and 47 encountered NVIDIA device errors. I reran the 46 single-device failures separately and all 46 passed. The multi-device test still failed locally. See the draft PR for Actions on the final revision.

Main Claude (Opus 5.5) returned SHIP in rounds three and four. Its third-round nit reproduced on a downhill sample with normal x = 0.525731 instead of zero, outside the foot. Both GPU paths and the CPU now hold the wall radius constant below grade. The fourth review closed that finding on `a72eb3fbe`, with zero open or declined findings.
The first v3 Actions run passed 12/13 jobs, including all 429 render and tune tests. The 5 mm coarse wood test on `ce7bf1af9` failed with `InvalidInput("coarse wood error below tessellation precision")`. The second inset ring needed 463.44 sides because its height saturated the oval at 32:1. Shrinking the radii alone made the 2 cm case fail too. The correction bases the turn on buried depth and retains the collar section inside the stem up to 0.8 stem radii. The unchanged 5 mm, watertightness and precision-refusal tests passed. This keeps the 384-side precision limit. All twelve stills were refreshed after this correction. Round five returned SHIP with no open findings on `007448b08`. The complete binary diff was byte-identical across the clean rebase onto `bd4f37652` (PR #208), where that commit is `1762dee66` before this evidence refresh.

## Historical v2 polish on master 62a2f94b2

[Before on the left, after on the right](collar-comparison.jpg) shows oak 120, beech 120, ordinary and oak 40 in that order.
[Fresh close-ups](collars-v2.jpg) pair oak 10 and 40, ordinary and oak, beech and spruce, birch and palm, then Telperion and Laurelin.

### What changed

- The first bend used centreline length for bark even when the outer surface travelled much farther. On the rebased oak the regression test failed with `crest stretch 3.729x`. The sweep now takes the longer of the dorsal and axial chords for each bark increment. The same test passes with the maximum within 1% of unity. This checks station distances, not every interpolated texel.
- The profile eases the drop in relative height as the root leaves the stem. A trial normal override flattened the exposed sides under directional light. The final sweeps retain their own normals. The dark oak band strengthened when the flare grew, then disappeared when the shader faded socket cavity shading near the foot. This is a near-ground lighting change for standalone wood, including dormant families.
- Fixed spatial bends begin sooner, widen with distance and keep the same plan at different ages. Seeded variation moves the soil entry along each run. Early burial exposed detached forks in an intermediate beech render. Child sections now inherit their parent's relative burial and the fork test checks it alongside the original split and area tolerances.
- The root rows append at 449–455 after the three new master rows. The seven woody presets have their own calibration. Date palm retains its zero plate. Neither legend borrows beech's form or bark. No new buffers, point words or species dispatch. The terrain callback and Landscape retraction are unchanged from the foundation.

### Visual inspection

I inspected all twelve final stills individually. Oak 120 keeps bark plates across the bend and loses the dark ring and striped caps. The grazing beech has broad ridges that divide into lower, sinuous runs. The young oak and ordinary show unequal exposed lengths, bends and partial burial. Some outer soil intersections still taper to a fine point, particularly at the right of oak 40. The plain ordinary material makes the boundary between overlapping sweeps easier to see. This is a blend of swept sections, not a welded mesh. Spruce has shallow spreading laterals. Drooping foliage partly obscures the smaller birch flare. Palm has no lateral plate. Pale flutes and amber furrows continue into distinct root fans, with some angular highlights on Telperion.

### Capture recipe

Native `telperion-render` example `headless`, RTX 3080, 4× MSAA, 1024×768, seed 1, no figure, FOV 38°. Each process ended before the next began. PNGs in `/tmp/telperion-gallery/roots-v2/`. The original gallery remains under `roots/`. Oak ages use family overrides of 10, 40 and 120, azimuth 115°, elevation 22°, target height 0.03 and respective distances 1.4, 3.9 and 5.8. Beech 120 uses 135°, 9°, 0.02 and 5.5. Presets use their shipped ages, 115°, 20°, 0.025 and distance 3.25 except ordinary 2.9 and the legends 8.5. The younger views move closer for inspection. Only mature oak and grazing beech in the comparison retain the exact original cameras.

### Verification

On the polished branch the root suite passed 9/9, catalogue identity 5/5, parameter reference 2/2 and preset values 5/5. Both the wind and 3 cm Landscape slope tests passed. Preset and Landscape tour Vitest passed 3/3. Formatting and both guards passed. The normal override and its temporary denominator classification were removed together.

The first full gate on the rebased branch passed package budgets, all 356 Node tests across 41 files, and 159 core tests without geometry. Of 1,041 nextest cases, 983 passed. One sweep still treated flare falloff as a constant. The ordinary preset now varies it, so the parameter walk includes it and the focused sweep passed. The other 57 failures were render-device refusals during Vulkan device contention. The desk's browser could not acquire WebGPU and the headless Landscape runner reported `vkCreateDevice` failure. Those attempts are inconclusive. See the draft's checks and description for verification after the fixes.

Main Claude (Opus 5.5) reviewed the polish independently in three lenses. The second round returned SHIP on `98fdae7e5` with no open findings. The fixes retained swept normals, corrected how reach and the easing law are described and reused the traced distances. The initial review also prompted a check of the standalone contact fade on dormant wood.

## Historical foundation through 34abaebc1

The following measurements, metadata, captures, gate and review describe the pre-rebase implementation only.

Implemented collar-driven, space-locked surface roots, flare ridges, and plank buttresses as seven continuous `/traits/roots/*` tree-space rows (wire IDs 446–452, linear blend, dormant at `plate = 0`), flowing through `Tree::roots` into the single `surface::Curve` / `surface::build` wood pipeline with zero new GPU buffers, zero extra per-point words, and zero species branches.

## Measured Deltas (seed 1, calibrated vs `plate = 0`)

| Case | Base curve pts | With roots | Curve Δ | Base tris | With roots tris | Tris Δ | Base ms (Wasm) | Roots ms (Wasm) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `ordinary` | 19,481 | 19,699 | +218 (+1.12%) | 306,826 | 320,946 | +14,120 (+4.60%) | 94.8 | 86.1 |
| `oregon-white-oak` (40) | 19,899 | 20,189 | +290 (+1.46%) | 325,106 | 338,556 | +13,450 (+4.14%) | 68.7 | 59.4 |
| `european-beech` (40) | 58,225 | 58,902 | +677 (+1.16%) | 913,874 | 944,464 | +30,590 (+3.35%) | 131.4 | 133.4 |
| `silver-birch` | 44,037 | 44,266 | +229 (+0.52%) | 660,682 | 670,058 | +9,376 (+1.42%) | 87.5 | 87.2 |
| `norway-spruce` | 128,284 | 128,506 | +222 (+0.17%) | 1,744,284 | 1,754,322 | +10,038 (+0.58%) | 219.6 | 207.6 |
| `date-palm` (`plate = 0`) | 7,626 | 7,626 | +0 (0.00%) | 305,040 | 305,040 | +0 (0.00%) | 20.5 | 21.6 |
| `telperion` | 232,936 | 237,992 | +5,056 (+2.17%) | 5,296,844 | 5,367,312 | +70,468 (+1.33%) | 1,085.6 | 1,070.8 |
| `laurelin` | 225,387 | 230,285 | +4,898 (+2.17%) | 5,122,128 | 5,191,262 | +69,134 (+1.35%) | 984.7 | 1,066.0 |
| `oregon-white-oak` (120) | 198,168 | 198,963 | +795 (+0.40%) | 3,253,584 | 3,270,432 | +16,848 (+0.52%) | 1,695.7 | 1,428.8 |
| `european-beech` (120) | 387,361 | 389,606 | +2,245 (+0.58%) | 6,221,598 | 6,268,554 | +46,956 (+0.75%) | 2,752.1 | 2,750.7 |

## Artifact Budgets (`node scripts/artifact-budgets.mjs`)

- `dist/telperion.wasm`: **985,380 bytes** (ceiling 1,338,000; 352 KB headroom)
- `dist/telperion.js`: **2,461 bytes** (ceiling 200,000)
- `dist/presets.js`: **89,516 bytes** (ceiling 200,000)
- `dist/field.js`: **1,269 bytes** (ceiling 16,000)
- `dist/voxelize.js`: **4,573 bytes** (ceiling 16,000)
- Growth path (`field.js`, `core.js`, `voxelize.js`, `telperion.wasm`): **289,042 Brotli bytes** (996,995 raw)

## Visual Evidence

Rendered natively on NVIDIA GeForce RTX 3080 (4x MSAA) with `crates/telperion-render/examples/headless.rs` and visually inspected:

- [roots-hero-sheet.jpg](roots-hero-sheet.jpg): Oak age 120 collar close-up, Beech age 120 ground-level grazing view, and Oak age 10 -> 40 -> 120 space-locked growth progression.
- [roots-presets-sheet.jpg](roots-presets-sheet.jpg): All 8 shipped preset collars (`ordinary`, `oregon-white-oak`, `european-beech`, `silver-birch`, `norway-spruce`, `date-palm` dormant at `plate = 0`, `telperion`, `laurelin`).
- Raw full-resolution PNGs sit in ignored `raw/`; hero stills and sheets are also copied to `/tmp/telperion-gallery/roots/`.

Visual QA catches resolved during iteration:
1. Forked secondary roots initially inherited parent ridge height, compressing smaller children through `root_oval_load` into thin vertical fins; fixed by computing each fork's elevation from its own `(a_child, b_child)` with rounder secondary aspect.
2. Ring 0 anchor moved to `0.05 * r0` with an intermediate `0.48 * r0` collar sweep so no start-cap pokes out of the tapering trunk wall.
3. Parent post-fork area conservation now ramps smoothly across the fork shoulder instead of stair-stepping in one ring, and `child_reach` scales by fork presence `p_f` so newly emerging forks never stretch into thin needles.
4. Multi-scale space-locked sinuosity and per-root reach variation break symmetrical starburst silhouettes while preserving exact age-10 -> 40 -> 120 prefix locking.

## Verification & Gate (`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` on `01a94b556`)

- `cargo fmt --all --check`: passed.
- `package` (22 s): **GREEN** (`dist/telperion.wasm` 985,380 B <= 1,338,000 B; growth path 289,042 Brotli B).
- `rust-core` (incl. `pipeline::roots::tests` 8/8, `colliders::tests` 7/7, `generation_limit_guard` 2/2, `catalogue_identity` 5/5, `parameter_reference` 2/2, `preset_values` 5/5, and `--no-default-features` 152/152 in 86 s): **GREEN**.
- `rust-wasm` (incl. `telperion-export` GLB/rig/collider roundtrips 16/16): **GREEN**.
- `rust-tune`: **GREEN**.
- `node` (40/40 Vitest files, 334/334 tests + `tsc --noEmit`, 135 s): **GREEN**.
- `rust-render` (test pool 284 s vs 1,560 s budget): 10/1,032 workspace tests failed locally — all 10 due to NVIDIA driver `620.85.02` concurrent GPU device refusal (`Parent device is lost`):
  - `telperion-render`: `forest::streaming::tests::prewarmed_sapling_glides_only_when_full_packing_ends`
  - `bark_detail`: `relief_moves_the_light_while_every_wood_mesh_byte_holds`
  - `bark_occlusion`: `the_darkened_side_of_a_furrow_follows_the_sun`, `the_row_at_zero_leaves_the_frame_exactly_as_it_was`
  - `bark_resolution`: `grazing_trunks_agree_with_a_box_reduction_at_half_resolution`
  - `bark_structure_colour`: `each_structure_colour_row_changes_the_picture_and_moves_no_wood`
  - `shadow`: `every_preset_has_default_casters_fixed_under_orbit_and_row_changes`
  - `smooth_bark`: `each_smooth_layer_changes_the_close_up_and_moves_no_wood`, `the_smooth_barks_hold_the_resolution_and_redraw_contracts`
  - `concurrent_request`: `devices_asked_for_at_once_all_arrive`
  - All root, wind, Landscape slope retraction, WGSL shader validation, and `compile_size` tests in `telperion-render` passed (12/12). GitHub CI `render` will verify full `rust-render` on push.

## Independent Cross-Family Review (`codex/gpt-6.3-astra`)

- `Flow-Review: f704e90e1448f4a2221d2ba3cf6ce936c1eaf89b NEEDS_WORK round=1 by=codex/gpt-6.3-astra family=other lenses=3/3 declined=-`
- `Flow-Review: a529cd3bed6a7b1170048d44c9c7ad166756fc9c NEEDS_WORK round=2 by=codex/gpt-6.3-astra family=other lenses=1/1 declined=-`
- `Flow-Review: 174009e7b23b206ee44f5eeb6a956e92a66e16a1 NEEDS_WORK round=3 by=codex/gpt-6.3-astra family=other lenses=1/1 declined=-`
- `Flow-Review: d147f5d51a675e2506300c0bac1b331a237c1ffe NEEDS_WORK round=4 by=codex/gpt-6.3-astra family=other lenses=1/1 declined=-`
- `Flow-Review: 01a94b556c5ac4f29679a28ce3ba26748e2cd3f6 SHIP round=5 by=codex/gpt-6.3-astra family=other lenses=1/1 declined=-`
