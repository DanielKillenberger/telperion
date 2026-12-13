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
  - Whole-tree and coarse (`min_wood_radius = 0.014`) wood budgets must stay within tight bounds (no regression in forest streaming / coarse detail cost).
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
- **R1, the forest renderer.** `forest_curve.wgsl` draws chords between curve points, not the cubic. The bend's own nodes keep every chord turn at or under 18° there too.
- **R2.** No wood is thinner than a living shoot (`0.09 × primaryRadiusM`, at least 0.3 mm): fork tips used to thin to 0.72 of it. A shoot's base is at least that radius, so no shoot thickens outward. A shoot leaves thicker wood with the geometric mean of the two radii, at most 1.5 times its own, over its first internode. A fork's base radius was computed and never drawn (its first point is its bearer's node, which the chain skips), so a fork started at 0.44 of its bearer's radius; it now starts at the flared radius, 0.81 of it. The 0.65 share a fork takes of its bearer and the 3.8 mm ceiling on a shoot's base stay as they were: a lateral thinner than its bearer is botany, and the look of every species rests on them.
- **R2, a 2× flare was tried and cut to 1.5×.** At 2× the close view's tube triangles rose 14% to 25%; at 1.5× they rise 7% to 10%.
- **R3, the mechanism, measured on the CPU.** A stroke was simulated against the 4× pattern every WebGPU device samples, at every half degree of slope and 32 offsets (`a_seen_shoots_stroke_fills_three_samples_of_a_pixel_all_along`). At the 0.46 px half-width the worst stretch of a stroke has no pixel with more than one of its four samples; at 0.75 px every stretch has a pixel with three; at 0.70 px that fails. The spec's own account (0.92 px falling below diagonal pixel spacing) was not what the simulation showed: total coverage is nearly even, and the beads are stretches where it is split across pixels.
- **R3, what was built.** The stroke's least half-width rises from 0.46 px to 0.75 px as the shoot's own radius goes from 0.12 px to 0.36 px (`STROKE` in `ribbon.wgsl` and in `curve/tessellate.rs`). Wood under 0.12 px, which is every shoot in a whole-tree or forest view, keeps the width it had; a 1 mm shoot at 40 pixels a metre is 0.04 px. No shoot is drawn wider against its radius than a finer one.
- **R3 is not proven on a GPU here.** The local Vulkan driver is unavailable, so no frame was rendered. The CPU proofs are the simulation, the footprint's bounds, the CPU tessellation's edges at the stroke, and a test that `ribbon.wgsl` holds the CPU reference's four numbers. CI's render job runs the GPU and CPU curve comparison.
- **Cost.** Each bend is one more stretch of wood. The birch, where 58% of joints bend, draws 30% more wood triangles in a whole-tree view and 27% more close up; the spruce 5.5% and 8.6%; the beech and oak within 1% in a whole-tree view and 4% to 7% close up. Curve points rise 2.6% on the birch and not at all on the spruce, runs and clusters fall 26% and 3%. Wood at the 14 mm floor is unchanged in a whole-tree view.
