---
id: studio-limb-contact-poke
after: [interactive-limb-contact-response]
title: Push, brush and pin live branches in Tree Studio
---

## Goal & Context

Let someone reach into a tree in Tree Studio, brush a bough aside with their finger or mouse, and watch it spring back under its own weight and stiffness. Let them leave a sphere resting against the crown, orbit around the result, and release it again.

The interaction should feel immediate enough to play with. A first-time visitor should discover it without opening a parameter catalogue or understanding the wind solver.

The underlying physics shipped in `interactive-limb-contact-response` (#191, `c07614237`). This spec gives that capability a human interface on the existing Studio canvas.

**Source baseline:** `origin/master` at `62a2f94b236dbffc98a2325b976274eba03591c2`. Studio now has Trees · Blend · Sculpt · All Traits · AI Fit · Scene (#205) and unified colour pickers (#206). Explore means Blend in this revision. Daniel approved radius, force, pinning, placement and gesture defaults. The performance target remains inferred.

## Design & Architecture

### Existing contact pipeline

Use the existing single-tree renderer end to end.

```text
Tree Studio
  Push branches control
  Canvas pointer gesture
    Stage.setContacts([contact])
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

Keep `createStage` as the sole owner of canvas pointer capture, camera state, frame scheduling and contact submission. Studio supplies the selected tool and its settings. The stage reports discrete state changes and projected overlay geometry.

A proposed interface is:

```ts
export interface LimbPokeSettings {
  enabled: boolean;
  pin: boolean;
  radiusFraction: number;
  strength: number;
}

export interface LimbPokeOverlay {
  x: number;
  y: number;
  radius: number;
  state: "preview" | "pressing" | "pinned";
}

export interface LimbPokeControls {
  configure(settings: LimbPokeSettings): void;
  release(): void;
}
```

`[inferred]` Expose the controller through an additive stage option or member. Existing stage callers retain their present behaviour without supplying any interaction settings. Keep the public `Stage.setContacts` and `Renderer.setContacts` contracts intact.

Store the latest successfully submitted bounds inside the stage, updating them on `setTree`, growth `draw` and `drawUnfolding`. The controller must use the tree actually on the canvas.

Do not introduce a second independent input listener in React. Per-pointer movement belongs in the stage controller, with an imperative overlay update through a ref. React state handles tool selection, settings, availability and pin status.

### Mapping the pointer into the tree

Use a camera-facing plane through the current tree's bounds centre. This provides a predictable stroke through the crown from any orbit angle.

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

A pan changes the camera target. Keep the interaction plane anchored to the tree's bounds centre so panning cannot silently move the sphere to another depth.

Reject an invalid projection, degenerate canvas, missing bounds or non-positive depth. Clear any active transient contact and report that the tree needs reframing if the camera is beyond the interaction plane.

### Radius and force

Define `S` as the largest extent of the submitted tree bounds. Use tree-relative radius settings so the interaction works across saplings, mature trees and fantasy-scale specimens.

| Setting | Initial value | Control |
|---|---:|---|
| Radius | `0.10 × S` | Continuous range from `0.025 × S` to `0.25 × S`, labelled in metres |
| Push | `1.0` | Continuous range from `0.1` to `4.0`, labelled from Gentle to Firm |
| Pin obstacle | Off | Toggle |

These ranges describe the Studio instrument. They impose no generator or renderer limits.

A stationary press pushes into the screen along the camera's forward direction. During a stroke, derive the direction from the most recent meaningful displacement in the interaction plane. Retain the last direction while the pointer rests.

`[inferred]` Blend the initial forward push into the stroke direction over the first eight CSS pixels of travel. Ignore subpixel jitter when updating direction. Keep the resulting vector normalized before multiplying it by strength.

This gives a tap a physical effect, lets a horizontal brush move a bough sideways and keeps a resting sphere exerting a stable force.

A pin retains its tree-space centre, radius and push direction. Orbiting or zooming changes only its projected appearance. Adjusting radius or strength while pinned updates the held contact immediately.

The existing solver supplies all damping, stiffness, bending limits, wind interaction and recovery. Do not add a displacement animation, procedural shake or separate spring.

### Contact indicator

The existing renderer exposes contact-driven deformation. Its single-tree shader contact uniform enables posed geometry in calm. The inspected code contains no visual sphere primitive for the contact itself.

Add a lightweight, pointer-transparent Studio overlay aligned to the canvas. Render one projected sphere with SVG or CSS and a ref, above the tree and below Studio controls.

Use the same camera basis to project the stored centre back into CSS coordinates. At camera-space depth `z`, its approximate screen radius is:

```text
radiusPx = radiusMetres * rect.height / (2 * z * tan(verticalFov / 2))
```

Reproject a pin when the camera changes, after a resize and after reframing. Hide the indicator when projection is invalid or the sphere is entirely outside the viewport. Keep the release action accessible.

The overlay is a screen-space guide. It does not claim scene-depth occlusion or an exact collision hit.

### Scheduling and lifecycle

Reuse `createStage`'s existing event-driven `schedule` and `tick`.

- Coalesce pointer samples into the latest pending contact for each display frame.
- Submit through the same `setContacts` path before drawing.
- Avoid resubmitting an unchanged stationary or pinned sphere.
- Flush a release or cancellation before a stale queued stroke can restore the contact.
- Stop overlay updates when neither a preview nor a held sphere is visible.
- Dispose pointer state, pending samples, overlay references and listeners with the stage.

`WindSolver::touched()` remains true for a nonempty contact list, including a sphere reaching no limb. A resting pin therefore keeps the existing browser wind clock active. Empty contact lists still permit recovery until `contact_motion` settles.

**Idle means no held contacts, no residual motion, no wind, no moving light and no pending redraw.** Under those conditions the interaction adds zero recurring animation callbacks, solver work or contact uploads.

Clear transient and pinned contacts on successful tree replacement, growth playback, entry into Leaf view, entry into Explore, timing measurement and stage disposal. Clear an active stroke on pointer cancellation, lost capture, window blur or document hiding.

A failed submission must retain the renderer's original error message. Release any previously held Studio contact when possible, clear the misleading overlay and surface the failure through Studio's existing error handling.

## UX & Interaction Design

### One discoverable tool

Place a compact **Push branches** pill in the canvas controls, using a hand-and-branch outline icon and the existing Studio glass treatment.

The default canvas remains in orbit mode.

| State | Control | Canvas feedback |
|---|---|---|
| Off | Push branches | Existing grab cursor |
| Armed | Push branches · active | Crosshair and faint radius preview on mouse hover |
| Pressing | Active pill | Illuminated sphere and directional highlight |
| Pinned | Pinned · Release | Persistent sphere with a small pin mark |
| Unavailable | Disabled with reason | No sphere or contact |

Activating the tool requires one click or tap. The settings chevron opens the compact options surface independently. A first-use hint reads **“Drag through the crown. Let go to release.”**

The hint changes to **“Place a sphere. Release it whenever you like.”** when Pin obstacle is enabled.

Keep a visible **Release** action whenever a pin exists. The user should never need to find a hidden setting to stop a held force.

### Desktop · 1280 × 900

`apps/studio/GrowerDev.tsx` owns the canvas, header, drawer and Dock. `apps/studio/grower-dev.css` currently reserves 366 px for the open side panel and 143 px for the footer.

Anchor the pill near the lower-left corner of the unobstructed canvas, 16 px inside its usable rectangle and clear of the Dock, its progress label and the header.

```text
┌───────────────────────────────────────────────────────────────┐
│ Tree Studio                Tree · age              Hide panel │
├─────────────────────────────────────────────┬─────────────────┤
│                                             │                 │
│                   crown                     │  Tree tools     │
│                      ◯                      │                 │
│                     ╱                       │                 │
│                   trunk                     │                 │
│                                             │                 │
│  [ Push branches ▾ ]  [ Release ]           │                 │
├─────────────────────────────────────────────┤                 │
│  Age          Grow / Wind       Seed / View │                 │
└─────────────────────────────────────────────┴─────────────────┘
```

The options surface opens upward from the pill, approximately 240–264 CSS px wide.

```text
┌──────────────────────────────┐
│ Push branches             ×  │
│                              │
│ Radius                1.2 m  │
│ ━━━━━━━━━●━━━━━━━━━━━━━━━━  │
│                              │
│ Push                   1.0×  │
│ ━━━━━━━●━━━━━━━━━━━━━━━━━━  │
│ Gentle                 Firm  │
│                              │
│ ◯ Pin obstacle               │
└──────────────────────────────┘
```

Keep the pill reachable when the desktop panel is hidden. The current closed-panel CSS hides `.dock`, so the interaction must have a canvas-level home.

### Phone · 390 × 844

Studio currently starts with the panel closed on mobile. The Dock occupies the lower region, and the canvas uses a separately sized, offset rectangle.

Place the same control just inside the lower-left edge of the usable canvas. Keep the action row to one line and leave the central crown free for a finger.

```text
┌───────────────────────────┐
│ Tree Studio    Show panel │
│ Tree · age                │
├───────────────────────────┤
│                           │
│          crown            │
│             ◯             │
│            trunk          │
│                           │
│ [Push branches ▾] [Release]│
├───────────────────────────┤
│ Age                       │
│ Grow In · Play Year       │
│ Wind                      │
│ Seed · View · Reframe     │
└───────────────────────────┘
```

Open settings as a compact floating sheet over the lower controls with a safe-area inset. Keep the canvas rectangle unchanged. Dismiss settings when a stroke starts on the canvas, while allowing that same touch to begin the push.

When the mobile tree-tools drawer opens, disarm transient interaction and keep any release action reachable. Do not squeeze tool controls into the short preview above the drawer.

Use touch targets of at least 44 × 44 CSS px. The sphere's outline must remain legible around the contact point even when the finger covers its centre.

### Gesture arbitration

The existing `rust-stage.ts` uses bare drag for orbit, Shift-drag for pan and wheel for zoom. It captures one pointer and currently has no two-finger camera gesture implementation.

Preserve Shift-drag. A separate desktop shortcut is unnecessary.

| Input | Orbit mode | Push mode |
|---|---|---|
| Primary mouse drag | Orbit | Push sphere |
| Shift + primary drag | Pan | Pan |
| Wheel or trackpad scroll | Zoom | Zoom when no stroke is active |
| One-finger drag | Orbit | Push sphere |
| Pen contact | Orbit | Push sphere |
| Pointer release | Finish camera move | Release or pin |
| Escape | Existing Studio behaviour | Dismiss settings, release pin or exit tool, in that order |

`[inferred]` Latch the gesture owner on pointer down. Changing Shift during a stroke cannot convert an existing push into a camera movement.

When a second touch arrives during a push, cancel the transient contact and suppress further single-pointer work until all involved touches lift. A subsequent fresh touch starts normally. Preserve any existing two-finger camera behaviour if another Studio change has introduced it by implementation time.

Keep `touch-action: none` on `.gd-canvas`. Settings, buttons and Dock gestures never reach the stage.

A successfully placed pin returns the canvas to camera interaction while keeping **Pinned · Release** visible. Selecting Push branches again allows the user to reposition the single sphere. Releasing the pin clears the force immediately.

### Visual language

Reuse the dark glass, pale green `--accent`, type scale and focus treatment in `apps/studio/grower-dev.css`.

`[inferred]` Give the sphere:

- A thin pale-green rim with a restrained dark outer keyline for contrast against sky and leaves.
- A translucent radial fill, with roughly 5% opacity at preview and 10–14% while pressed.
- A short brighter arc in the push direction.
- A small pin mark when held.
- No permanent crosshair, debug axes, opaque ball or decorative particle effects.

The overlay should make the interaction readable while leaving the actual branch movement as the most visible event.

### Accessibility and composability

Use native buttons and range inputs with explicit accessible names, `aria-pressed`, `aria-expanded`, keyboard focus and value text. Announce mode and pin changes through a polite status region. Never announce individual movement samples.

Update the canvas's existing camera-only `aria-label` to describe the current interaction. Integrate Escape handling with `GrowerDev.tsx`'s existing keyboard listener so a handled interaction Escape cannot also close the drawer.

`[inferred]` Keep Studio-specific presentation in a focused `apps/studio/LimbPoke.tsx` component and scoped styles. The component receives state and callbacks and can move into the canvas-tool slot supplied by `studio-ui-reorganization`.

No dependency on that spec's unpublished component names, layout or completion order is required. If its shared tool surface has landed, use it and retain the same interaction contract.

## Acceptance Criteria

- **R1 — Playable calm contact.** On a live Whole or Bare tree with wind at zero, enabling Push branches and dragging across a reachable bough visibly deflects the branch and its attached descendants. Releasing it produces damped recovery through the existing solver. A canvas-only comparison with the indicator excluded demonstrates that tree pixels change while pressed and return to the original calm image after settling.

- **R2 — Existing physics.** Every physical interaction uses the existing single-tree `setContacts` pipeline. A renderer spy observes one valid contact during a stroke and an empty list on release. There is no second solver, manual vertex displacement, tree regeneration, parameter mutation or species-specific contact logic.

- **R3 — Sustained obstacle.** With Pin obstacle enabled, a press or drag followed by release leaves one sphere exerting its held force. The tree remains displaced where contact reaches a limb. Orbiting, zooming and reframing preserve the stored tree-space centre and direction. Release removes the sphere and initiates recovery.

- **R4 — Useful controls.** Radius and Push independently change the packed radius and force magnitude. A stationary press produces a nonzero push. A horizontal brush generates a correspondingly directed force. Radius and strength edits affect an existing pin without rebuilding the tree.

- **R5 — Correct projection `[inferred]`.** Pure tests cover centred and off-centre pointers, multiple yaw and elevation values, pan, zoom, non-square canvases, canvas offsets and DPR 1 and 2. Projecting an unprojected centre back to the canvas differs by at most one CSS pixel. The projected indicator follows camera motion and resize. Invalid projection never submits nonfinite values.

- **R6 — Exclusive gestures.** Automated pointer tests establish that a push does not change camera pose, a camera gesture does not submit transient contacts, Shift-drag continues to pan and wheel zoom remains available outside an active stroke. Pointer cancellation, lost capture, a second touch, blur and release outside the canvas leave no stuck transient force. Control interactions never start a camera or contact gesture.

- **R7 — Wind composition.** Repeat the interactive test with nonzero wind. A reached bough visibly responds to the additional push and continues natural sway after release. The Wind setting and scene row remain unchanged. Existing calm-rest, wind-addition and invalid-contact tests remain green.

- **R8 — Lifecycle and errors `[inferred]`.** Leaf view, Explore, timing, tree replacement, growth playback and disposal cannot leave a stale Studio sphere active. Switching back to an eligible view permits a fresh stroke. A simulated binding rejection surfaces its message and leaves no misleading active indicator. Rapid release before the next animation frame cannot resurrect a queued contact.

- **R9 — Dormancy.** Extend `packages/render/rust-stage.test.ts`'s mocked frame queue. Once calm and settled, both the disabled tool and an armed tool with a stationary or absent pointer schedule zero recurring animation callbacks and make zero repeated contact submissions. A held pin submits only when its data changes. After release, the stage continues while the renderer requests frames and stops when it returns false.

- **R10 — Responsive performance `[inferred]`.** On the repository's RTX 3080 reference machine using hardware WebGPU, drive a ten-second continuous sweep on a reproducible age-20 Oregon white oak at 1280 × 900. Target 60 fps, with at least 57 displayed frames per second on a 60 Hz display and a 95th-percentile frame interval of at most 20 ms. Record the same scene's baseline, adapter, browser, DPR, seed, age and measured frame intervals. Measure the interaction at 390 × 844 with touch emulation separately. Report actual mobile hardware results separately if available. No per-pointer React render, second perpetual animation loop or synchronous GPU readback is introduced.

- **R11 — Visual and touch proof.** Inspect live Studio at 1280 × 900 and 390 × 844. Verify off, armed, pressing, settings-open, pinned and released states. The tool remains reachable, the crown remains legible, the sphere is visible against both sky and foliage and the controls neither overlap nor clip. Toggling the tool, opening its settings and pinning produce zero change to the canvas bounding rectangle. Verify camera interaction after every release. View every still used to support the verdict.

- **R12 — Accessible and reusable `[inferred]`.** Keyboard users can enable or disable the tool, operate both sliders, select pinning, release a pin and dismiss settings. The active mode is distinguishable without colour alone. Touch targets meet the specified minimum. The control remains usable with the desktop drawer hidden and the mobile drawer closed. Existing Studio controls and the existing stage API remain operational.

- **R13 — Verification `[inferred]`.** Named tests, type checking, both repository guards and the workspace gate pass. Independent implementation review returns `SHIP`. Record the live interaction evidence, measurements, review disposition and any friction under `.flow/evidence/studio-limb-contact-poke/`.

## Boundaries

**In scope**

- One directly manipulated contact sphere on the current Studio tree.
- Camera-aware placement, directional brushing, adjustable radius and force, pinning and release.
- Whole and Bare views, existing wind and lighting, desktop and touch.
- Minimal additive stage integration and a lightweight Studio indicator.
- Tests, live interaction proof and performance evidence.

**Out of scope**

- New contact physics, collision solvers, inverse kinematics or changes to botanical growth.
- Breaking branches, permanent damage, pruning, deformation history or saved contact state.
- Individual twig or leaf-card collision beyond the existing simulated limb hierarchy.
- Mesh picking, GPU depth readback, selectable depth layers or a 3D transform gizmo.
- Multiple simultaneous obstacles, independently simulated fingers, Grove or Landscape controls.
- A renderer-level translucent material or an additional WebGPU drawing pass.
- A general camera-input redesign or dependency on the broader Studio reorganization.

The single-sphere scope belongs to this interaction design. It does not constrain the existing renderer's multi-contact API.

## Decision Context

Daniel approved the single sphere, SVG guide, settings and limits, Escape priority, and lower-left horizontal .gd-canvas-tools row with a visible Release action on 13 Dec 2026. Keep TwoTrees, versions and changelog untouched. Blur and hiding also release pins. The designated builder is Main Codex and review uses Main Claude for an independent family. See [verification](../evidence/studio-limb-contact-poke/RESULT.md).

**Use the tree's central depth plane.** The single-tree renderer already supplies bounds and a camera pose. Placing a sphere through the bounds centre provides a stable gesture across camera angles without exposing tree geometry to JavaScript. Some visible twigs will sit outside that plane or outside the simulated hierarchy. Radius adjustment and orbit give the user control over reach.

**Preserve Shift-drag.** The verified stage uses Shift for pan. Reassigning it would remove an existing camera operation. A persistent toggle works on mouse, pen and touch.

**Use a projected overlay.** The existing visual pipeline renders limb response and its shadows. A Studio overlay adds the missing manipulation cue without changing tree shaders, geometry or render passes.

**Treat a pin as active simulation.** `WindSolver::touched()` includes any nonempty contact list. Clearing an unreached pin would change its meaning, particularly when moving limbs can later enter its radius. Dormancy applies after release and settling.

**Use the existing recovery time.** The retained evidence for #191, `.flow/evidence/interactive-limb-contact-response/RESULT.md`, reports an age-20 oak with 384 simulated limbs, exact recovery of sampled calm pixels and browser dormancy 25.7 seconds after release in its tested scenario. These are prior measurements. This spec does not assume every tree settles within that duration or claim that the new Studio interaction has already been measured.

**Tune the instrument through live play.** The owner chose the radius and push ranges. Stroke blending, indicator opacity and performance thresholds are inferred design choices. Verify their usefulness on contrasting tree sizes before closing the spec. Keep adjustments generic across supported parameters and record the final values and evidence.

## Verification Commands

Run from the repository root on the implementation branch. The new test files below are proposed deliverables.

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
4. Pin a sphere against the crown, orbit around it, adjust radius and strength, then release.
5. Repeat with wind enabled and on a differently sized specimen.
6. Exercise desktop mouse, Shift-pan, wheel, touch, pointer cancellation, settings, drawer changes, tree replacement and Leaf view.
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

None. The proposed interaction is implementable through the existing contact API. Instrument calibration and visual polish can be settled through the specified live checks.

## Friction

On 13 Dec 2026, the session browser could not access hardware WebGPU (one minute). Chromium initially failed Vulkan or Skia setup (two minutes). Firefox lost its device mid-run and the gate queued for 93 seconds. Software compositing then omitted the canvas from screenshots and overlapping native checks reported device refusals (two minutes). The successful route used Playwright headless Chromium with GL compositing and Vulkan WebGPU, serialized separately from native GPU tests. The final sheet and reproduction notes are in [the result](../evidence/studio-limb-contact-poke/RESULT.md). These are local adapter and driver issues. Leave generator and renderer policy unchanged.

## Spec Digest

| | Decision |
|---|---|
| `[inferred]` | Bounds-centred interaction plane, radius initially 10% of tree extent, unit push, drag-direction blending and one active sphere |
| `[inferred]` | Canvas-level glass pill, projected translucent indicator, 44 px touch targets and measured 60 fps target |
| **Experience** | Push a real bough, brush through the crown, pin an obstacle and watch the tree recover |
| **Proof** | Real canvas deformation, spring recovery, wind composition, gesture isolation, zero idle callbacks and both viewport checks |
| **In** | Studio input, projection, controls and indicator |
| **Out** | New physics, generator changes, damage, mesh picking and forest interaction |
| **Owner decisions** | None outstanding |
