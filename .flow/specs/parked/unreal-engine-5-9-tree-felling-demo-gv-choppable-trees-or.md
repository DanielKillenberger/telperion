---
id: unreal-engine-5-9-tree-felling-demo-gv-choppable-trees-or
title: Unreal Engine 5.9 Tree Felling Demo (GV Choppable Trees or Native)
---

## Goal

Record the feasibility research and three viable implementation paths for a Telperion Unreal Engine 5.9 tree-felling demo using either the Fab plugin **GV Choppable Trees** (`https://www.fab.com/listings/bd0cfacf-ab7f-42ea-81a6-f45ba071da54`) or Telperion's existing native UE 5.9 felling system, parked for later execution.

## Acceptance Criteria

- **R1** Decide between Path A (thin C++ bridge connecting GV Choppable Trees `AC_ChopTool` axe/VFX/SFX to Telperion's `ATelperionTreeActor::ApplyAxeStrike`), Path B (Win64 UE 5.9 `USkeletalMesh` + Nanite Foliage export fed into GV's `Make Choppable` editor tool), or Path C (pure native Linux UE 5.9 felling demo on `omarchy` adding progressive radial chop notch + end-grain cap + Niagara woodchips over Swiss Alpine terrain from `scripts/fetch-swissalti3d.py`).
- **R2** Produce an interactive or captured UE 5.9 showcase demonstrating live botanical Telperion trees being chopped, felled with Chaos physics, and optionally regrowing epicormically.

## Boundaries

Parked idea only until explicitly queued by the owner. No plugin or renderer code changes while parked.

## Decision Context

Verified on 2026-12-18 via Fab listing (`bd0cfacf-ab7f-42ea-81a6-f45ba071da54`), official GV Choppable Trees docs (`https://bentraxx.github.io/gv-choppable-trees-docs/`), and direct audit of `plugins/unreal/Telperion/`:
- **GV Choppable Trees (Greenleaf Vision):** Supports UE 5.8/5.9, **Windows (Win64) only**, requires **Nanite Foliage (Experimental)**, **Procedural Vegetation Editor (PVE)**, PCG, Niagara, Enhanced Input, Geometry Script, and Python Editor Script Plugin. Consumes pre-baked **`USkeletalMesh`** single-trunk trees (`>= 23 cm` trunk diameter with clean vertex rings in the chop zone); explicitly refuses `StaticMesh` and multi-trunk trees.
- **Telperion UE 5.9 plugin (`ATelperionTreeActor` / `UTelperionTreeComponent`):** Already runs natively on Linux UE 5.9 at ~90.5 FPS on RTX 3080 and ships multi-hit `ApplyAxeStrike`, branch severing, trunk felling, Chaos rigid-body falling with up to 64 welded limb capsules, sloped-terrain branch bending, and epicormic regrowth.

## Open Questions

- Whether to run Path C natively on Linux (`omarchy`) or Path A/B on a Windows UE 5.9 machine with a purchased GV Choppable Trees license.
