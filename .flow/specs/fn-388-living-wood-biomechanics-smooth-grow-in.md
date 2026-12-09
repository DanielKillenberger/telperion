---
id: fn-388-living-wood-biomechanics-smooth-grow-in
title: Living wood biomechanics, smooth grow-in, and consumer wind contract
---

# Living wood biomechanics, smooth grow-in, and portable consumer wind contract

## Purpose
Make trees genuinely bend, twist, settle, and respond to gravity/light during growth, animate `grow in` smoothly across sub-year unfolding phases, and introduce an opt-in portable core motion/rig contract with GPU hierarchical wind in `telperion-render` as its first proof consumer.

## Acceptance Criteria
- **R1 (Living wood biomechanics in `telperion-core`)**:
  - Green-wood viscoelastic creep (stronger on slender juvenile wood, tapering smoothly as wood thickens/lignifies) so limbs visibly droop and settle over decades.
  - 3D asymmetric torsional roll around the branch axis under off-axis distal mass + smooth shade-driven epinastic branch opening.
  - Reaction-wood straightening on leaning stems/leaders (`order == 0`) toward upright/open light.
  - Seasonal elastic flex in `SeasonPose` (limbs dip subtly under summer leaf mass and spring up slightly in bare deciduous winter; strictly dormant at integer summer age so `GrowthSession::drawn(age)` stays bit-exact against `mesh::drawn`).
  - Length- and section-invariant (`max_eps_flow < 1e-11`, `max_eps_stock < 1e-11`), fallible (`Error::Memory`), continuous parameters, zero species switches.
- **R2 (Smooth sub-year `grow in` playback)**:
  - `harness/grow-in.ts` advances `grow in` across sub-year unfolding keyframes (spring budburst/shoot elongation -> full summer settle) so shoots visibly extend and limbs bend/re-balance instead of popping between static integer summers.
- **R3 (Portable consumer wind contract + first proof consumer)**:
  - `telperion-core` exports a two-tier static physical motion contract (no animation loop or wall-clock time in core):
    - **Tier 1 (`MotionRig`, 32 bytes on `TreeMesh`):** closed-form physical sway frequencies, compliances, flutter amplitude, and spatial gust wavelength derived from real wood `MOE`, `section_roundness`, height, base girth, and crown span.
    - **Tier 2 (`MotionHierarchy`, opt-in via `Request::motion = true`, zero cost when false):** explicit per-limb skeletal export (`MotionLimb` with exact topological `CurveRun::parent`, pivot, tip, radius, compliance, frequency, phase) plus exact node-provenance `foliage_limbs` mapping every foliage instance to its bearing limb for external game engines (Unreal Pivot Painter 2, Godot, Unity).
  - `telperion-render` consumes `MotionRig` in shared WGSL (`wind.wgsl`, `wood.wgsl`, `foliage.wgsl`, `shadow.wgsl`) driven by a `wind` uniform (`direction`, `strength`, `time`) with bit-identical wood/foliage/shadow lockstep and 3-level wind motion (trunk Euler-Bernoulli cantilever + outer bough travelling gust + petiole-anchored leaf flutter), strictly dormant (`0.0` displacement, calm shadow caching preserved) at `strength = 0`, preserving every headless GPU test bit-identically.
  - Live harness exposes a wind slider with event-driven redraws so `requestAnimationFrame` runs continuously only while `wind > 0` (and stays idle once calm frames settle).
- **R4 (Full verification & cross-family Codex review)**:
  - Re-verify `species_measure` (Norway spruce 3/3 `pass`), all 6 bark GPU contracts, `generation_limit_guard`, `test:bindings`, `parity.test.ts`, `test-dist.mjs`, `artifact-budgets.mjs`, full `cargo test --profile ci --workspace --no-fail-fast`, and cross-family Codex `VERDICT: SHIP`.
