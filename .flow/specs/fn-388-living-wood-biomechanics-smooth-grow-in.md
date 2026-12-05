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
  - `telperion-core` exports opt-in static motion/rig data (`Motion` / hierarchical pivot + compliance + phase derived from real `MOE`, girth, and branch parent chain) for both wood and foliage instances so leaves stay locked to their parent swaying branches. Zero cost when unrequested.
  - `telperion-render` consumes that contract in GPU vertex shaders (`wood.wgsl`, `foliage.wgsl`) driven by a `wind` uniform (`direction`, `strength`, `time`) that is strictly dormant (`0.0` displacement) at `strength = 0`, preserving every headless GPU test bit-identically.
  - Live harness exposes a wind slider driving `requestAnimationFrame` only while `wind > 0`.
- **R4 (Full verification & cross-family Codex review)**:
  - Re-verify `species_measure` (Norway spruce 3/3 `pass`), all 6 bark GPU contracts, `generation_limit_guard`, `test:bindings`, `parity.test.ts`, `test-dist.mjs`, `artifact-budgets.mjs`, full `cargo test --profile ci --workspace --no-fail-fast`, and cross-family Codex `VERDICT: SHIP`.
