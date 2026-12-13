---
id: studio-limb-contact-poke
after: [interactive-limb-contact-response]
title: Brush live branches aside in Tree Studio
---

## Goal & Context

Let someone reach into a tree in Tree Studio, brush a bough aside with their finger or mouse, and watch it spring back under its own weight and stiffness. Make the first drag count even when a bough is well in front of or behind the middle of the tree.

The interaction should feel immediate enough to play with. A first-time visitor should discover it without opening a parameter catalogue or understanding the wind solver.

The underlying physics shipped in `interactive-limb-contact-response` (#191, `c07614237`). This spec gives that capability a human interface on the existing Studio canvas.

**Source baseline:** `origin/master` at `62a2f94b236dbffc98a2325b976274eba03591c2`. Studio now has Trees · Blend · Sculpt · All Traits · AI Fit · Scene (#205) and unified colour pickers (#206). Explore means Blend in this revision. See Decision Context for the revised interaction Daniel requested after trying Draft PR #209.

## Design & Architecture

### Existing contact pipeline

Use the existing single-tree renderer end to end.

```text
Tree Studio
  Push branches control
  Canvas pointer gesture
    Stage.setContacts(brush(stroke, bounds))
      Renderer.setContacts(packContacts(contacts))
        WebRenderer::set_contacts
          Renderer::set_contacts
            WindSolver::set_contacts
              WindSolver::advance_lagged
                contact::moment
                Existing spring-damper integration
                Existing limb pose upload and draw
```

The relevant contracts are already present.

| File | Verified responsibility |
|---|---|
| `packages/render/contact.ts` | `Contact` contains `centre`, `radius` and `push`. `packContacts` writes seven floats per sphere. |
| `packages/render/render.ts` | Exports `Contact`, `Point`, `Submitted` and `Renderer`. `createRenderer` forwards packed contacts to Wasm. `Submitted.bounds` supplies tree-space extents. |
| `packages/render/rust-stage.ts` | `createStage`, `Stage.setContacts`, `look`, `frame`, `schedule` and `tick` own camera interaction and demand-driven rendering. |
| `packages/render/orbit.ts` | `Orbit`, `eyeOf`, `orbitOf`, `pan`, `turn` and `push` define the single-tree camera. |
| `crates/telperion-render/src/web.rs` | `WebRenderer::set_contacts` validates the packed array, replaces contacts and requests a redraw. `WebRenderer::frame` advances the wind clock while contacts hold or settle, except in Leaf view. |
| `crates/telperion-render/src/lib.rs` | `Renderer::set_contacts`, `wind_touched` and `set_wind_time` connect the browser clock to the solver and GPU poses. |
| `crates/telperion-render/src/wind.rs` | `WindSolver::set_contacts`, `touched`, `contact_moved`, `advance_lagged`, `contact_reaches` and `settled` own physical response and recovery. |
| `crates/telperion-render/src/wind/contact.rs` | `Contact::new`, `unpack`, `moment` and `saturate` validate inputs and calculate bounded contact moments on deformed limb chords. |
| `crates/telperion-render/src/camera.rs` | `Camera::view_projection`, `hero_pose` and `FIELD_OF_VIEW` define the perspective projection. |

A single-tree contact uses metres in the tree's own right-handed, Y-up space. Its push is a force vector in wind-drag units. A magnitude around one represents a moderate gust according to `contact.ts`.

The existing solver weights contact by proximity to each deformed limb chord, applies the moment through the limb's own compliance and saturation, and carries the motion down the hierarchy. Children and their attached foliage follow their parent limbs.

Clearing contacts with `stage.setContacts([])` lets the existing solver recover. In calm, its settle test returns the poses to exact rest. In wind, the tree continues swaying.

### Stage interaction ownership

Add a small, typed interaction controller beside `packages/render/rust-stage.ts`, with pure projection and gesture arithmetic in `packages/render/limb-poke.ts`.

Keep `createStage` as the sole owner of pointer capture, camera, scheduling and contact submission. Studio calls the optional `enablePush(boolean)` on mode changes and receives the projected guide and stroke start through `StageOptions.poke`. Preserve the existing public contact API and all callers that omit this option.

Store the latest successful bounds from `setTree`, growth `draw` and `drawUnfolding`. Update the SVG through a ref. React handles mode selection, availability and the first-use cue. No React movement listener or per-sample render.

### Mapping the pointer into the tree

Use a camera-facing plane through the tree's bounds centre as a reference for scale and the SVG. Continue the ray through the entire crown for contact.

Derive the current camera basis from `Orbit` and `eyeOf`. Use the same basis as `pan` and the same vertical field of view as Rust's `FIELD_OF_VIEW`, currently 38 degrees.

`[inferred]` Make the lens value available from a shared renderer contract, or retain a tested projection contract against Rust's camera definition. Avoid an independently adjustable Studio lens constant.

For a canvas bounding rectangle, pointer position and current camera:

```text
C = (bounds.min + bounds.max) / 2
E = eyeOf(orbit)
F = normalize(orbit.target - E)
R = normalize(cross(F, worldUp))
U = cross(R, F)

nx = 2 * (clientX - rect.left) / rect.width - 1
ny = 1 - 2 * (clientY - rect.top) / rect.height

aspect = canvas.width / canvas.height
k = tan(verticalFov / 2)
D = F + R * nx * aspect * k + U * ny * k

depth = dot(C - E, F)
centre = E + D * depth / dot(D, F)
```

Read the actual canvas rectangle, including its offsets and responsive dimensions. Pointer coordinates are CSS pixels. The backing-store aspect accounts for the renderer's DPR handling.

Anchor the reference depth to the tree when panning. Reject invalid canvases, bounds or projections and clear any active force. Prompt for a reframe if a stroke cannot be projected.

### One continuous brush through the crown

`[inferred]` Project the submitted box onto the unit pointer ray. Sample that interval with overlapping spheres, including both ends. For the largest bounds extent S, each radius is 0.17 S and centres are at most 0.75 radii apart. The solver weights each chord by (1 − distance/radius)². These spacings put a limb under the pointer within 0.375 radii of a sample at every depth inside the box.

`[inferred]` Apply a push of magnitude 8 in wind-drag units per sample. Start forward, then blend into the screen-space drag over eight CSS pixels, ignoring subpixel jitter. Hold the last direction until the next sample or release. Existing limb compliance, moment arms, saturation and inertia determine what actually moves. This gives one brush in the UI regardless of how many samples reach limbs. The Rust binding reads a vector of seven-float records with no fixed contact count.

### Scheduling and lifecycle

Reuse `createStage`'s existing event-driven `schedule` and `tick`.

- Coalesce pointer samples into the latest pending stroke for each display frame.
- Submit through the same `setContacts` path before drawing.
- Avoid resubmitting an unchanged stationary brush.
- Flush a release or cancellation before a stale queued stroke can restore the contact.
- Stop overlay updates when neither a preview nor a stroke is visible.
- Dispose pointer state, pending samples, overlay references and listeners with the stage.

`WindSolver::touched()` remains true for a nonempty contact list, including a sphere reaching no limb. Empty contact lists still permit recovery until `contact_motion` settles.

**Idle means no held contacts, no residual motion, no wind, no moving light and no pending redraw.** Under those conditions the interaction adds zero recurring animation callbacks, solver work or contact uploads.

Clear the brush on successful tree replacement, growth playback, entry into Leaf view, entry into Explore, timing measurement and stage disposal. Clear an active stroke on pointer cancellation, lost capture, window blur or document hiding.

A failed submission must retain the renderer's original error message. Release any previously held Studio contact when possible, clear the misleading overlay and surface the failure through Studio's existing error handling.

## UX & Interaction Design

Keep a horizontal `.gd-canvas-tools` row in the lower-left of the usable canvas. Show two native buttons with icons and text, **Orbit** and **Push branches**. Fill the active segment and expose its pressed state. Start in Orbit. Keep the row reachable with the desktop panel hidden or the phone drawer closed. Opening the mobile drawer disarms the brush and hides the row.

While Push is active before the first gesture, show “Drag across a branch, then let go.” Use the space below the header on a phone. A translucent, pointer-transparent halo previews the strong inner part of the brush. Keep the halo circular and steady as the drag changes direction. The guide describes the gesture and cannot assert a specific limb hit. No gauges or tuning panel.

| Input | Orbit | Push branches |
|---|---|---|
| Primary mouse, pen or single finger | Rotate | Brush |
| Shift + drag | Pan | Pan |
| Wheel | Zoom | Zoom outside a stroke |
| Lift | Finish moving the camera | Let the branches recover, ready for another drag |
| Escape | Existing Studio dismissal | Return to Orbit without closing the panel |

Latch the stroke at pointer down. A second touch cancels it and blocks new gestures until all fingers lift. Keep canvas touch-action disabled. Controls and the Dock stay separate from canvas input. Update the accessible canvas description and announce mode and availability without announcing movements.

## Acceptance Criteria

- **R1 — Playable calm contact.** On a live Whole or Bare tree with wind at zero, enabling Push branches and dragging across a reachable bough visibly deflects the branch and its attached descendants. Releasing it produces damped recovery through the existing solver. A canvas-only comparison with the indicator excluded demonstrates that tree pixels change while pressed and return to the original calm image after settling.

- **R2** — Replaced by R14.

- **R3** — Withdrawn after live testing on 13 Dec 2026.

- **R4** — Replaced by R15.

- **R5 — Correct projection `[inferred]`.** Pure tests cover centred and off-centre pointers, multiple yaw and elevation values, pan, zoom, non-square canvases, canvas offsets and DPR 1 and 2. Projecting an unprojected centre back to the canvas differs by at most one CSS pixel. The projected indicator follows camera motion and resize. Invalid projection never submits nonfinite values.

- **R6 — Exclusive gestures.** Automated pointer tests establish that a push does not change camera pose, a camera gesture does not submit transient contacts, Shift-drag continues to pan and wheel zoom remains available outside an active stroke. Pointer cancellation, lost capture, a second touch, blur and release outside the canvas leave no stuck transient force. Control interactions never start a camera or contact gesture.

- **R7 — Wind composition.** Repeat the interactive test with nonzero wind. A reached bough visibly responds to the additional push and continues natural sway after release. The Wind setting and scene row remain unchanged. Existing calm-rest, wind-addition and invalid-contact tests remain green.

- **R8 — Lifecycle and errors `[inferred]`.** Leaf view, Explore, timing, tree replacement, growth playback and disposal cannot leave a stale Studio sphere active. Switching back to an eligible view permits a fresh stroke. A simulated binding rejection surfaces its message and leaves no misleading active indicator. Rapid release before the next animation frame cannot resurrect a queued contact.

- **R9** — Replaced by R16.

- **R10 — Responsive performance `[inferred]`.** On the repository's RTX 3080 reference machine using hardware WebGPU, drive a ten-second continuous sweep on a reproducible age-20 Oregon white oak at 1280 × 900. Target 60 fps, with at least 57 displayed frames per second on a 60 Hz display and a 95th-percentile frame interval of at most 20 ms. Record the same scene's baseline, adapter, browser, DPR, seed, age and measured frame intervals. Measure the interaction at 390 × 844 with touch emulation separately. Report actual mobile hardware results separately if available. No per-pointer React render, second perpetual animation loop or synchronous GPU readback is introduced.

- **R11** — Replaced by R17.

- **R12** — Replaced by R18.

- **R13** — Replaced by R19.

- **R14 — One brush, full depth.** Submit overlapping valid contacts along the same ray through the entire bounds depth using the existing single-tree solver. Cover front and back, off-axis and rotated rays in pure tests. Clear with an empty list on lift. Keep camera, parameters and tree generation independent of the brush.

- **R15** — Replaced by R20 after the second live trial.

- **R16 — Dormancy.** No recurring callbacks or contact uploads for a calm, settled tree in either mode. Coalesce changes to one submission per frame, avoid resubmitting unchanged strokes and let the renderer alone drive recovery.

- **R17 — Live proof.** Try edge, mid-crown, slow, brisk and foreground strokes across Oregon white oak, Silver birch, Norway spruce and European beech. Inspect desktop 1280 × 900 and phone 390 × 844 stills before, during and after dragging on at least two presets. The crown visibly moves. Check that the controls stay legible, the canvas rectangle stays fixed and switching to Orbit restores camera drag.

- **R18 — Access.** Operate either mode by keyboard and announce the active mode. Escape returns to Orbit before Studio panel dismissal. Keep visible selection beyond hue alone, 44 px minimum targets and access with panels closed.

- **R19 — Verification.** Run focused tests, typecheck, site build and independent Main Claude review to SHIP. Record measurements, gate limits, review disposition and the draft PR checks in [the result](../evidence/studio-limb-contact-poke/RESULT.md).

- **R20 — Steady brush.** Orbit and Push branches are explicit, mutually exclusive choices. A cue explains the first stroke. Hover and drag show only a translucent circular halo. Reversing direction at the same point leaves the halo unchanged and reverses the physical push. Pressing starts with a forward force. Lift ends the gesture. No persistent obstacle, tuning controls or separate release action.

## Boundaries

In scope are the Studio controls, camera-aware brush, SVG guide, Whole and Bare views, gesture isolation, live evidence and tests. Keep the changes to Studio and the TypeScript render wrapper.

**Out of scope**

- New contact physics, collision solvers, inverse kinematics or changes to botanical growth.
- Breaking branches, permanent damage, pruning, deformation history or saved contact state.
- Individual twig or leaf-card collision beyond the existing simulated limb hierarchy.
- Mesh picking, GPU depth readback, selectable depth layers or a 3D transform gizmo.
- Multiple simultaneous obstacles, independently simulated fingers, Grove or Landscape controls.
- A renderer-level translucent material or an additional WebGPU drawing pass.
- A general camera-input redesign or dependency on the broader Studio reorganization.

## Decision Context

**13 Dec 2026, after Daniel tried Draft PR #209.** Daniel said “i don't understand how pushing works doesn't seem intuitive?” and “what is pin? i don't getit”. His request for a direct, human-centred experience supersedes the earlier single sphere, settings and Pin obstacle design in this same draft. Remove persistent state and its Release button. Offer Orbit and Push branches together and let go to end every push. Keep Shift for pan, the existing camera binding.

**13 Dec 2026, calibration.** On the age-20 oak the old single mid-plane sphere gave weak feedback at the crown edge. A stroke through the same screen position can cross limbs at several depths. The physics accepts multiple contacts and scales their effect quadratically with proximity. Covering the projected depth interval and increasing reach and force gave clearer motion in the four-preset trial. The SVG remains a small input cue, with no extra render pass. The solver still determines deformation and recovery.

**13 Dec 2026, after Daniel tried the revised brush.** Daniel said “the arrow pushing is very jittery”. Remove the arrow and its rotation from the guide. Keep the eight-pixel force transition and spring response that Daniel liked. A longer transition would delay the sideways push on short strokes.

Keep TwoTrees, versions and changelog untouched. Main Codex builds, Main Claude reviews. The host accepted the recorded local GPU contention without another run of unchanged Rust suites for this UI revision. The cold-first-frame discrepancy stays documented separately from warmed recovery.

## Verification Commands

Run from the repository root on the implementation branch. Keep hardware GPU sessions serial.

### Focused development checks

```bash
npx vitest run packages/render/limb-poke.test.ts
npx vitest run packages/render/rust-stage.test.ts
npx vitest run packages/render/contact.test.ts
npx vitest run packages/render/orbit.test.ts
npx vitest run apps/studio/limb-poke.test.ts apps/studio/studio.test.ts
npm run site:build
npm run typecheck
```

Check existing solver behaviour with the narrow contact test group when validating integration.

```bash
cargo test --profile ci -p telperion-render --lib wind::contact::tests
```

### Live Studio proof

```bash
npm run dev
```

Open the served root page using a hardware-WebGPU-capable browser.

1. Select an Oregon white oak at age 20, record its seed, set wind to zero and frame the tree.
2. Inspect the resting Bare tree, press a reachable bough, sweep sideways and release. Observe recovery and return to demand-driven idle.
3. Repeat in Whole view. Verify that foliage follows the displaced limbs.
4. Check the first-use cue, steady halo, directional branch motion, release, Escape and return to Orbit.
5. Repeat with wind enabled and on a differently sized specimen.
6. Exercise desktop mouse, Shift-pan, wheel, touch, pointer cancellation, drawer changes, tree replacement and Leaf view.
7. Measure the ten-second sweep and inspect both required viewport sizes. Capture the canvas separately from the overlay for deformation comparisons.

Use focused single-tree browser checks. No forest capture is required.

Store reusable verification code and compact findings in the spec's evidence directory. Keep raw performance output and working screenshots under its ignored `raw/` directory, following `docs/evidence-retention.md`.

### Closing checks

Run the two guards before the gate.

```bash
cargo test --profile ci -p telperion-core --test generation_limit_guard
cargo test --profile ci -p telperion-render --lib compile_size
```

Verify the committed, clean implementation through the repository gate, using `--full` for final pull-request verification.

```bash
telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full
```

Run independent Main Claude implementation review through the repository's prescribed 8 GB, two-thread review queue.

## Open Questions

None.

## Friction

On 13 Dec 2026, the session browser could not access hardware WebGPU (one minute). Chromium initially failed Vulkan or Skia setup (two minutes). Firefox lost its device mid-run and the gate queued for 93 seconds. Software compositing then omitted the canvas from screenshots and overlapping native checks reported device refusals (two minutes). The successful route used Playwright headless Chromium with GL compositing and Vulkan WebGPU, serialized separately from native GPU tests. The final sheet and reproduction notes are in [the result](../evidence/studio-limb-contact-poke/RESULT.md). On the second pass the session browser stalled for about a minute. Two proof launches also timed out waiting for the Push button (40 seconds total, cause unknown). The same serial Chromium setup then worked. One more pen probe timed out (20 seconds) while another browser held the GPU and passed when it exited. Capture page text with future readiness failures. Two optional halo checks timed out waiting for Push (40 seconds total). Another Chromium client exited between them but Studio still reported GPU startup failure. Check graphics and compute processes and stop at the GPU error screen on future runs. These are local adapter and driver issues. Leave generator and renderer policy unchanged.

## Spec Digest

| | Decision |
|---|---|
| `[inferred]` | Full-depth brush with 17% radius, 0.75 radius spacing, force 8 and eight-pixel direction blending |
| `[inferred]` | Segmented modes, projected translucent indicator, 44 px touch targets and measured 60 fps target |
| **Experience** | Drag through the crown and let go to watch the tree recover |
| **Proof** | Real canvas deformation, spring recovery, wind composition, gesture isolation, zero idle callbacks and both viewport checks |
| **In** | Studio input, projection, controls and indicator |
| **Out** | New physics, generator changes, damage, mesh picking and forest interaction |
| **Owner decisions** | None outstanding |
