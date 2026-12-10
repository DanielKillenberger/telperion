---
id: view-evaluated-continuous-forest-goal
title: View-evaluated continuous forest rendering and fast valley startup
kind: goal
---

## Goal

Advance Telperion's 1,024-unique-tree forest toward a true view-evaluated continuous tree space — zero impostors, zero archetype cloning — by replacing static CPU-baked `Mid` wood meshes with a shared GPU `ForestCurveArena` that tessellates visible wood continuously to screen-space error, and accelerating 1,024-tree valley generation startup while keeping real-time 60+ FPS (`<= 16.6 ms` mean GPU at 1080p60) and botanical accuracy intact.

## Acceptance Criteria

- **G1 (Shared GPU view-evaluated wood):** `ForestRenderer` evaluates `Mid`/`Far` wood continuously on the GPU from shared compact `Curve` plans (`ForestCurveArena`), replacing static CPU-baked `wood_mid` meshes, preserving `forest_wood.wgsl` shading/sway/Early-Z, cutting wood VRAM, and showing fine `>= 14 mm` limbs smoothly refining with camera distance.
- **G2 (Faster botanical valley startup):** `telperion-core` annual growth (`grow_to(age)`) and coarse valley startup run measurably faster (`>= 30%` reduction on 1,024-tree valley build wall time, targeting `<= 18 s`) with botanical growth invariants and full core test suite green.
- **G3 (Real-time 60+ FPS & visual proof):** Re-recorded 26 s `1920×1080@60` showcase fly-through (`demos/telperion-forest-flythrough-1080p60.mp4`) stays `<= 16.6 ms` mean GPU (60+ FPS), passes visual inspection across keyframes with zero regressions, passes Codex review, and passes `scripts/gate.py` + CI on `integration/view-evaluated-forest`.

## Boundaries

- Zero impostors, zero archetype cloning, zero species/anatomy branches in `telperion-render`.
- Single-tree `Renderer`, `set_terrain(None)` flat-ground rendering, and botanical growth laws remain intact.
- Auto-merge child PRs into `integration/view-evaluated-forest` only (final merge to `master` waits for owner consent).

## Children

1. `shared-gpu-curve-arena-forest-wood` — Shared GPU `ForestCurveArena` for continuous screen-space-error wood tessellation across all 1,024 unique trees.
2. `fast-valley-startup-and-lazy-bearer-streaming` (`after: shared-gpu-curve-arena-forest-wood`) — Profile and optimize `grow_to(age)` and coarse valley build hot loops, plus final 1080p60 showcase verification.

## Goal log

- 2026-12-10: Merged PR #171 onto `master` (`2826f610e`), branched `integration/view-evaluated-forest`, authored goal spec and dispatched Child 1 (`shared-gpu-curve-arena-forest-wood`) in parallel with Track 2 (`extract-renderer-from-npm-package` targeting `master`).
- 2026-12-10: Track 2 (`extract-renderer-from-npm-package`, PR #172) shipped onto `master` (`729053717`, `-65%` npm package size).
- 2026-12-10: Child 1 (`shared-gpu-curve-arena-forest-wood`, PR #173) passed Codex Round 6 `<verdict>SHIP</verdict>`, local `scripts/gate.py` (`gate: green`), and 8/8 GitHub CI checks; squash-merged onto `integration/view-evaluated-forest` (`3d7ac68bd`: wood VRAM `551.57 → 245.73 MiB` `-55.4%`, total GPU `2965.35 → 2634.52 MiB`, 8-keyframe mean `12.227 → 11.876 ms` `84.2 FPS`). Synced `origin/master` into `integration/view-evaluated-forest` (`e632a9e73`). Starting Child 2 (`fast-valley-startup-and-lazy-bearer-streaming`).
