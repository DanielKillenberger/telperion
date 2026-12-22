---
id: autumn-backlit-leaf-transmission-and-conifer-middle-lod
title: Autumn backlit leaf transmission and conifer middle LOD
---

# Autumn backlit leaf transmission and conifer middle LOD

## Goal

Two renderer defects found by the launch film's Phase 0 run (22 Dec 2026, `0d84a6a88`, RTX 3080) are fixed at their shared source, so WebGPU and every consumer of the core get them.

1. **Light through a leaf stays summer green in autumn.** The reflected pigment goes through `leaf_season`, the transmitted pigment does not, so a backlit crimson crown glows olive.
2. **Conifers have no level between the needle clusters and the 6-triangle card.** Phase 0 measured the spruce cluster at 2,336, 384 and 6 triangles and the pine at 3,352, 840 and 6. Backdrop conifers drew 761 million triangles and held the film take to 12.9 fps; a 40-triangle level made in staging brought it to 35.8 fps.

This is PR A of Wave 1. PR B, the Unreal plugin work, runs at the same time in `ue5-motion-vectors-autumn-shedding-flower-stalks-and-async` (title: UE5 motion vectors, autumn shedding, flower stalks and async year mesh). The two share no file.

## Checked against the code at `0d84a6a88` (host, 22 Dec 2026)

- Transmission is read from the raw row at `foliage.wgsl:549` (`u.transmission`) and `forest_foliage.wgsl:537` (`mat.transmission`). The reflected pigment is seasoned at `foliage.wgsl:473` and `forest_foliage.wgsl:481`. `foliage.wgsl` also passes `u.transmission.rgb` to `canopy_interior_bounce`.
- `leaf_season` and `leaf_optical_transmittance` already exist in `material_math.wgsl` (lines 1053 and 738).
- `TelperionMaterialMath.ush` is generated from `material_math.wgsl` by naga, and the test `ue5_material_math_ush_matches_canonical_wgsl_without_drift` guards it. It is never edited by hand.
- `build_conifer_levels` lives in `crates/telperion-core/src/pipeline/grow/spray_lod.rs`, called from `spray.rs`. It already builds a "mid" level: every third needle at coarse topology. That is the 384 or 840 triangle level. The new level goes between it and the far level.
- `select.wgsl` allows 16 levels.

## Acceptance Criteria

- **R1** On a leaf, every use of the transmission tint in `foliage.wgsl` and `forest_foliage.wgsl` takes the row's RGB through `leaf_season` with the same dead colour, sky, red, progress and young inputs as that leaf's reflected pigment. The strength in `w` is untouched. Flowers keep the raw row.
- **R2** At progress 0 and young 0 the transmitted colour is exactly what it is today, shown by a shader test. At crimson and gold phases the test shows the transmitted hue follows the season (red over green for crimson), and it is red against the base.
- **R3** Headless stills of a backlit crimson maple and a backlit gold crown, before and after at the same view, plus one summer still, are looked at. The autumn crowns glow warm and the summer still shows no perceptible change.
- **R4** The spruce and the pine cluster each gain one level of 36 to 64 triangles between the existing mid level and the far card. Its deviation lies strictly between theirs, it stays inside the fine shoot's bounds, and its optical area is conserved by the same measure the neighbouring levels are tested with.
- **R5** The level is built for any needle shoot whose own geometry lets it stay within the stated bound (its surface within a third of the fine shoot's at the one width that balances surface and outline), with no species branch; any other shoot keeps today's levels. Where the existing mid level is already that small, no extra level is added. Broadleaf elements are byte-identical, compound leaves drawn as dense sprays included. (Host, 22 Dec 2026: the first wording was "any conifer shoot".)
- **R6** A distance sweep of a spruce and a pine across the switch shows no perceptible pop, thinning or darkening, judged on the images. Triangle counts and frame cost for the 8-tree conifer forest are reported before and after.
- **R7** The live browser harness check in `docs/gpu-tests.md`, "Live harness proof", passes on the affected page, because this changes what the forest renderer selects. No WebGPU adapter means `inconclusive`, never pass.
- **R8** Artifact budgets pass with no ceiling raised, `scripts/gate.py` runs once at the end, the review ends in SHIP, and all hosted CI checks are green on the PR head.

## Boundaries

- Owned files: `crates/telperion-core/src/pipeline/grow/spray_lod.rs`, `spray.rs` and their tests; `crates/telperion-render/src/shaders/foliage.wgsl` and `forest_foliage.wgsl` with their tests; `crates/telperion-materials/` and the generated `TelperionMaterialMath.ush` only if the shared math really has to change; this spec and its evidence.
- Never touched here: `plugins/unreal/Telperion/Source/`, `plugins/unreal/Telperion/Content/`, `crates/telperion-ffi/`, `docs/unreal-plugin.md`. PR B owns them.
- **Must stay as it is:** the signatures of `leaf_optical_transmittance`, `leaf_season` and `leaf_tint`. Unreal's material graph calls them from files PR B owns.
- README, CHANGELOG and the landing page are left to one follow-up after both PRs merge, so the two do not conflict.
- Not here: a minimum on-screen width for thin twigs, a seedling stage, several umbels on a cherry spur, and the `GrowthSession::cut` height mismatch.

## Decision Context

- Owner, 22 Dec 2026: fix the Phase 0 engine and plugin bugs first, then shoot the film; two parallel PRs with no shared file; this one built on Main Claude `claude-opus-5-6` and reviewed on GF-Codex `gpt-6.3-astra` (the operator reversed the two roles the same day; the spec first had Astra building and Opus reviewing).
- Host: the existing `leaf_season` is called at the two shaders' use sites. If that is enough, `material_math.wgsl` and the `.ush` do not change at all, which is the preferred outcome. PR B writes the same formula in the Unreal graph.
- Host: the canopy bounce takes the seasonal colour too, because it is light that came through leaves of the same crown.
- Host: spring's young tint applies to transmission as it does to reflection. It is the same call.
- Host, 22 Dec 2026, on the builder's question: the level is sixteen of the mid level's needles, each a closed three-sided spike of 4 triangles, 64 in all, at one shared width solved so that the level's surface and its side-and-top silhouette miss the fine shoot's by the same factor. It is one rule from the shoot's own geometry and stays inside the neighbours' own test bands. Its deviation, the geometric mean of its neighbours', is a choice of switch distance, not a measured error, and rests on the pixel comparison at those distances. A 12-spike variant was not pursued.
- Host, 22 Dec 2026, on the builder's second question: two kinds of shoot keep today's levels. A compound leaf, because one spike cannot stand for its leaflets and R5 keeps broadleaves as they are; and a shoot whose surface the balanced width misses by more than a third, because a missing level costs speed while a wrong outline is a visible fault. So cypress-like and strongly flattened conifers, which no shipped preset is, still step from the mid level to the 6-triangle card and stay as expensive as before. No construction for them here.
- Review round 1, 22 Dec 2026: what counts as a needle is `sectionRoundness` 0.5 or more, the line `docs/parameters.md` already draws. The first build guessed it from where the blades leave their peg, which gave the level to flat blades and refused a pine on a short peg. Broad blades, single or compound, now keep their bytes, and so does a flat needle drawn below 0.5.
- How the staging 40-triangle level was made can be read in `/home/daniel/Videos/telperion-launch-story/animatic_v1/source/ue_project/`. It is a hint, not code to copy.

## Open Questions

None for the owner. A question about how the level should be built goes to the host.

Evidence: `.flow/evidence/autumn-backlit-leaf-transmission-and-conifer-middle-lod/RESULT.md`.
