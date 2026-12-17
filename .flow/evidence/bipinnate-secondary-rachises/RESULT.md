# Bipinnate secondary rachises

[RTX comparison](RANKS.jpg) · [Axis correction and dormant controls](../pinna-axis-continuity/RESULT.md) · [Earlier verification](#verification-before-independent-visual-review)

**17 Dec 2026 follow-up.** Independent review identified gaps at both ends of the fern axis and a missing zero-share palmate control. The new comparison sheet includes the corrected 15z. The updated leaf counts are 340 triangles for 15 and 228 for 15z, with 7,424 sites and the same active draw counts as below. All ten active leaf scans have zero blank interior rows. Four dormant palmate pairs and a shipped date-palm pair match the base PNGs byte for byte. The measurements below document the earlier revisions.

## Rebase onto 50534dbc5 · 17 Dec 2026

PR #273 took wire 406 and rosette validation rank 30. The host assigned `pinnaContinuation` wire 407. Its validation rank is 31. Both rows default to zero. There are 405 live rows, with 13–15 retired. The sweep holds both dormant rows. The original wire assignments and captures below refer to the pre-rebase build.

Compared the rebased source patch with the patch up to `42244be48`. Apart from the catalogue test totals, the only core source differences were the two rank assignments. Regenerated the browser and documentation references with `TELPERION_WRITE_REFERENCE=1`. Removing the 12 added zero defaults reproduces the base preset file byte for byte. Re-pinned the four family, walk, override and refusal digests for the added row. No changes to geometry or rendering in this rebase.

Focused checks under `telperion-heavy 8 --threads 2` passed on the rebased source. The catalogue, pinna and parameter filters passed 14, 12 and 5 tests respectively, including the sweep and frozen values. Catalogue identity passed 8/8, parameter reference 2/2 and both guards passed with two tests each. Formatting, TypeScript and all 667 npm tests in 60 files passed. The full local gate and RTX studies below were run before rebase.

## Phase 1 audit

17 Dec 2026 · Main Codex gpt-6.3-astra high, requested by operator for design and implementation. Base `eaac34859fa7c1b10d593ec9c22a5c5f1f67d63d`. Source inspection and input checks only. No production edits, measurements or visual verdicts in this phase.

## Probe provenance

Read `.flow/evidence/species-500-gap-audit/RESULT.md` and checked the JSON inputs in its sibling `raw/` in worktree `30750065-1fb0-4003-a2b5-670de07a11e8` at the same base. Rank 1's 32/500 is a proposed allocation in a hypothetical mix. The audit tested 30 difficult targets. The following are its observations. All four use seed 1.

| Probe | Input (metres) | Audit result | Input SHA-256 |
|---|---|---|---|
| 15 | date-palm 13, 24 living + 4 skirt, 256 leaflets, 3.7 rachis, arch −1, .36 × .032, serration depth 1 × 40 | single rank | `5b8f94ffa9cfebafc11b72a19311d8e90ee594bbd3f2862eed00c0621f9ed1aa` |
| 15z | as 15, 2.7 rachis, .056 wide, 96 serrations, no leaf bases | 7,424 placements, still one rank | `c245dcc20582246a4c3ccc4b916bb6d322d7f5e54be47c17105e05b48fc88fc2` |
| 25 | yoshino-cherry 25, 26 leaflets, .26 rachis, 45° pitch, .034 × .014, .022 connector | first poinciana input, no independent verdict in summary | `b162cf77b6aa3cf21ecb24dea841aeb4f404143a4d62eafc578009a848aa129f` |
| 25a | yoshino-cherry 32, same leaf dimensions | 3.73 × 8.01 m, 13,494 scarlet organs, one rank | `2d3f49c20e5291b0c66699741e1c1562a107d043711bcf45b0b872135c99b11f` |

The fern's 2,668 placements belong to 15a at 92 leaflets. Serrations alter a blade margin. Raising their count cannot place a new axis.

## Source findings

- `pipeline/foliage/organs.rs` and `compound.rs::hand` group whole leaflets on a carried shoot only without an actual or potential rosette. `compound` treats all vertices after the first anatomy blade as connector geometry. A recursive compound would misinterpret appended blades as stalks. `leaflet.rs` already supplies station, pitch, arch, fan, frame and taper.
- `pipeline/stage.rs::prepare` plans rosettes from the raw element before `leaf_element` builds the spray. `executor.rs` also calls `leaf_element` directly. `plan/fronds.rs` boxes and rests one element per placement. `plan/carried.rs` estimates area and reach without building one. Both must cover the same extended shape that is drawn.
- `pipeline/drawn.rs` packs carried sprays and merges rosette placements with their owners and prefix. Mixed crowns use a single element. `grow/spray.rs` chooses grouping from optical area, switching at ratio 7.5. `grow/foliage_pack.rs` rounds a budget from area again. Varying that input can move the entire crown.
- `foliage/levels.rs` requires real triangles, decreasing deviations and a finest index list identical to the mesh. Hero selects per level. Forest's `arena/morph.rs` supports wholly disjoint partners or nested collapses. A shared connector alone breaks disjointness. Forest morph storage scales with levels × vertices.

## Implementation checkpoint · 17 Dec 2026

Host approved wire 406, shared-element exclusions, stable site allocation, ≤15% active and ≤0% dormant median GPU overhead within repeated-run noise. Catalogue identity passed 8/8 after accounting for the new serialized row. The dedicated three native tests passed on the first LOD estimates (512-step walk, pair birth and index refusal, direct and planned builds, carried and frond placements with owners). Rerun on final LOD law required.

The initial native branch and base match 11/11 SHA-256 below. The probe builds each public preset at its shipped settings, requesting curve, structure, leaves and motion, and streams the Debug representation of (structure, curve, element, leaves, organ, motion) to sha256sum. This omits timings and input metadata. Repeat on final code and verify Wasm separately.

```
oregon-white-oak 4c3699803efa298ac23aa2a350cf3ae3c34e16ee54849ed59c1356820b3d2059
norway-spruce 36fefb4bf24cb67166a3245229fa28ce35382f85c1e826b994982eba45f6280f
scots-pine bc37e46575b7ca3375d2a4b11b5bf97fe10fe12a25f9cd11a75d27e1bdc58f0d
japanese-maple 918abcb64fb3cba71ff5f7c8353ea9716fdab9b03a535626b788a6ebde8a3682
european-beech fd6965586eb5682dd7970feeb82950f99e8555cbf7d77b247e84e7926ebc0fb1
silver-birch c105c962359970cd8eb922f767370cb7ca9f528f9a5a0ec7494c3abffbbeb2fc
weeping-willow a370237cee9dd6390227c351fc3e9da0c3c182a2ee8a37d1f1fb4258dea5c98f
date-palm 0d630f7b294db08f36e4f871e106841168c39da3c6868347a900c252f4cde093
yoshino-cherry 0d2fd46aa4d73a204f32d17ec59c8e05fad0cb74ac0d4ecaa77fa1048e1ee483
telperion 411194789fb828163dc68dde7390e320e05e4a0964e8900fb7f06e9168d76f87
laurelin dc47f42a8e3ab1b77999a3bb48488e3f858ea2ab252121b684dc28ceccefe4b9
```

### First GPU diagnostic

Probe 25a with 26 pinnae on a 310 mm rachis, 76° pitch, 0.15 taper, 82 × 16 mm leaflets. Measured at 1920 × 1080, RTX 3080, CI optimized profile, 60 warm + 240 timed frames, 8 streamed trees at seeds 1–8 in Forest. Other GPU work was present at launch (21%), so only the geometry counts and LOD decisions are conclusive. These preliminary readings call for a change before the isolated run.

| Rig | Median zero → one, ms | Draw calls | Reported triangles |
|---|---:|---:|---:|
| Hero | 7.18 → 14.65 | 25 → 25 | 8,364,453 → 20,165,541 |
| Forest | 2.08 → 5.66 | 6 → 8 | 1,830,310 → 17,801,542 |
| Close Forest | 7.20 → 19.31 | 67 → 68 | 14,118,872 → 33,488,872 |

Hero selected 229/3,287/30/0 sites across four levels at zero and 0/0/3,546/0 when active. The two coarse levels' errors rose from 3.70/1.85 mm to 10.00/8.15 mm. Matching projected area narrows the proxy, so the maximum geometric distance includes the tips' overhang even when individual gaps are subpixel. Existing slots alone do not control cost. The host approved the next trial. Keep the original ladder for the continuous envelope and measure the resolved inter-pinnule gap for switching from the area-matched strip to the detailed rank. Check area, stills, motion and timing again. No renderer work or raised budget proposed.

### Gap ladder and fern material isolation

The host approved using half the measured clear gap on the original strip ladder. A diagnostic with that change restored 229/3,286/31/0 Hero sites by level, 25 draws. The 8-tree Forest returned to 1,830,310 triangles in 6 draws at crown distance, 22,063,416 in 67 draws at close range. Native 11/11 SHA-256 remained identical. Other GPU jobs overlapped this trial. Formal timing remains open.

15z's local positions reflect across the midrib. The first mesh used the same triangulation diagonal on both sides. Mirroring that diagonal and the associated UV handedness ensures the accumulated normals and the material margins also reflect. On the RTX the edge-on side still switches from right to left at opposite azimuths 115° and 245°, with symmetric blades at 0°. The rigid diagnostic (thickness 2.3, form variation 0) removes the excessive grazing tilt. See ignored raw/flex.jpg and the 1024² originals pre-flex-{115,0,245}.png and rigid-{115,0,245}.png. The existing material's leaf_surface_curl uses absolute amplitudes of 68 and 30 mm independent of the blade size. A full UV sweep on a short pinnule therefore overbends even at emergence, while a separate full sweep on the narrowed rachis can move it away from its pinnule roots. Core needs to account for these physical units in the local material coordinates.

Five focused native tests passed, including the 512-step continuation walk, mirrored face normals and UVs, projected area conservation, and fractional primary count on both sides of the spray grouping threshold (7.49 and 7.51). The host approved the mitigation for the material mismatch. Reduce the axis UV footprint in proportion to the original tissue remaining and scale each pinnule's UV footprint by its own size relative to the existing physical curl amplitudes. No renderer edits.

## First approved build and pre-review measurements

Host-approved physical coordinates and continuous field reach in `001acfb1a`. The carried plan now scales its extra radius with the parameter and applies it only to a real grouped shoot. At 1e−8 the field reach stays within 1e−8 m of the untouched plan and the packed site records still match. The native five tests passed after both changes. No renderer source, shader, preset value or instance format changed. Wire 406 adds a default-zero value in generated metadata and updates catalogue identity fingerprints separately from generated tree data.

### Rendered comparisons

`raw/{name}-{seed}-{leaf|whole}-{before|after}.png`, 64 full 1024² RTX 3080 PNGs. The baseline uses `eaac34859`, with an omitted row. The candidate adds only pinnaContinuation = 1. Camera at 8° azimuth, 9° elevation, fill .91 for leaf views, default whole-tree view for crowns. Same lighting, 4 samples per pixel. Only the row changes within each pair. Every leaf view uses one draw. The whole-tree draw count can fall when a level crosses the renderer’s prepass threshold.

| Probe and seed | Unchanged sites | Leaf triangles | Whole draws |
|---|---:|---:|---:|
| 15 1 | 7424 | 64 → 336 | 15 → 13 |
| 15 7 | 7424 | 64 → 336 | 15 → 13 |
| 15z 1 | 7424 | 64 → 224 | 17 → 15 |
| 15z 7 | 7424 | 64 → 224 | 17 → 15 |
| 25 1 | 2632 | 1384 → 3048 | 25 → 25 |
| 25 7 | 3123 | 1384 → 3048 | 25 → 25 |
| 25a 1 | 9007 | 1384 → 3048 | 25 → 25 |
| 25a 7 | 8403 | 1384 → 3048 | 25 → 25 |
| albizia 1 | 4204 | 656 → 1424 | 11 → 11 |
| albizia 7 | 3922 | 656 → 1424 | 11 → 11 |
| jacaranda 1 | 3442 | 1176 → 3992 | 11 → 11 |
| jacaranda 7 | 3211 | 1176 → 3992 | 11 → 11 |
| palmate 1 | 7821 | 396 → 844 | 12 → 12 |
| palmate 7 | 7296 | 396 → 844 | 12 → 12 |
| poinciana 1 | 3546 | 1384 → 4712 | 25 → 25 |
| poinciana 7 | 3308 | 1384 → 4712 | 25 → 25 |

Foliage studies start at 25a. The names describe leaf architecture on the existing scaffold. They are not new presets or botanical matches for the entire species. All four share .018 m connector, .025 curl, .085 cup, .6 tip sharpness, .5 base fullness, 260° fan arc, unspread except the palmate control. Flowering is off except on Poinciana.

| Study | Leaflets | Rachis mm | Blade mm | Pitch | Taper |
|---|---:|---:|---:|---:|---:|
| Poinciana | 26 | 310 | 82 × 16 | 76° | .15 |
| Jacaranda | 22 | 320 | 97 × 19 | 62° | .28 |
| Albizia | 12 | 220 | 75 × 30 | 60° | .1 |
| Palmate | 7 | 57 | 90 × 34 | 35° | .4 |

Inspected the 64 paired stills, the 15z angle check at 115°, 0°, 245°, and the five Poinciana continuation steps (0, .25, .5, .75, 1). Physical UVs remove the conspicuous edge-on rank at both grazing angles. The paired blades first emerge inside the remaining tissue before their tips clear the narrowing midrib. The fern keeps a delicate, very thin attachment at the base. The flowering silhouette remains intact. Both unflowered studies expose more brown wood at full continuation. The fixed allocation deliberately does not pack in more sites to replace the tissue lost to the gaps. Seed 7 changes the crown and still gives the same attachment count within its own pair.

### Byte equivalence

`space_hash.rs`, mentioned in the retention guide, is absent from this base (`git ls-files '*space_hash*'`). Used the native whole-output probe above and independent Wasm binary-buffer checks instead. The same optimized CI-profile probe at final head matched all eleven native rows. Wasm tested release bindings from independent build directories at both revisions. SHA-256 over typed output slots 3,4,5,6,7,15,27,28,29,31,32,33,34 (foliage, structure, organs and motion, each prefixed by its slot and byte count), with default family, same target and outputs. The metadata itself is outside the digest.

```
oregon-white-oak aad1ba1497b917057f68e9035a93c55afd4fccbe1abf28e116266bc44241fc95
norway-spruce 62da567344770096dc87cd4264bcdc26f87095463afc7ce263bdd57e5b06dd2d
scots-pine 3afda544d3eae36f49cf00939488c182f816d6c5d486cced63ff993b30f31ba1
japanese-maple 394b855123273e07bff4a7a882962c1a62820f0c326936d0a48b96a75eec11a5
european-beech 2fb4876cb90155538cb1abed9dd7bb093c31366c8e526aedd06810d494c56b9b
silver-birch c496b0a314464786e174b7a083cef67228d5766e78766217f3ae16737a9ce621
weeping-willow 8a3b24efef4aa839ad9080523bec0aff45ad3653a4090df18e05a89ac6d7e28e
date-palm 53686410750cc3de6c121df132eaebe4bfeb168ebbb2b20af38b05d26465ca13
yoshino-cherry 3a583dd65303aa59fa15bbdf3ae5bfee5a70cff9e7b1f2b933353a7feec42361
telperion 513b54f5888f4903c5fae9fadd0dff1b8ac47cfbf2b734f48ee3a3feafb31c41
laurelin a66269f71148933da2e9866921faa3733a60c9fe64ff67eb1307596b18497244
```

The Wasm table matched 11/11 both with the explicit zero and with the row omitted. Active Wasm builds repeated finite positions and valid indices. The 13-year date-palm exercise produced 64 → 224 triangles at 7,424 sites, the 13-year Yoshino exercise 1,384 → 4,712 at 874 sites. These two counts agree with native element counts at the same leaf dimensions. Cross-target parity here means the same law and observable geometry contract, with byte comparisons within each backend.

### Live proof

MergeFoundry’s built-in browser opened both Studio and Forest but could not obtain WebGPU. Used strictly headless Chromium with Vulkan on NVIDIA Ampere. Studio on the candidate’s Vite server showed the active Yoshino override at ages 12 and 32, with a reframe and interactive orbit into leaf view at 32. The first age-12 frame was still settling and not used to judge the crown. See raw/studio-mature.png and raw/studio-mature-leaf.png.

- Active 64-tree Forest trial, test-only override of silver-birch input to 12 leaflets, .22 m rachis, .075 × .03 m blade and continuation 1. No repo preset edit. Checked live metadata for 1 and saw all 64 mature. Creekside showed 12 new Hero uploads over 5.5 s, p95 rAF 16.8 ms and zero page or console errors. Stopping changed 4 Heroes to 15 over 1.5 s (13 uploads). The scene refined and the camera stayed put. This was not a zero-upload stop. Inspected the motion and both stopped stills.
- Stock `npm run test:landscape` passed on 256 trees. All 10,120 growth steps, 12 Heroes during growth, 11 new uploads in motion, moving p50/p95 16.7/33.3 ms, peak 798.1 MB, zero errors, 4 further uploads but no change in Hero count after stop. The maximum interval was 150.1 ms. The growing, moving and both stopped screenshots are in raw/landscape.

### Separate exploratory fits

Preserved the first 64 PNGs. Also captured leaf and whole-tree pairs for each additional fit at seeds 1 and 7 at 1024² under raw/{albizia,jacaranda}-fit{1,2,3}-*. Fit 1 uses .92 m twig reach, .35 radial scale, .06 leaflet taper and spring colour (front RGB .063/.24/.023, back green .36). Fit 2 also changes form.fineShootLeafM2 from .045 to .14. Fit 3 uses age 49 with the first fit's parameters. The second gives the clearest green, open crowns, with the greatest shape difference between seeds, while the third is low and wide. These are separate render inputs, with no changes to wood physiology or shipped presets. All pairs compare only the new row within their respective fit.

[RTX pairs](RANKS.jpg) read left to right, undivided then divided. Top row Poinciana and 15z. Middle Albizia fit 2 and Jacaranda fit 2 (seed 7). Bottom Poinciana and Albizia fit 2 at crown distance. All other pairs use seed 1.

### GPU protocol

Native wgpu timestamps on an RTX 3080, optimized CI profile (release without LTO), matching binaries built in separate worktrees. The 1920 × 1080 Hero uses the headless hero pose. Forest streams eight Poinciana studies with seeds 1–8 on a 9 × 12 m grid, far eye (−4.5,3,28), near eye (−4.5,3,6), both looking at (−4.5,2,−2). At every frame the probe submits any wanted Heroes before drawing. These are fixed-camera timings. Live motion is checked separately above. The distant and close Forest studies in raw/final-poinciana{,-on}-{F,C}.png show the reduced optical density clearly, especially without the Hero flower pass.

Each sample sums renderer timestamp intervals for one frame. Discard 60 warm frames, then take ranks 120 and 228 of 240 sorted frames. Report the median of the ten per-run medians and the median of the ten per-run p95s for each arm. Five forward/reverse blocks A B C C B A, A = base, B = branch at zero, C = branch at one, always the same Poinciana study. Held /tmp/telperion-gpu.lock. The two preflight renders immediately after collecting the fit stills are excluded. For each of the thirty timed launches, wait for nvidia-smi utilization ≤5% before starting and sample again for the log. Shared desktop, so background work can still affect the tails. Repeated-control spread below is the median of the absolute differences between the two repetitions of each control within each block, relative to A.

| View | Base median / p95 ms | Zero | Active | Zero vs base | Active vs zero | Control repeat |
|---|---:|---:|---:|---:|---:|---:|
| Hero | 7.326 / 7.773 | 7.545 / 7.938 | 6.946 / 7.514 | +2.99% | −7.93% | 1.15% |
| Forest | 2.115 / 2.453 | 2.113 / 2.444 | 1.538 / 1.765 | −0.06% | −27.23% | 0.27% |
| Close Forest | 7.327 / 7.784 | 7.518 / 7.821 | 8.222 / 8.659 | +2.62% | +9.35% | 2.22% |

The first series met the active +15% budget. The dormant Hero median exceeded zero by more than the typical difference between repeats. Kept all samples, including desktop spikes (second idle readings 0–8%). A second series swaps the positions of A and B in each block to check for order effects. Hero remains above the strategy's absolute 2 ms goal for this heavy flowering fixture. Active spends less on pixel coverage in the more open crown and reduces shader flex on the proxy. This is a measured cost for these inputs only.

- Base and zero both use 1,040 vertices, 3,546 sites, levels 216/424/944/1,384 triangles. 229/3,287/30/0 selected, 1,471,472 foliage triangles, 25 scene draws. Active uses 7,066 shared vertices, the same sites, levels 216/424/3,048/4,712. 229/3,286/31/0 selected, 1,537,216 foliage triangles, 25 scene draws. Hero's reported scene triangle count uses the finest level for every site, so it is not a submission count.
- 8-tree Forest streamed with `add_tree_streaming`. All arms use 8,009 visible instances, 1,830,310 triangles and 6 draws at crown distance. Close has 3 Heroes, 45,173 instances and 67 draws. Its triangles increase from 14,118,872 to 22,063,416. Forest resident bytes for base and zero are 172,678,764, rising to 173,809,612 active. After promotions 198,365,516 → 199,496,364. This 1,130,848-byte difference includes the disjoint vertices and morph storage.
- Median wall seconds for growth, mesh creation and 8 streamed submissions were .738 / .731 / .756 (A/B/C). Median peak process RSS was 443,700 / 446,228 / 435,442 KiB. Includes GPU setup. These are not GPU-only times or estimates of 1,024-tree costs.
- The shared active mesh adds 26 × 16 × 12 = 4,992 pinnule vertices and 1,034 disjoint proxy vertices. Vertex attributes are 48 bytes each (position, normal, UV, frame) so these cost 239,616 and 49,632 bytes respectively. Forest uploads four 32-byte morph targets per vertex, an additional 771,328 bytes. The remaining 70,272 bytes are 5,432 more triangles across the levels and 424 triangles in the disjoint partner, 12 bytes each. The sum matches the measured increase without multiplying by tree or instance count.

### Studio harness

Stock `npm run test:render` with RENDER_HEADLESS=1 and Chromium headless shell on the same Vite server passed 11 presets, age change, whole/bare/leaf views, and two timing and two orbit sessions. Each 601-frame orbit reported a worst wall interval of 16.8 ms. The stationary spruce session reported contention and is excluded from cost claims. The optional five-minute soak was off. These are live browser checks, separate from the native timing study.

### Review before final timing

Main Claude Fable 5.2 reviewed c554105af with three lenses, all NEEDS_WORK. Read-only, no changes to the checkout. The host approved all four core changes on 17 Dec 2026. The first timing series and stills above describe that build. Stopped the queued gate and counterbalanced measurement before admission to avoid collecting stale results.

- All three S1 findings agree. In grow/spray.rs the tiled path takes level 1 for the fine indices on every copy after the first. With four levels that is a filtered strip. The 7.51 test checked aggregate triangle growth only. Check each copy against the blade's index range.
- Correctness S2. At full continuation caster_shape classifies the all-zero strip as a trailing connector, defeating the shadow scale correction on subsampled casters. The shadow shaders compare the vertex index with this cutoff.
- Integration S2. The shared baked outline uses the original high-fullness margin even where a small pinnule's local coordinates sample only the base. Check a toothed 15z with base fullness 3. Integration S4 requests a grazing view at half continuation to inspect root contact. Integration S3 requests the module order check in rustfmt.
- Contracts S2. The u32 check covers finest indices only. With four primary leaflets and the maximum aspect ratio, the joined middle and finest indices can exceed the representable range. Check before allocation. The reviewer also observed a threadlike 15z tip as well as the thin base.

## Verification before independent visual review

Code revision `d6d05a995` after the three reviews. Base `eaac34859`, wire 406. All Rust, GPU and headless verification used `telperion-heavy 8 --threads 2 --`. The gap filter, tissue area reference, dimensions, seeds, cameras and renderer are unchanged from the first approved build.

- **Correctness, contracts and integration S1.** Tiled sprays now choose their first detailed slice by blade membership. Every close copy has indices in the pinnule range at ratio 7.51. The control side at 7.49 retains its area and shoot length.
- **Correctness S2.** At all 512 steps the last nonzero surface coordinate reaches the strip tip and stops at the peg. Its transverse value at full division is one f32 epsilon. The axial reach stays zero so the strip cannot flex.
- **Contracts S2.** Preflight now includes all level ranges. Four leaflets at 1,000 × .0001 m trigger a named memory error before expanding the joined array, even though the finest level alone fits.
- **Integration S2–S4.** The parent outline loses its three cut depths proportionally as pinnules emerge. The toothed high-fullness case passes at .25, .5 and 1. Verified formatting, including module order. The six pinna tests and eight catalogue tests passed. The native and both Wasm digest lists match the 11 rows per backend above after the fixes. Active Wasm repeated 64 → 224 at 7,424 sites and 1,384 → 4,712 at 874.

Rebuilt and inspected all 64 main RTX PNGs and 48 exploratory fits at 1024². The site, triangle and draw counts match the tables above. The follow-up replaced the 15z study in [RANKS.jpg](RANKS.jpg). Inspected the three mirrored angles, five-step walk, both Forest distances, and new 115° oblique checks. See raw/toothed-{0,0.5,1}.png for 15z at base fullness 3 and raw/{15z,poinciana}-half.png for the original half-step views. At full division both ranks are visible and the high-fullness mask no longer cuts them off. The fern's pointed midrib still narrows below a pixel at its base and tip. At .5 the remaining broad blade hides part of one rank at this grazing angle. The open distant crowns show substantially more wood, particularly in the unretuned studies.

The same headless Vulkan adapter (NVIDIA Ampere) ran the revised Studio and async Forest checks. Inspected mature Studio whole and leaf views and active 64-tree growth, movement, stop and 1.5 s later. All 64 matured. The active Creekside run uploaded 12 Heroes during motion (moving p95 16.8 ms), then 12 more after stop, with Hero count increasing from 4 to 15 (rolling p95 66.6 ms). The camera remained still during refinement. Both active browser scripts reported zero errors.

Both stock live harnesses passed again. Studio exercised 11 presets, age, three views and two 601-frame orbits with worst wall interval 16.8 ms. The stationary spruce sample was marked contended. Landscape applied 10,120 growth steps to 256 trees in 30.9 s with 45 Hero uploads during growth, 9 in motion and 4 after stop (+1 Hero). Moving p50/p95/max frame intervals were 16.7/33.4/116.7 ms and peak memory was 822.9 MB. Zero errors. Inspected growth, motion and both stopped stills in raw/landscape.

### Counterbalanced RTX 3080 timings

Repeated the GPU protocol above on the revised build from 17:38:14 to 17:46:30 CET. Ten blocks alternated A B C C B A and B A C C A B for equal placement of both controls. Twenty launches per arm, 60 warm and 240 timed frames per view per launch. Retained all samples. Held the shared GPU lock and waited for nvidia-smi ≤3% before each launch. The second reading showed 0–2% on 59 runs and 13% on one. Preflight still renders excluded. Median of the 20 per-run medians and median of the 20 per-run p95s below. Control repeat is the within-block median absolute difference between repetitions of A or B, divided by the median of A.

| View | Base median / p95 ms | Zero | Active | Zero vs base | Active vs zero | Control repeat |
|---|---:|---:|---:|---:|---:|---:|
| Hero | 7.31776 / 7.36819 | 7.31584 / 7.36883 | 6.97370 / 7.02170 | −0.026% | −4.677% | 0.163% |
| Forest | 2.12134 / 2.13939 | 2.12288 / 2.14182 | 1.56198 / 1.57389 | +0.072% | −26.421% | 0.290% |
| Close Forest | 7.31917 / 7.42733 | 7.32582 / 7.46125 | 8.07258 / 8.48614 | +0.091% | +10.193% | 0.327% |

Active crown medians meet the +15% budget. Dormant differences are within repeat noise on both crown views. The Forest point estimate is 1.536 microseconds above zero. This meets zero within noise, with no claim that the measured difference is strictly negative. The first series' +2.99% Hero difference did not persist. The flowering Hero scene still exceeds 2 ms. The leaner active crown covers fewer pixels at distance. The closer Forest view resolves more triangles and costs more.

Confirmed the same counts and upload sizes as above on all 60 launches. Median eight-tree growth/mesh/stream submission wall times were .7165 / .7195 / .7280 s (base/zero/active), median peak process RSS 444,412 / 446,414 / 431,972 KiB. The raw timing probe and 1024² original PNGs remain in the local ignored directory.

### Review and local gate

Main Claude Fable 5.2 reviewed the full range again at `e12cb722c` and returned SHIP, closing all first-round findings without declines. The managed route required the original reviewer for follow-up even after the host asked to change targets. The only subsequent change outside the evidence is the generation-limits inventory, at `49fe8d10b`. The lexical guard initially identified twelve unclassified expressions. Recorded each reviewed geometry operation, array slice and organ-selection rule as an algorithm. No production or test changes after SHIP.

Formatting and both preliminary guards passed, two tests each with one ignored helper. The local `scripts/gate.py --full` run is **red**. Package checks passed. The test run took 498 s of 1,560 s, 1,291 passed, 8 failed, 57 skipped. The seven renderer failures reproduced at identical values in a separate target on `eaac34859`, under the same profile on this RTX 3080. Ran the named tests serially with the shared GPU lock. No assertions, thresholds or renderer files changed.

| Test | Both revisions |
|---|---|
| Grazing bark resolution | Oak mean 2.96522, p95 12.75 |
| Fallen log | 0 left, 350 right |
| Fresh close view | 62,438 placements |
| 12 Mid trees | 15 draw calls |
| Lobe shade | 0.82 lower transmission |
| Prefix 0.25 | 0.06320 vs 0.04407, ratio 1.434 |
| Small-leaf thinning | 0.0512 vs 0.0395 |

The remaining failure was the Laurelin lazy wind map at 91.52 ms against 80 ms, with the step at 0.136 ms. A focused run of that unchanged test in isolation passed on both base and branch. The generated motion and leaf data for Laurelin also match. This is consistent with contention and does not turn the original run green.

Signal 15 interrupted the gate process after nextest, during the no-geometry tests. Used the commands from the gate for the unfinished tail.

The no-default-features build passed and the accompanying library tests passed 180 with four ignored. The Node suite passed 663 tests across 60 files. TypeScript typechecking passed. PR CI is tracked on the draft's checks tab separately from the local GPU results.

### Combined size on 247841fd5

[Rebased package job](https://github.com/DanielKillenberger/telperion/actions/runs/50149328259/job/154642415116) measured 1,355,378 bytes for `dist/telperion.wasm`, 17,378 above the absolute 1,338,000 ceiling and +3.4% over the CI reference (1,310,878 bytes). [Before rebase](https://github.com/DanielKillenberger/telperion/actions/runs/50116305267) the module was 1,332,997 bytes. The compressed growth path moved from 391,343 to 397,078 bytes. The incremental change fits the 5% per-PR budget. The separate absolute ceiling is an owner decision under `docs/principles.md`.

### Linker compression · 17 Dec 2026

The host approved passing `--compress-relocations` and `--strip-debug` to the linker for the final `telperion-wasm` package only. This removes padding in the code section. The packaging script already removed custom sections. No change to the generator or budgets.

Compared the local packaged module built on `247841fd5` with the local rebuild using the same toolchain and checkout. Brotli uses `scripts/growth-path.mjs` at quality 11 and window 24. The CI and local builds have different raw sizes, so the deltas below compare local to local.

| Module | Raw bytes | Brotli bytes |
|---|---:|---:|
| Before | 1,356,082 | 390,794 |
| After | 1,309,949 | 388,357 |
| Saved | 46,133 | 2,437 |

The four-file growth path totals 1,327,584 raw and 394,669 Brotli bytes. The Wasm build, package build and all local artifact ceilings passed. The module has 28,051 bytes of headroom. Before and after SHA-256 lists of structure, foliage and motion buffers matched for all 11 shipped presets. Both guards passed, each with two tests and one ignored helper. All 667 npm tests passed across 60 files.
