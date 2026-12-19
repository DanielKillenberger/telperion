---
id: unified-branch-and-twig-shoot-development-law
title: Unified Branch and Twig Shoot-Development Law
---

## Goal

Unify structural branch development (`crates/telperion-core/src/pipeline/grow/propose.rs`) and terminal fine-shoot cohort realization (`crates/telperion-core/src/pipeline/grow/twigs.rs`, `twig_steer.rs`) under **one shared botanical shoot-development law**, while preserving `Cohort.shoot_count` counted-shoot compression during multi-year growth (`O(structural_segments × years)`). Eliminate the artificial behavioral cliff between structural branches and realized twigs without losing runtime speed, Wasm size, or memory efficiency, and prepare a clean verified Draft PR base for parallel preset retuning.

## Acceptance Criteria

- **R1 (One shared botanical shoot-development law, counted-shoot speed preserved):**
  - Extract one shared shoot-step / steering / branching law used by both structural growth (`propose.rs`) and terminal cohort realization (`twigs.rs`).
  - Remove hardcoded anti-botanical `twig_steer.rs` overrides (`sky_deficit` hard cutoff at `spine[2] >= 0.32`, `1.0 - 0.72 * evergreen` lift penalty, forced `min_tw = 2` sideways hedge).
  - Scale shoot flexibility / self-weight droop continuously by shoot diameter (and physiological age where applicable) rather than a hard `Branch` vs `Twig` switch, so pendulous species (weeping willow, silver birch, Norway spruce) stay flexible at fine diameters while stiff shoots hold form continuously across diameters.
  - Derive terminal cohort elongation, branching, phototropism, and plagiotropy/orthotropy from the shared botanical shoot law (`shootMaxM`, `leafYears`, `phototropism`, `lateralAngleTarget`, `lateralPlanarity`, `boughUpturn`, `shootOrthotropy`, `branchReadiness`, `budStockPerM`, `apicalControl`, `sympodialAbort`, `oppositeBranching`, `twigDroopLo`/`twigDroopHi` as continuous fine-diameter flexibility). Preserve wire compatibility for existing wires (`352..=357`): do not break wire decoding or renumber wires; escalate exact deprecation/folding semantics of redundant `[Expand]` parameters (`twigReachM`, `twigPlagiotropy`, `twigLightSeek`, `twigForkProb`) to the host before editing code.
  - Skip terminal cohort realization completely at coarse detail (`min_radius > 0` where fine shoots are omitted), preserving the `O(structural_segments × years)` multi-year growth budget and zero artificial shoot limits.
- **R2 (Unified attachment & zero floating sprays):**
  - Every terminal shoot, sub-fork, and foliage spray attaches directly at its actual parent node/bud station with `< 0.5 mm` exposed contact gap across all shipped presets (including coarse wood floors, structurally closing `needle-twig-attachment`), and zero backward downward socket loops in `convert.rs`.
- **R3 (Performance, memory, and bundle parity or better):**
  - Benchmark CPU grow+mesh wall time and peak RSS on `oregon-white-oak` (age 80), `norway-spruce` (age 40), `scots-pine` (age 76), `european-beech` (age 80), `silver-birch` (age 60), and the Rosemary study (age 7) vs base `master`:
    - Unified build must be `<= 1.05×` baseline wall time (target `<= 1.00×`) with no memory blowup.
    - Package artifact budgets hold: `telperion.wasm <= 1,340,000 B`, `three.js <= 16,000 B`.
    - Zero artificial shoot/phytomer caps.
- **R4 (Verified Draft PR base ready for 11 parallel preset retunes):**
  - Run both sub-second guards (`generation_limit_guard`, `compile_size`), focused core + render + no-default-features + node tests, independent code review through `SHIP`, and hosted CI green on a **Draft PR**.
  - Do **not** retune all 11 species presets inside this PR: keep existing `.values` presets intact (updating only deterministic pin tests/digests where intentionally changed by the unified law, with clear disclosure) so 11 parallel preset-retune workers can branch cleanly off this verified Draft PR HEAD.

## Boundaries

- Core generator (`crates/telperion-core`) and matching tests/docs/evidence only. Zero species/template branches in generator or renderer; zero renderer shader forks; zero changes to cited `/traits/wood` physiology rows.
- Open a **Draft PR** only — do **not** merge to `master`.

## Decision Context

- Code verified at `3d6c57d1d`: `arena.rs` already carries compressed `Cohort.shoot_count` across multi-year growth (`fn-351`), so unifying the shoot law does NOT re-introduce the early 0.2.0 `O(millions × years)` explosion (age-200 oak 104 s / 9.1 GB).
- `traits_form.rs:172-200` currently defines 6 `[Expand]`-only parameters (`twigDroopLo`, `twigDroopHi`, `twigReachM`, `twigPlagiotropy`, `twigLightSeek`, `twigForkProb`), while `twig_steer.rs:367-385` runs separate hardcoded steering clamps (`0.32` sky deficit, `0.72` evergreen lift suppression) disconnected from `propose.rs`.
- Owner approved unifying the branch–twig law first as Phase 1, followed immediately by 11 parallel Astra 6.3 workers retuning the 11 shipped presets onto the unified law before landing to `master` and recording the 500-tree demo.

## Implementation decisions

The host approved the design before production edits, then refined it after the contact and cost trials.

- Keep the annual carbon solve and counted cohorts. Both scales use the shared extension potential, lateral bud expectation, launch frame and projected turn. Terminal vigour is `1 / (1 + pa × apicalControl / leafYears)`. Sample fractional excess buds from the segment key. Internode pitch varies continuously from 6.9 cm to 27.3 cm as leaves persist.
- Wires 352 and 353 invalidate Grow and Expand. The signed load falls by `1 / (1 + (diameter / (0.4 × primaryDiameter))²)`. Wires 354–357 keep their numbers, units, ranges, defaults and Expand invalidation. Reach, light response and bud release scale by the value divided by 0.85, 0.55 and 0.82 respectively. Zero disables fine forks. Planarity interpolates continuously from zero through inherited planarity at 0.42 to one.
- R1's coarse omission means the wood floor exceeds the primary base radius. Intermediate floors retain visible shoots. Below the floor, one straight indexed bearing edge per primary replaces the whole shoot walk. It has no wander, forks, spurs or tip blooms. Structural spans alone left only eight of 417 spruce sprays in the initial trial and exposed Scots pine bases.
- Ordinary lateral sockets use actual indexed parent stations, with neighbouring joints within 0.4 mm coalesced. Translate the shoot and its continuations together to preserve direction. Keep the original tip identity when a segment gains extra stations. This addresses the structural attachment requirement of [needle-twig-attachment](open/needle-twig-attachment.md). Its separate close-up comparison remains outside this draft.
- The host approved calibrating the reference diameter, arch, stoutness and internode spacing after the first CI run. Light on retained foliage offsets radial suppression near the stem. The mature sky field follows seated segments. A twig run continues by branch identity from the first exposed internode.
- Matched wind fixtures use a transverse strike and choose the impact bough by transverse bending leverage. All three tilted solvers settle identically for six seconds before the same 21-frame impact and 180-frame observation. Both peak angles cover the full observation window.
- The component draft defers the full local gate until after the eleven preset retunes, as requested. [Measurements and tests](../evidence/unified-branch-and-twig-shoot-development-law/RESULT.md) cover this base.

## Friction

- A structural-only coarse trial took a minute and left sprays without enough supporting wood. Include both density and contact when evaluating a coarser representation.
- Finding the serial fallback after discarded triangles took about three minutes. A native diagnostic count of discarded triangles could shorten future investigations. This remains a recommendation.
- Isolating the wood share and small-shrub spray costs took about four minutes. Check both with the initial contact trial. This branch records the wood point ratios and provides a reusable timing probe.
- Collecting downstream shape, motion and pin failures from hosted CI took about six minutes. Run the organic twig, sky, taper, balance, wind and C++ harness checks with attachment tests on geometry changes. This revision includes them.
