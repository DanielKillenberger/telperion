# Bipinnate secondary rachises — Phase 1 audit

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

## Proof pending host approval

Record specimen recipes, tests, dormant hashes, space_hash, measured costs, reviewed sheets and live checks here after sign-off.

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

### GPU diagnostic, not formal ABBA

Probe 25a with 26 pinnae on a 310 mm rachis, 76° pitch, 0.15 taper, 82 × 16 mm leaflets. Measured at 1920 × 1080, RTX 3080, CI optimized profile, 60 warm + 240 timed frames, 8 streamed trees at seeds 1–8 in Forest. Other GPU work was present at launch (21%), so only the geometry counts and LOD decisions are conclusive. These preliminary readings call for a change before the isolated run.

| Rig | Median zero → one, ms | Draw calls | Reported triangles |
|---|---:|---:|---:|
| Hero | 7.18 → 14.65 | 25 → 25 | 8,364,453 → 20,165,541 |
| Forest | 2.08 → 5.66 | 6 → 8 | 1,830,310 → 17,801,542 |
| Close Forest | 7.20 → 19.31 | 67 → 68 | 14,118,872 → 33,488,872 |

Hero selected 229/3,287/30/0 sites across four levels at zero and 0/0/3,546/0 when active. The two coarse levels' errors rose from 3.70/1.85 mm to 10.00/8.15 mm. Matching projected area narrows the proxy, so the maximum geometric distance includes the tips' overhang even when individual gaps are subpixel. Existing slots alone do not control cost. Proposed next trial pending host decision: keep the original ladder for the continuous envelope and measure the resolved inter-pinnule gap for switching from the area-matched strip to the detailed rank. Check area, stills, motion and timing again. No renderer work or raised budget proposed.

### Gap ladder and fern material isolation

The host approved using half the measured clear gap on the original strip ladder. A diagnostic with that change restored 229/3,286/31/0 Hero sites by level, 25 draws. The 8-tree Forest returned to 1,830,310 triangles in 6 draws at crown distance, 22,063,416 in 67 draws at close range. Native 11/11 SHA-256 remained identical. Other GPU jobs overlapped this trial. Formal timing remains open.

15z's local positions reflect across the midrib. The first mesh used the same triangulation diagonal on both sides. Mirroring that diagonal and the associated UV handedness ensures the accumulated normals and the material margins also reflect. On the RTX the edge-on side still switches from right to left at opposite azimuths 115° and 245°, with symmetric blades at 0°. The rigid diagnostic (thickness 2.3, form variation 0) removes the excessive grazing tilt. See ignored raw/flex.jpg and the 1024² originals mirrored-{115,0,245}.png and rigid-{115,0,245}.png. The existing material's leaf_surface_curl uses absolute amplitudes of 68 and 30 mm independent of the blade size. A full UV sweep on a short pinnule therefore overbends even at emergence, while a separate full sweep on the narrowed rachis can move it away from its pinnule roots. Core needs to account for these physical units in the local material coordinates.

Five focused native tests passed, including the 512-step continuation walk, mirrored face normals and UVs, projected area conservation, and fractional primary count on both sides of the spray grouping threshold (7.49 and 7.51). Proposed mitigation for the material mismatch, pending the host's decision, is to reduce the axis UV footprint in proportion to the original tissue remaining and scale each pinnule's UV footprint by its own size relative to the existing physical curl amplitudes. No renderer edits.
