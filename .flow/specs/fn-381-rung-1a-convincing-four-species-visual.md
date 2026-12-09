---
id: fn-381-rung-1a-convincing-four-species-visual
title: "Rung 1A: convincing four-species visual fidelity on the closed-loop bench"
---

# Rung 1A: convincing four-species visual fidelity on the closed-loop bench

## Conversation Evidence

> user (27 Nov 2026): "hey i think maybe with release .2 i'm tyring to jump a distance that I can't reach from where we are. Can you try and take a step back and think of how i can reach my end goal which has been stated many times and break it down into intermediate steps. And then line up 0.2.0 with that step ladder."
> user (27 Nov 2026): "rung 2 sounds good but the bench didn't have the visual fidelity that I'm looking for. Trees aren't convincing. The previous .2.0 implementation looked better (though still not at the level i'd like) with much worse performance. How would you square this?"
> user (27 Nov 2026): "scope it out"
> user (29 Nov 2026): "give me the short of this plan. you can close 377 and capture 381. we can keep the beech"

Follows `fn-377-closed-loop-bench-overnight-goal` (closed 29 Nov 2026 after proving `30.3 ms` oak 40, `3.22 s` oak 300, `25.6 MiB` RSS, `< 1e-13` carbon conservation, `0/12` perturbation collapses, and `1-4%` `Carried` vs `ExplicitFine` agreement, while failing owner visual review).

## Goal & Context

Bridge the visual gap on the standalone closed-loop bench inside `bench/` so four contrasting species (**Oregon white oak at 40 and 300**, **Norway spruce at 40**, **Silver birch at 40**, and **European beech at 40**) read as convincing trees beside their committed photographic references and visibly beat PR #163 on identical cameras, while holding the speed, memory, conservation, and stability gains from `fn-377`.

Side-by-side inspection of `fn-380` contact sheets against PR #163 (`fn-351`) isolated three mechanical causes inside `bench/`:
1. **Flat single-scalar steering and two-order shutoff:** `pa_step_branch` halts structural branching after two orders (`1,936` segments on birch) and all orders share one scalar `insertion_rad`, `lateral_angle_target`, `tropism`, and `twig_droop`, leaving birch as three stiff sticks, spruce with wide trunk gaps, and age-40 oak as a vertical pole (`abort_min_h = 3.4`).
2. **Pipe-cleaner twig realization:** draw-time twig realization caps at `total_shoots.min(9)` per segment, distributes uniform 2-segment sticks evenly from `0` to `1` along every bearer without reading `LightField`, and coats inner limbs instead of building acrotonic outer twig fans, weeping curtains, and layered conifer sprays.
3. **Unfinished curve and surface handoff:** the stills adapter emits straight segment chords with hardcoded zero `lobes`, `lobe_depth`, and `twist_rate`, omits `fn-360` fork girth easing, and lets thin topmost leader flushes hook sideways under post-hoc cantilever sag.

## Acceptance Criteria

All numeric measurements run native single-threaded `--release` inside `bench/` on seeds `1001..=1012` from committed SHAs with verbatim logs saved in gitignored `raw/`. Every requirement traces to the owner's 27 Nov and 29 Nov 2026 direction.

- **R1 (Zero-branch continuous architecture and file discipline):** Zero species enums, name matches, or conditional branches anywhere in shared `bench/src/` code. Every `.rs` file stays strictly `< 400` lines. Zero edits outside `bench/` and `.flow/`. All unit tests pass under `cargo test --release`.
- **R2 (Slice 1 - Macro architecture and PA-continuous steering):**
  - Replace single-scalar architectural traits (`insertion_rad`, `lateral_angle_target`, `tropism`, `wander_rad_per_m`, droop/flexibility) with smooth continuous curves over `pa in [0, 1]`.
  - Unlock 3-4 structural branching orders (`~2,500-6,500` segments at age 40) across oak, spruce, birch, and beech without species switches.
  - Replace the hard `abort_min_h = 3.4` cutoff with a continuous height-and-vigor fork ramp, tighten lower-bole shade self-pruning for a clean trunk base, and eliminate the spruce leader candy-cane tip hook under cantilever sag.
  - Gate 1: bare winter contact sheets for all four species (seeds `1001, 1007, 1012`) pass structural inspection against winter references before starting foliage realization.
- **R3 (Slice 2 - Deterministic light-guided meso-branching realizer):**
  - Retain the final-year `LightField` on `BenchTree` and feed its irradiance and 3D light gradient to draw-time realization.
  - Replace the 9-twig uniform-coat hack with a deterministic, lineage-keyed 2-to-3-order shoot realizer driven only by continuous traits and `LightField`: acrotonic placement concentrated on sunlit outer ends, gravity/flexibility cascades producing birch curtains and spruce pendant combs, and light-gradient steering forming rounded broadleaf foliage lobes over a dark interior cavity.
  - Realization remains purely geometric at draw time, leaving yearly carbon conservation (`max_eps_flow` and `max_eps_stock < 1e-5`) and Stage 2 `Carried` vs `ExplicitFine` midpoint agreement (`<= 5%` on 12 oak seeds at ages 40 and 120) intact.
  - Gate 2: draw-time realization stays `< 15 ms` median at age 40 across all four species.
- **R4 (Slice 3 - Wood surface, fork easing, and crown optical density):**
  - Pass each preset's `family.surface` parameters (`lobes`, `lobe_depth`, `twist_rate`, basal root flare) into `Curve` instead of hardcoded zeros.
  - Subdivide multi-segment branch chains into smooth curves and apply `fn-360` girth easing across radius drops.
  - Replace ad-hoc leaf scale inflation (`cluster_scale` `1.25..4.0`) with optical-area leaf packing seated cleanly on realized shoot tips so crowns hold solid sunlit volume with interior self-shadowing.
- **R5 (Four-species visual bars and side-by-side owner viewer):**
  - Render bare and leafed stills (seeds `1001, 1007, 1012`) on PR #163's exact camera frames for all four species and place them beside PR #163 and the committed reference photos in the local owner viewer:
    - **Oregon white oak (40 and 300)** vs `oak-quercus-robur` references: clear `2-3 m` lower bole, decurrent crooked forks at 40 without a straight central pole, stout muscular primary limbs at 120-300, and overlapping outer foliage domes over a shadowed interior frame.
    - **Norway spruce (40)** vs `norway-spruce` references: straight tapering spire with zero tip hook, dense rhythmic whorls without bare trunk gaps, gently sweeping lower boughs with layered herringbone secondary sprays.
    - **Silver birch (40)** vs `silver-birch` references: slender white trunk, 3-4 orders of fine ascending branches arcing into multi-segment hanging pendulous curtains carrying clustered airy foliage.
    - **European beech (40)** vs `european-beech` references (and PR #163's beech high-water mark): straight clear lower bole with basal flare, steep ascending limbs forming an upright oval crown, and dense overlapping sunlit foliage lobes over a dark interior frame.
- **R6 (Speed, memory, and stability guardrails):**
  - Age-40 12-seed median `< 80 ms` grow plus `< 15 ms` meso realization (`< 100 ms` total; target `< 60 ms` grow for Wasm headroom) on all four species.
  - Oak age-300 12-seed median `< 5,000 ms`; peak RSS `< 256 MiB`.
  - Frozen empirical ranges held on oak (40/120/200/300), spruce (40), and birch (40), plus sourced beech empirical bounds (height, DBH, spread, leaf area); `0/12` collapses across all 14 perturbation cases (`x1.3` and `/1.3`).

## Kill Lines (Stop and Escalate)

1. Adding structural orders pushes age-40 native grow past `100 ms` or oak 300 past `6 s` -> keep yearly simulation shallower and move the extra branching order into draw-time meso realization.
2. Any visual fix requires a species branch or breaks `Carried` vs `ExplicitFine` by `> 8%` -> stop and redesign the continuous rule.
3. All three slices pass numeric guardrails yet still fail the owner's eye beside PR #163 and reference photos -> stop before Rung 1B or Rung 2 (`0.2.0`).

## Boundaries (Out of Scope)

- Fixed-seed continuous parameter walks and date palm / monocot architecture (deferred to Rung 1B).
- Porting into `crates/telperion-core`, Wasm bundle size (`<= 250 KB`), direct grower-to-field path (R3), and Telperion/Laurelin supernatural bias field (deferred to Rung 2 / `0.2.0`).
- Camera-distance continuous LOD transitions, off-thread streaming, and 1,000-tree forests (deferred to Rung 3-4 / `0.3.0`).
- Unreal Engine integration, wind/competition/damage response, and the remaining 23 Hallé-Oldeman architectural models (deferred to Rungs 5-7).

## Decision Context

`0.2.0` stalled because it bundled four separate breakthroughs into one release (fast closed-loop growth core, convincing multi-species visual fidelity, strict website/Wasm replacement, and real-time multi-scale forest LOD). On 27 Nov 2026 the owner aligned `0.2.0` with Rung 2 (fast single-tree production engine replacing `0.1.4`) and gated Rung 2 behind Rung 1A so visual fidelity is proven in the fast 20-file standalone bench before touching production crates or adding palm/walks. Including European beech alongside oak, spruce, and birch puts PR #163's strongest visual tree directly on the Rung 1A benchmark.
