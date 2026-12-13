---
id: smooth-organic-twigs
title: Smooth organic twigs and clean close-up shoot ribbons
---

# Spec: Smooth Organic Twigs & Clean Close-Up Shoot Ribbons

- **Status:** Open (Draft PR — do NOT merge; wait for owner review)
- **Branch:** `feat/smooth-organic-twigs`
- **Owner request:** Daniel (13 Dec 2026, Silver birch close-up screenshot): *"can we fix these thin wire like twigs? they should look much more natural while preserving performance"*
- **Principle:** Zero species branches, zero new catalogue parameters (no wire-rank changes), one continuous curve/ribbon pipeline, exact `< 0.5 mm` leaf-to-wood contact preserved (`attachment_tests`), and no far/whole-tree performance regression.

## Problem Statement

Close-up views of slender pendulous and broadleaf shoots (most visible on Silver birch, `twigReachM = 1.45 m`, `twigDroopHi = 3.4`) show three visual defects that read as bent, dotted black wire:

1. **Polygonal bent-wire kinks (`twigs.rs:541-545`, `paths.rs:71-75`):**
   - `twigs.rs` discretizes up to `1.45 m` of strongly drooping twig into only `n_steps = 2..4` (`step_length = 0.36 m`, turning `30°–50°` at a single joint; sub-twigs only `1..2` steps).
   - `paths.rs:71-75` terminates every `Paths::Run` at every pinned `NodeKind::Twig` joint so Hermite tangents do not bow straight internodes, stripping smooth C¹ cubic spline continuity from every twig chain and rendering sharp polygonal corners.
2. **Dotted / stippled black subpixel aliasing (`twigs.rs:476-481, 564-569, 647-660`, `ribbon.wgsl:14-19`):**
   - Twig tips taper to `0.32–0.45 mm` radius. In ribbon mode, `ribbon.wgsl` clamps half-width to `0.46 px` (`0.92 px` full width), which falls below diagonal pixel spacing (`~1.0–1.4 px`) and oscillates across 4× MSAA subsamples, creating stippled/dotted dark wire against bright sky.
3. **Abrupt thick-branch → hair-wire diameter jump (`twigs.rs:481`, `647-660`):**
   - `r0` is clamped to `[0.0010, min(r_par, 0.0038)]` and sub-twigs drop immediately to `0.65 * r_st`, creating an unnatural step where slender twigs leave thicker branches and thinning too aggressively toward the tip.

## Requirements

- **R1 — Smooth curved twig arcs with zero bent-wire kinks:**
  - Eliminate harsh polygonal bends on curved/drooping twigs without adding arbitrary species switches or exploding node/triangle counts.
  - Use a continuous geometric rule (e.g., continuous Hermite twig runs and/or curvature-adaptive twig stepping in `twigs.rs` capped smoothly so turn per step stays organic — target `<= ~18°` per step on strongly curving shoots while keeping straight short shoots compact — and matching Hermite/chord spray placement in `foliage_pack.rs`).
  - Keep `packed_bases_touch_emitted_wood` and `short_unforked_shoots_keep_attached_needles` (`attachment_tests.rs`) strictly green (`worst gap < 0.0005 m` across ALL 8 shipped presets at both `floor = 0.0` and `floor = 0.014`).
  - Keep `short-forked-spruce-coarse-density` invariants green.
- **R2 — Natural parent-to-twig-to-tip taper:**
  - Smooth the radius transition where twigs depart bearing branches and keep living shoot tip radii botanically natural (avoid `0.32 mm` razor wire while staying slender and delicate on birch/broadleaf shoots; scale continuously with parent radius and `primary_radius_m`).
- **R3 — Clean, continuous anti-aliased close-up shoot ribbons (`ribbon.wgsl` + CPU parity):**
  - Prevent diagonal close-up Hero shoot ribbons from breaking into dotted/stippled 1 px beads against bright sky (`ribbon.wgsl` + matching CPU reference in `telperion-core` `curve/tessellate` if mirrored — check `ribbon.wgsl:4` comment `"The CPU curve reference mirrors this footprint for perspective views"`!).
  - Keep CPU and GPU curve tessellation in exact parity (all `curve` / `tessellate` tests green).
  - Do NOT bloat far-distance wood (ribbon width easing out at distance must keep distant/forest trees crisp and slender, never thick brown blobs).
- **R4 — Performance & budget preservation:**
  - Measure and report before vs after on Silver birch (40y), European beech (40y), Oregon white oak (40y), and Norway spruce (40y):
    - Tree node count & `Curve::points` / `Curve::clusters` count
    - CPU generation time (`pipeline::build`)
    - Close-up vs whole-tree triangle/vertex counts (`Curve::tessellate` / `Demand`)
    - Wasm size (`node scripts/artifact-budgets.mjs` well within ceiling)
  - Coarse (`min_wood_radius = 0.014`) and forest-streaming wood is unchanged (+0%). Full-detail whole-tree wood stays within +30.5% triangles and +8% vertices on Silver birch and within +6% triangles on every other preset (host ruling, 13 Dec 2026, replacing "must stay within tight bounds"; see Decision Context, "R4, the bound").
- **R5 — Verification & Cross-Family Review:**
  - Add targeted unit tests proving:
    1. Maximum joint turn angle along Silver birch (40y) curved twigs is bounded smoothly (no `35°–55°` polygonal kinks).
    2. All 8 presets maintain `< 0.5 mm` leaf/needle attachment contact at `floor = 0.0` and `floor = 0.014`.
    3. Subpixel diagonal ribbon coverage & CPU/GPU ribbon mirror parity hold.
    4. No artificial shoot/node limits or species branches introduced.
  - Run sub-second guards (`generation_limit_guard`, `compile_size`), focused `telperion-core` + `telperion-render` CPU tests, `telperion-core --no-default-features`, `telperion-wasm`, `npm run build`, `node scripts/artifact-budgets.mjs`, `npm run typecheck`, `npm test`.
  - Pass cross-family Main Codex (`gpt-6.3-astra`) review to `SHIP`.
  - Open Draft PR (unmerged) with `RESULT.md` in `.flow/evidence/smooth-organic-twigs/RESULT.md` and wait for GitHub Actions CI green.

## Boundaries
- No new catalogue parameters or wire-rank changes.
- No species branches (`Preset::*` or species name checks in generator/renderer).
- Local NVIDIA Vulkan ICD is currently unavailable until desktop reboot — do NOT pause `gno-serve.service` or run local Vulkan GPU tests; record the local GPU exclusion honestly in `RESULT.md` and rely on CPU geometric/contact/parity proofs + GitHub Actions CI.

## Decision Context

Build decisions, 13 Dec 2026. Numbers are from `measure_twigs` (`crates/telperion-core/src/pipeline/grow/twig_shape_tests.rs`) at age 40 and the default seed unless a line says otherwise; `.flow/evidence/smooth-organic-twigs/RESULT.md` holds the table.

- **R1, why neither Hermite runs nor finer stepping.** A spray is rigid and long: the birch's axis is 0.16 m at a median scale of 0.99, the spruce's shootlet 0.158 m at 1.15, and the birch's shortest tenth of internodes are 0.18 m (measured). Wood under a spray therefore has to be straight for its whole length. A curve through the joints bows it: 18° over 0.16 m sags 6 mm against a 0.5 mm contact limit. Finer steps make internodes shorter than the spray, which the packer answers by shrinking the spray or, for needles, leaving the internode bare; a trial that split every joint cost the spruce 9% of its sprays.
- **R1, what was built.** Internodes stay straight and keep their sprays. A joint that turns more than 18° is laid as a bend between them: its two ends, and a node for every further 18° of turn, each turning the same amount. The bend takes `0.75 × (tan(turn/2) − tan 9°)` of the shorter internode at each end, at most 0.3, so it grows from nothing at 18° and two bends never meet. A joint at or under 18° stays one node.
- **R1, one run a shoot.** A carried shoot is now one curve run from its seat through every bend (`surface/paths.rs`), where each internode used to be a run of its own. A straight internode's two ends take its own direction as their tangent (`surface/frames.rs`), so the cubic between them is exactly the chord, and a bend eases in and out of it. A shoot's first internode is straight as well, bearing or not, as it was. Two straight internodes that meet at a joint still end the run between them.
- **R1, the forest renderer.** `forest_curve.wgsl` draws chords between curve points, not the cubic. The bend's own nodes keep every chord turn at or under 18° there too, before its detail pack simplifies; the pack can put back a corner barely over that (see "The forest's detail pack" below).
- **R2.** No wood is thinner than a living shoot (`0.09 × primaryRadiusM`, at least 0.3 mm): fork tips used to thin to 0.72 of it. A shoot's base is at least that radius, so no shoot thickens outward. A shoot leaves thicker wood with the geometric mean of the two radii, at most 1.5 times its own, over its first internode. A fork's base radius was computed and never drawn (its first point is its bearer's node, which the chain skips), so a fork started at 0.44 of its bearer's radius as authored; it now starts at the flared radius, 0.81 of it. As drawn, after the socket is fitted inside its bearer, a fork's first ring went from 0.37 to 0.60 of the bearer's radius to 0.73 to 0.85 on the broadleaves and stayed 0.83 on the spruce. The 0.65 share a fork takes of its bearer and the 3.8 mm ceiling on a shoot's base stay as they were: a lateral thinner than its bearer is botany, and the look of every species rests on them.
- **R2, a 2× flare was tried and cut to 1.5×.** At 2× the close view's tube triangles rose 14% to 25%; at 1.5× they rise 7% to 10%.
- **R3, the mechanism, measured on the CPU.** A stroke was simulated against the 4× pattern every WebGPU device samples, at every half degree of slope and 32 offsets (`a_near_stroke_fills_two_samples_of_a_pixel_all_along`). At the 0.46 px half-width the worst stretch of a stroke has no pixel with more than one of its four samples; from 0.5 px every stretch has a pixel with two; three needs 0.75 px. The spec's own account (0.92 px falling below diagonal pixel spacing) was not what the simulation showed: total coverage is nearly even, and the beads are stretches where it is split across pixels.
- **R3, what was built.** The stroke's least half-width rises from 0.46 px to 0.54 px as the view nears from 65 to 160 pixels a metre (`STROKE` in `ribbon.wgsl` and in `curve/tessellate.rs`). At 65 pixels a metre and further, which is every whole-tree and forest view, wood of any radius keeps the width it had. Nearer, every stretch of a stroke has a pixel with two of its four samples where it had one. No stroke stands for more wood in metres for being nearer.
- **R3, why 0.54 px and not 0.75 px.** Two existing contracts bound the stroke, and both are kept unchanged. `a_twig_stands_within_half_a_pixel_and_gains_detail_as_the_eye_nears` holds a ribbon's edge within half a pixel of the tube it stands for; 0.75 px on a fine tip measured 0.53 px off. The renderer's `twig_coverage.rs` holds a fine shoot at 160 pixels a metre to two pixels across; simulated on its slope, a stroke touches a third pixel from 0.62 px (review round 2). 0.54 px sits between the 0.5 px that fills two samples and that limit. Three samples all along would need the owner to give up the two-pixel width.
- **R3, the first build gated on radius and was wrong** (review round 1). Widening by the wood's radius on screen widened a 9 mm branch in a whole-tree view by 23% and left a 0.45 mm tip at 160 pixels a metre at 0.46 px. A far thick branch and a near thin shoot can have the same radius on screen; the view's scale tells them apart.
- **R3 is not proven on a GPU here.** The local Vulkan driver is unavailable, so no frame was rendered. The CPU proofs are the simulation, the footprint's bounds, the CPU tessellation's edges at the stroke, and a test that `ribbon.wgsl` holds the CPU reference's four numbers. CI's render job has no GPU adapter either (its `twig_coverage` tests return without drawing), so the stroke is unseen on any GPU until the owner looks at a close-up.
- **A run is kept when any of its internodes bears** (review round 1). Above a detail floor the surface kept a thin run only if its first internode bore a spray. That was every internode while each was a run of its own; a shoot's run now starts with an internode that may bear nothing, and the birch lost wood from under 175 spray bases at a 2 mm floor (533 mm gap). `a_floor_between_prunes_no_wood_from_under_a_spray` holds five floors between none and the forest's.
- **The forest's detail pack keeps a fine shoot's axis inside its wood** (review round 1). `pack_detail_tree_curve` drops points within 2 mm of the chord that replaces them. A fine run used to be two points, so nothing was dropped; a 22° bend's end stands 1.7 mm off and went, moving the wood 1.5 mm from its sprays. The tolerance for a fine run is now 2 mm or half the run's least radius, whichever is less. A flat 0.4 mm was measured too and cost the beech, oak and spruce more (1.7%, 1.0%, 4.5% against 0.9%, 0.5%, 3.7%). A bend barely over 18° can still fall inside that tolerance and be packed as the corner it rounds, 18.4° in the 180 mm case and about 20° on the shortest, thickest shoots; the axis moves less than half the wood's own radius, so this is left (review round 2, declined).
- **R4, the bound (host ruling, 13 Dec 2026).** A rounded joint is at least one more stretch of wood than a corner, since the internodes either side must stay straight under their sprays, and 58% of the birch's twig joints turn more than 18°. The level ladder cannot drop a bend in a framed whole-tree view (it stands 1 to 3 cm off the chord, the view allows 6 mm); it does at forest distances. Bending from 25° or 30° was measured: +17.2% and +10.5% whole-tree triangles on the birch, leaving 20% and 32% of its joints as corners over 18°. The host kept 18°: the 14 mm coarse wood is unchanged on every species, the oak and beech stay within 1% whole-tree and the spruce at +5.5%, and the birch's +30.0% triangles are +7.5% vertices and 37,052 triangles in a hero view; backing off would leave the kinked birch twigs the request was about. All three round-1 reviewers raised the birch's whole-tree triangles as a blocker; it is declined on this ruling.
- **Cost.** Each bend is one more stretch of wood. The birch, where 58% of joints bend, draws 30% more wood triangles in a whole-tree view and 27% more close up; the spruce 5.5% and 8.6%; the beech and oak within 1% in a whole-tree view and 4% to 7% close up. Curve points rise 2.6% on the birch and not at all on the spruce, runs and clusters fall 26% and 3%. Wood at the 14 mm floor is unchanged in a whole-tree view.
