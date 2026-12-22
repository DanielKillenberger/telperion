---
id: ue5-motion-vectors-autumn-shedding-flower-stalks-and-async
title: UE5 motion vectors, autumn shedding, flower stalks and async year mesh
---

# UE5 motion vectors, autumn shedding, flower stalks and async year mesh

## Goal

The Unreal 5.9 plugin draws, untouched, what the launch film's Phase 0 run could only show with staging help: leaves that do not smear in wind, autumn leaves that fall, crimson crowns that glow crimson against the sun, blossoms that hang on stalks, and a tree that grows live without stalling the game.

This is PR B of Wave 1. PR A, `autumn-backlit-leaf-transmission-and-conifer-middle-lod`, runs at the same time and shares no file with it.

Phase 0's report has the measurements and repros: `/home/daniel/Videos/telperion-launch-story/animatic_v1/PHASE0_REPORT.md`. Its working staging fix for motion vectors and season scale is `source/staging_plugin.patch` beside it, and the built Unreal project is `ue_staging/`.

## Checked against the code at `0d84a6a88` (host, 22 Dec 2026)

- `UpdateLimbPoseTexture` overwrites one `LimbPoseTexture`, so last frame's pose is unavailable. The foliage graph applies the season scale only below 0.999.
- The core sheds a leaf at `leaf_senescence >= 1` (`crates/telperion-core/src/pipeline/grow/foliage_pack.rs`, the `resolve_cohort` branch). `leaf_tint` returns that value minus the spring term, and 0 for a persistent leaf.
- `leaf_season` and `leaf_tint` are already in `TelperionMaterialMath.ush`. The transmission calls take the raw `LeafTransColor` at `TelperionDefaultMaterials.cpp:1351` and `:1430`; Phase 0 names `:1518` too.
- `stalk.wgsl` holds the pedicel, rachis and ribbon maths. Nothing in `telperion-ffi` exposes the stalk values.
- `RebuildMeshAndSolver` builds the mesh, prepares the growth transition, creates the wind solver and fills the components on the game thread. Errors in the C library are recorded per thread.
- `CreateRuntimeStaticMesh` takes up to `MAX_STATIC_MESH_LODS` levels from the core and skips one only when its deviation exceeds 2.5 times the element radius. It probably already keeps a new middle level. Not run.
- Both material graph versions are 5.5.

**Unknown, to be measured first:** how the 191 ms year swap divides between the core mesh build, the transition, the vertex marshalling, the wind solver and the `UStaticMesh` commit. Phase 0 timed the build as a whole. If the part that must stay on the game thread is itself above about 15 ms, stop and bring the numbers to the host before building the async path.

## Acceptance Criteria

- **R1 Motion vectors.** Wind-moved leaves and wood write a motion vector from last frame's pose, for all five pose rows, through `PreviousFrameSwitch`. The previous pose is refreshed when no new pose is uploaded, reseeded on every year swap including `bFastGrowthStep`, and correct when one frame uploads twice. A still-frame A/B with temporal super resolution in wind shows the smear gone, and a year swap shows no streak.
- **R2 Season scale.** A leaf season scale above 1 takes effect; exactly 1 is unchanged.
- **R3 Autumn shedding.** A leaf disappears in the vertex offset and the opacity mask when `leaf_tint(Phase, Sky, 2*AxisSeed-1) >= 1`, alongside the existing spring emergence. The share of leaves standing at five or more phases through autumn matches the core's count for the same tree, with the tolerance stated and explained. An evergreen loses none. The hidden ray-traced shadow proxy does not leave a full summer shadow under a bare crown.
- **R4 Backlit autumn colour.** Every leaf use of the transmission tint in the default foliage graph takes `LeafTransColor.rgb` through `leaf_season` with the same inputs as the reflected pigment. Flowers keep the raw colour. Summer is unchanged. A backlit crimson maple still is looked at, before and after.
- **R5 Flower stalks.** A new additive C function `telperion_mesh_stalk_params` returns rachis length, rachis droop, stalk radius, pedicel length and shoot colour. The foliage graph expands pedicels, rachises and ribbons with `stalk.wgsl`'s maths and shades them as young shoot wood. They survive the flower's level-of-detail chain at the views where the flower itself is drawn, and they move with it in wind.
- **R6 No floating blossoms.** A numeric audit of the drawn mesh at the finest wood level reports 0 flower organs without a connection to wood, on the shipped Yoshino cherry (seed 1616, age 26; 2,341 of 13,621 today) and on the Sargent cherry (seed 7, age 26; 4,752 of 16,882 today). The audit fails on the base.
- **R7 Async year mesh.** A growth step, its mesh build, the growth transition and the marshalling can run on a worker thread, with only the commit on the game thread. The existing synchronous calls behave as before. While a build runs the old tree stays drawn and moving. Cutting, damage, a rebuild, a season change, a second step and destroying the component during a build are each tested: none crashes, reads freed memory, uses the session from two threads or commits a stale mesh.
- **R8 Live speed.** Phase 0's 990-frame benchmark, live at 1280x720 on the RTX 3080 with no readback, holds at least 30 fps in the Retreat (frames 90 to 314; 27.66 today) with no loss in any other beat beyond run-to-run spread. The largest year-swap frame is reported beside the old 200.2 ms. The 1080p run is reported, not gated.
- **R9 Conifer levels.** Every level the core gives a conifer element reaches the static mesh, proven with a middle level of about 40 triangles. Code changes only if one is dropped.
- **R10 One recook.** The four default `.uasset` files are recooked once, after every graph change is in, at graph version 5.6, without an error or warning.
- **R11 Close.** `scripts/ue-visual-qa.sh` passes 14 of 14 gates, the FFI tests and the C++ smoke test pass, `docs/unreal-plugin.md` describes the new behaviour and the async call, `scripts/gate.py` runs once at the end, the review ends in SHIP, and all hosted CI checks are green on the PR head.

## Boundaries

- Owned files: `crates/telperion-ffi/`, `plugins/unreal/Telperion/Source/`, `plugins/unreal/Telperion/Content/`, `plugins/unreal/Telperion/Shaders/Private/TelperionStalk.ush` (added by the host, 22 Dec 2026), `docs/unreal-plugin.md`, `docs/unreal-qa.md`, `scripts/ue_visual_qa/` where a check is added, this spec and its evidence.
- Never touched here: `crates/telperion-core/`, `crates/telperion-materials/`, `crates/telperion-render/`, and `TelperionMaterialMath.ush`. PR A owns them. Something needed there is a question to the host.
- **Must stay as it is:** every existing C function and struct; the zero-rebuild season change of #309; the collider clearance of #310; the bark of #311; the growth transition of #312; the family loader of #313.
- README, CHANGELOG and the landing page are left to one follow-up after both PRs merge.
- Not here: a minimum on-screen width for thin twigs, twigs dropped by the coarser wood levels on small trees, a seedling stage, several umbels on a spur, and the `GrowthSession::cut` height mismatch. If the dropped twigs make blossoms look loose in the checks, report it with a picture.

## Decision Context

- Owner, 22 Dec 2026: fix these before the film is shot; all Unreal fixes in one PR with one recook; built on Main Claude `claude-opus-5-6` at xhigh and reviewed on GF-Codex `gpt-6.3-astra`.
- Host: the session belongs to one build job at a time. Game-thread calls that need it either wait for the job or are applied after its commit; the worker chooses per call and documents it. A result whose session was replaced meanwhile is thrown away. No general job system.
- Host: shedding uses the core's rule as it stands, one leaf at a time. The spread across the crown comes from each leaf's own delay, so no extra fade is invented.
- Host: if the shadow proxy lacks the per-leaf values to follow the shedding, bring the options and their cost to the host instead of adding a rebuild.
- Host, 22 Dec 2026: the split came back with 4.1 to 4.4 ms on the game thread, so the async path goes ahead. The shadow proxy is one merged mesh with no per-leaf values. It becomes up to 8 pieces with equal leaf counts over the sorted fall times, each hidden at its midpoint, and the leaves that stay on share the piece that never hides. A piece shows as a pure function of the season's clock. The fall time comes from the law the core and the material share, with a test that they agree. A tree that sheds nothing keeps one piece. The split runs on the worker. If 8 pieces cost more than the run-to-run spread in summer or autumn, use 4; if 4 still do, bring the numbers to the host.
- Host, 22 Dec 2026: `TelperionStalk.ush` may be added. It repeats `stalk.wgsl` by hand, so a check compares the two on sample vertices.
- Host, 22 Dec 2026: R8 for this pull request reads: the Retreat and every other beat hold at least 30 fps at 720p, and any loss against master is stated with its numbers in the pull request's Open section. Reason: the new features draw real extra work, the unchanged build alone moves between about 27 and 34 ms from run to run, and about three hours did not isolate the cause of the 1 to 2 fps in the hinge and the walks. The final measurement is three runs each of master and the branch at 1280x720 and one of the branch at 1080p. The comparison with Phase 0's 40-triangle conifer level is dropped, because the plugin ships the core's own 64-triangle level.
- Host, 22 Dec 2026, later: R8's 30 fps does not block the pull request. Master's own hinge moved between 22.8 and 32.5 fps in one day, so a miss of one or two frames cannot be judged on this desk. Every beat is reported as measured with its spread, and any beat under 30 or behind master is listed in the pull request's Open section. One last benchmark pass, no repeat.
- Host, 22 Dec 2026: the 0.12 mm flower stalks stay as the core sets them. The host takes their width to the owner.
- Builder, 22 Dec 2026: a shadow piece leaves the scene by its `bCastHiddenShadow` and `bAffectIndirectLightingWhileHidden` flags. Its visible flag does nothing, because a piece is never drawn and Unreal keeps a hidden primitive in the scene while either of those is on.
- Host, 22 Dec 2026: `wind::tests::laurelin_wind_step_and_lazy_map_budget` in the core crate is fixed in this pull request, although the crate is outside its boundaries, because it turned hosted `core 3/4` red here and on master and a red master blocks the 0.6.0 publish. It held 80 ms and 1 ms of wall-clock time on a shared runner. It now judges the map and the step against work of a known size timed beside them. The limit is not raised, the test is not ignored, and only the test changes.
- The staging patch is proven but was written for a film. It is rewritten to the repository's code rules, without its command-line switch.

## Open Questions

None for the owner.

Evidence: `.flow/evidence/ue5-motion-vectors-autumn-shedding-flower-stalks-and-async/RESULT.md`.
