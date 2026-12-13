---
id: studio-environment-and-pruning
title: Place obstacles and prune a growing tree in Tree Studio
---

## Goal

Let a person discover how a tree responds to its surroundings and to damage by playing with it in Tree Studio.

Open the **Scene** tab, switch to **Obstacles & Pruning**, choose **Sunlit Alcove**, and watch a young beech lean towards the opening. Move the roof, replay the years and compare the result. Choose **Topped Trunk**, see the trunk cut at age 25, and watch dormant buds wake and a new leader emerge. Then try the same tools on the tree already being sculpted.

The owner asked to make the existing generator capabilities playable in Studio, each in its own spec. This spec brings together two capabilities that already share the same annual growth session.

- `fn-16-environment-and-damage-response`, merged in #195, adds solid sky occluders and cuts with trait-driven regeneration.
- `directional-light-phototropism`, merged in #201, makes the direction of incoming sky light influence growth even where the local irradiance gradient is flat.

The product is the actual tree growing through the edited conditions. Every displayed year must come from the botanical cycle. A static deformation, a clipped mesh or a scripted replacement crown cannot demonstrate the feature.

## Design & Architecture

### 1. Existing contracts

Verified against `origin/master` at `9d43e87ca59a47ec7769d7e0eb6c91b29a011053`.

| File | Existing capability |
|---|---|
| `crates/telperion-core/src/mesh.rs` | `mesh::drawn(&Family)` builds a complete tree. `mesh::GrowthSession` exposes `begin`, `set_occluders`, `cut`, `grow_to`, `committed`, `horizon`, `drawn`, `drawn_growth` and `crown_summary`. |
| `crates/telperion-core/src/pipeline/grow/engine.rs` | Internal `GrowthSession` owns the arena, light, growth and annual state. It validates occluders before advancing and applies cuts to the summer sagged pose. |
| `crates/telperion-core/src/pipeline/grow/solid.rs` | `Solid::cuboid` and `Solid::from_world` construct convex regions in tree-local growth coordinates from Y-up world metres. `Occluder` pairs a solid with attenuation. |
| `crates/telperion-core/src/pipeline/grow/damage.rs` | `CutOutcome` reports severed axes, removed segments, carbon and reserve. A cut follows the first intersection of a living centreline with a region and removes what that axis carried. |
| `crates/telperion-core/src/pipeline/grow/light.rs` | `LightField::side_light` evaluates directional sky availability. Occluders also enter the irradiance sweep and sampling. |
| `crates/telperion-core/src/pipeline/grow/convert.rs` | Converts growth coordinates to rendered Y-up coordinates, applies seasonal elongation, rosette establishment, scale and supernatural writhe. |
| `crates/telperion-wasm/src/lib.rs` | Standalone generator ABI with request, build and output buffers. Studio's live renderer maintains its own growth session. |
| `crates/telperion-render/src/web.rs` | `WebRenderer::set_tree` parses a family, calls `mesh::drawn`, submits it and requests a redraw. `set_scene` controls rendering conditions. |
| `crates/telperion-render/src/web/growing.rs` | `WebGrowth` owns `mesh::GrowthSession`. `WebRenderer` exposes `beginGrowth`, `growTo`, `drawGrowth` and `drawUnfolding`. |
| `packages/render/render.ts` | `Renderer` and `Growth` wrap the renderer's wasm-bindgen exports, including family serialization through `wire`. |
| `packages/render/rust-stage.ts` | `createStage` owns the canvas, orbit state, pointer capture, frame scheduling, growth wrapper and disposal. |
| `apps/studio/GrowerDev.tsx` | Owns the editor state, stage, submission queue, error recovery, tabs and camera requests. |
| `apps/studio/grow-in.ts` | `draw`, `drawEach`, `stageRun` and `Held` implement immediate builds, incremental Grow In, seasonal Play Year and cancellation. |
| `apps/studio/Dock.tsx` | `AgeDial`, `position` and `years` implement the existing age scrubber alongside playback, seed, view and frame controls. |

The public core API is already sufficient for the two botanical operations.

```rust
impl mesh::GrowthSession {
    pub fn set_occluders(&mut self, occluders: Vec<Occluder>);

    pub fn cut(
        &mut self,
        region: &Solid,
    ) -> Result<CutOutcome>;
}
```

There is no public `Cut` object to manufacture and no separate public `Engine` to instantiate. Studio schedules calls to this session.

### 2. Environment belongs beside the family

**[inferred]** Introduce an editor-owned `Environment` value alongside `GrowerParams`. Keep the existing `Family` schema, preset tables, catalogue and recipe wire format unchanged.

Proposed TypeScript contract, with narrow validation at the Rust boundary.

```ts
type Point = readonly [number, number, number];

type Obstacle = {
  id: string;
  center: Point;
} & (
  | {
      kind: "box";
      size: Point;
      yaw: number;
    }
  | {
      kind: "sphere";
      radius: number;
    }
  | {
      kind: "cylinder";
      radius: number;
      height: number;
    }
);

type CutRegion =
  | {
      kind: "plane";
      point: Point;
      outward: Point;
    }
  | {
      kind: "box";
      center: Point;
      size: Point;
      yaw: number;
    };

interface CutEvent {
  id: string;
  year: number;
  region: CutRegion;
}

interface Environment {
  obstacles: readonly Obstacle[];
  cuts: readonly CutEvent[];
}
```

All dimensions are metres, positions are Y-up world coordinates, yaw is radians internally, and the editor displays degrees. Use stable IDs for selection, undo and same-year event ordering.

Walls, roofs and boxes share the box representation. An alcove is a composition of independently editable solids. Shape labels and scenario names live in Studio.

The empty environment takes the existing build path unchanged.

```text
Tree Studio
  Family + Environment
    ├─ Empty → existing setTree / existing playback
    └─ Edited → existing GrowthSession
                  install obstacles
                  advance through scheduled cuts
                  draw the requested age
                  submit through the existing renderer
```

Do not add obstacle or pruning controls to species traits. The phototropism trait remains a property of the tree. Studio's sun, exposure and wind remain properties of the rendered scene.

### 3. Solid construction and validation

**[inferred]** Add a small typed scene-input module in `crates/telperion-render/src/web/` with independently testable, platform-neutral geometry conversion where needed.

Use the core's existing constructors.

- Boxes use `Solid::cuboid([0.; 3], 0., center, half, yaw)`.
- A horizontal topping cut at height `h` uses `Solid::from_world([0.; 3], 0., &[([0., h, 0.], [0., -1., 0.])])`.
- A branch cut uses a small bounded region positioned across the chosen axis. Its preview shows the complete region.
- Cylinders use a deterministic convex approximation with radial planes and two caps.
- Spheres use a deterministic convex approximation with evenly distributed outward-facing planes.

Use the same convex geometry for drawing, hit testing and botanical input. Begin with a 24-sided cylinder and an 80-face geodesic sphere. Measure the approximation and cost before freezing the tessellation. Document the maximum radial deviation in the implementation evidence.

Set occluder attenuation to `f64::INFINITY` in Rust. Display transparency is independent of optical attenuation. No JavaScript infinity needs to survive JSON serialization.

Reject non-finite coordinates, non-positive dimensions, invalid normals, unsupported shape definitions and invalid event years. Preserve the core's named refusal when an obstacle encloses the root collar or a cut would leave no tree.

### 4. Extend the existing renderer Wasm handle

**[inferred]** Extend `WebGrowth` and `WebRenderer` in `crates/telperion-render/src/web/growing.rs`, with scene conversion and picking in focused neighbouring modules.

Proposed browser-facing signatures.

```ts
interface Growth {
  // Existing growth methods remain available.
  setObstacles(obstacles: readonly Obstacle[]): void;
  cut(region: CutRegion): CutOutcome;
  pickWood(ray: Ray, tolerance: number): WoodHit | null;
}

interface Renderer {
  setEnvironmentPreview(preview: Preview | null): void;
  worldRay(ndcX: number, ndcY: number): Ray;
}
```

The generated binding may carry typed JSON for the small scene descriptions and results, following the existing renderer convention. Keep the actual tree, arena, curve and picking computation inside Rust.

Expose `CutOutcome` in Studio using the core's existing counts and units. Keep a structured error path for invalid geometry and failed growth.

Extend `packages/render/render.ts` and the growth wrapper in `packages/render/rust-stage.ts` together. Every new operation must preserve the existing handle's disposal semantics.

The standalone `crates/telperion-wasm` ABI needs no change for this Studio feature. Both normal and edited Studio trees already enter the generator through the Rust renderer's own Wasm module.

### 5. Deterministic event playback

**[inferred]** Extend `apps/studio/grow-in.ts` with a small event scheduler and expand `Held` and `Job` to include the environment identity, playback position and applied-event cursor.

The timeline has one precise meaning.

1. Obstacles stand from germination.
2. A cut at year `Y` occurs after growth through year `Y`, in its whole-year summer pose.
3. At `Y`, the default displayed state includes the cut.
4. Each following year grows from the surviving tree.
5. Cuts in the same year execute in insertion order.

`GrowthSession::grow_to` advances to `ceil(age)`. Its `drawn` methods accept ages within the last committed year. A cut must therefore follow the requested display age, independently of whether the engine has already committed the year.

For a cut at year 25:

| Requested age | Display |
|---|---|
| 24.70 | Uncut tree unfolding towards age 25 |
| 25, Before | Whole summer tree immediately before the cut |
| 25, After | Same summer tree immediately after the cut |
| 25.35 | The next year's growth on the survivor |
| 27 | Early regeneration |
| 40–45 | Subsequent crown and leader development |

Advance to each intervening event before growing to a later requested age. Never grow directly past a pending cut.

A backward seek, a change to an already-applied event, or a changed obstacle layout starts a fresh session and replays from seed. Reuse a compatible held session for forward playback within its horizon. Include normalized family inputs, environment values and horizon compatibility in the reuse decision.

Separate the playback cursor from the chosen end age. Preserve future events when scrubbing backwards. Extend the horizon by rebuilding through the same cycle when required.

The initial implementation may replay from seed on a backward seek. Measure this before introducing checkpoints or additional retained growth state.

Use `latestBuild`, the `current()` cancellation checks and measured settle-after-drag behaviour already in Studio. A superseded request must never reinstall its tree or overlays.

If growth or a cut fails, discard the affected session and preserve or restore the complete last successful editor state, including its environment. The internal `cut` implementation can complete multiple passes before returning an error.

### 6. Picking and coordinate fidelity

**[inferred]** Reuse Studio's actual camera and pointer ownership.

`packages/render/orbit.ts` already supplies `orbitOf`, `eyeOf`, `turn`, `pan` and `push`. The single-tree stage in `packages/render/rust-stage.ts` already captures pointers and updates the camera. `packages/render/camera.ts` belongs to the Grove interaction model and is unnecessary here.

`crates/telperion-render/src/camera.rs` defines `Camera::view_projection(aspect)` using a 38° vertical field of view, column-major matrices and WebGPU depth in `[0, 1]`.

Implement `worldRay` from the live Rust camera and surface aspect. Convert CSS pointer coordinates using the canvas bounding rectangle.

```ts
const x = 2 * (clientX - rect.left) / rect.width - 1;
const y = 1 - 2 * (clientY - rect.top) / rect.height;
```

Unproject through the actual view-projection transform. Use the resulting ray for ground placement, obstacle selection, handles and wood picking.

- Ground placement intersects `y = 0` and refuses intersections behind the camera or parallel to the ground.
- Obstacle selection takes the nearest positive intersection with the preview's actual convex faces.
- Handle drags intersect a constrained ground or vertical drag plane.
- Wood selection takes the nearest eligible living structural segment using a radius-aware ray intersection and screen-space touch tolerance.

The existing `WebRenderer::wood()` reads GPU budget and triangle reports. It does not expose branch coordinates.

For wood picking, add a narrow, opt-in core query behind `mesh::GrowthSession`. Reuse the committed summer sag and the segment-to-node correspondence already constructed in `pipeline/grow/convert.rs`. Return the selected rendered segment, hit fraction, corresponding botanical position and local axis direction.

The conversion stage applies world-axis conversion, rosette establishment, effective scale and writhe after growth. Preserve that mapping for editing. Do not assume a visible point can always be passed unchanged to `GrowthSession::cut`.

Keep any additional correspondence data lazy and scoped to active editing. Rebuild it after growth or a cut invalidates the pose. Do not serialize the whole skeleton to JavaScript or create a second conversion pipeline.

Cut mode pauses wind and presents the whole-year summer state before picking. Restore the previous view and wind setting on exit. Expose the structural picking pose clearly where presentation transforms displace the visible wood.

### 7. Render the environment in the existing WebGPU scene

**[inferred]** Add a small optional preview module to `crates/telperion-render`, owned by `Renderer`.

Use the live camera transform and the current depth attachment. In `crates/telperion-render/src/lib.rs`, `Renderer::draw_with` already draws the room followed by the vegetation pass. Draw environment annotations after the tree's opaque geometry and translucent details, before the final multisample resolve.

The preview consists of low-poly solid faces, outlines, selected handles and cut indicators.

- Depth-test against the tree and ground.
- Blend translucent obstacle faces without writing depth.
- Draw selected edges and handles with sufficient contrast against foliage and sky.
- Distinguish the removed side of a cut using directional hatching and an arrow.
- Exclude editor geometry from botanical bounds, sun shadows, wood selection budgets and tree-only output.
- Hide it in isolated Leaf view.
- Request a redraw through the existing `WebRenderer::frame` scheduling mechanism when the preview changes.

Allocate preview resources lazily. An empty scene requires no preview buffer, picking cache, overlay draw call, animation loop or environment serialization on the normal build path.

Obstacle dragging updates only the preview until the gesture settles. Commit one botanical replay and one undo entry per completed drag.

## UX & Interaction Design

### Entry and visual hierarchy

**Operator, 13 Dec 2026 (placement alignment for Studio playability plans A–D).** The editor lives inside the existing **Scene** tab behind a segmented switcher, `Lighting` | `Obstacles & Pruning`, so Studio keeps its exact six-tab bar (`Trees · Blend · Sculpt · All Traits · AI Fit · Scene`). This replaces the draft's own **Environment** destination; where the text below says "Environment" it means this panel.

Keep the editor in a dedicated `Environment.tsx` component with its own scoped styles, so a later shell can move its entry without changing growth, history, timeline or renderer code.

The inspector says once, in one line, what an obstacle is: it blocks the light a tree grows by, and it does not stop wood from growing through it (operator, 13 Dec 2026: keep the honest light-occlusion boundary).

Default tree sculpting keeps its current controls. An edited environment shows a compact status button such as **2 obstacles · 1 cut** that returns to the editor.

### Desktop · 1280 × 900

The tree occupies the main canvas. A slim inspector sits on the right and the existing age controls remain below the tree.

```text
 Tree Studio    European beech · 5y       Environment    Hide panel

 ┌─────────────────────────────────────┐ ┌───────────────────────┐
 │                                     │ │ Environment      Undo │
 │        ┌───────────────┐            │ │                       │
 │        │   roof        │            │ │ Try a scene           │
 │        └───────────────┘            │ │ [Alcove]  [Side wall] │
 │        ║           ↗ open sky       │ │ [Overhang][Top trunk] │
 │        ║        🌿                  │ │                       │
 │        ║       ╱                    │ │ Obstacles   Pruning   │
 │        ║      │                     │ │ + Add obstacle        │
 │        ║      │                     │ │ ▣ Back wall           │
 │ ───────╨──────┴──────────────────── │ │ ▣ Roof        selected│
 │                                     │ │                       │
 │  [Compare open sky]      [Reframe]  │ │ Height          5.0 m │
 └─────────────────────────────────────┘ │ Width           3.0 m │
                                         │                       │
 [▶ Grow]  1 ────●────────────── 45 yr   │ Clear environment     │
                                         └───────────────────────┘
```

Use the current Studio typography, materials, spacing and accent tokens. Give the 3D tree visual priority. Avoid a permanent toolbar of modelling icons.

### Phone · 390 × 844

**[inferred]** Open Environment in a bottom sheet with a drag handle and two snap positions.

- **Compact** keeps the tree, play/pause, current year and selected tool visible.
- **Expanded** reveals scenarios, object list, numeric controls and history. The inspector scrolls independently.
- Selecting an object or starting placement returns to compact mode.
- A persistent **Done** exits the active tool.
- A two-column scenario grid fits the sheet without horizontal scrolling.
- Touch controls have at least 44 × 44 CSS-pixel hit targets.
- Pinch zoom and two-finger pan remain available while editing. A second pointer cancels an uncommitted one-finger edit.
- Allow selection, positioning and exact resizing entirely through inspector controls for users who cannot operate small canvas handles.

The canvas remains visible during placement and pruning. The phone never requires a hover gesture, a modifier key or a desktop-sized properties panel.

### Instant scenarios

**[inferred]** Provide four one-click cards with small architectural silhouettes, a descriptive title and the featured age range.

Each card loads an explicit, labelled demo specimen and editable environment in a single undoable action. Preserve the user's previous specimen and scene for Undo. Offer **Use on my tree** as a secondary action.

| Scenario | Initial configuration | What to watch |
|---|---|---|
| **Sunlit Alcove** | European beech, seed 1001. Wall centre `[-2,4,0]`, half-extents `[0.5,4,20]`. Roof centre `[0,5,0]`, half-extents `[1.5,0.5,20]`. | Ages 1–5. The young leader turns towards the opening at +X. |
| **Side Wall** | Ordinary, seed 1001. Wall centre `[3.25,4,0]`, half-extents `[0.25,4,10]`. | Ages 1–30. The shaded side develops fewer shoots and the crown shifts away. |
| **Overhang** | European beech, seed 1001. An editable offset roof with an open edge. | Growth under asymmetric overhead shade. Tune dimensions and endpoint against a measured run before shipping. |
| **Topped Trunk** | Ordinary, seed 1001. At age 25 remove everything above 30% of the living summer wood height. | Show Before and After at 25, then years 27, 40 and 45. |

The alcove, wall and topping configurations correspond to the existing engine tests. The independently useful overhang configuration remains to be measured.

Start playback automatically on scenario selection, with an immediate visible loading or growth state. Frame the specimen from an angle that makes the opening or wound legible. Keep the camera stable during comparison.

The topping card starts just before the cut, pauses briefly at the wound and continues through regeneration. Provide **Replay cut** and **Before / After**.

Do not promise that every species recovers. The same operation may kill a tree that lacks the necessary buds.

### Obstacle editing

Choose **Add obstacle** and select Wall, Roof, Box, Sphere or Cylinder.

A translucent ghost follows the pointer on the ground. Tap or click to place it. Walls and roofs begin with useful proportions, while the inspector permits exact dimensions.

| Control | Behaviour |
|---|---|
| Move | Drag the centre on the ground plane or edit X and Z. |
| Height | Drag the vertical handle or edit centre elevation. |
| Resize | Edit width, height and depth for boxes, radius for spheres, radius and height for cylinders. |
| Rotate | Edit yaw for boxes and walls. |
| Delete | Remove the selected object in one undoable action. |

Use quiet blue-grey faces at approximately 15% opacity with fine outlines. Selection increases outline contrast and shows handles. Render invalid placement with a patterned warning and a short explanation.

A simple **Hide guides** control hides the editor surfaces while maintaining the botanical effect. An explicit **Compare open sky** action shows the same family, seed, age and cuts without obstacles, with a clear comparison label.

Explain once in the inspector that obstacles block growing light and may change the shape of the crown. The rendered studio sun remains an independent lighting control.

### Interactive pruning

Choose **Pruning** and start with either:

- **Cut a branch** — tap a structural branch or trunk to position a bounded cut.
- **Cut above a plane** — drag a horizontal plane to top the tree, with height and optional tilt controls.

The editor presents the selected year in a whole-year summer pose. A temporary Bare view assists selection behind foliage.

The cut preview uses a warm amber outline and hatching. Show the removed side of the plane and a short explanation of what the region will remove. A bounded cut that intersects several axes must make that possibility visible.

Controls:

```text
Pruning                                 Cancel

Year                         [ 25 ] years
Cut height                   [2.40] m
Region                       Above plane

        [Preview cut]      [Apply cut]
```

**Preview cut** evaluates the proposed event through the same growth session contract on a disposable replay, retaining the uncut state for comparison. Display the actual `CutOutcome`, including severed axes and removed segments.

**Apply cut** commits the event to history and redraws the survivor. Show a small timeline marker at the cut year. Selecting the marker offers Before, After, Edit, Delete and Replay.

An empty cut reports **No living wood in this region** and creates no event. A rejected cut leaves the previous tree and timeline intact.

After a successful cut, offer **Grow 20 more years**. Preserve the camera on the wound unless the user requests Reframe.

### History and persistence

**[inferred]** Keep local session history in memory.

Undo restores the last complete edit, including scenario replacement, obstacle changes, pruning, deletion and Clear environment. Redo reapplies it deterministically.

**Clear environment** removes all obstacles and scheduled cuts in one action and rebuilds the current specimen under open sky.

Switching ordinary Studio tools keeps the scene. Changing age or seed retains it and recalculates the result. Keep exploratory previews, fitting runs and library thumbnails isolated from editor-only scene state.

Existing tree links continue to describe their original tree values. Clearly label any tree-only sharing action while an edited environment is active. Environment link serialization is outside this first release.

## Acceptance Criteria

**R1. One growth pipeline.** All edited builds, scenario playback, direct age requests, seasonal playback and pruning previews use `mesh::GrowthSession` and its existing growth and draw operations. No species-specific generator or renderer branch is introduced. Selecting an arbitrary supported `Family` requires no new renderer code.

**R2. Open-sky preservation.** With no obstacles or cuts, compare the existing path before and after the change for all eight shipped presets. Assert byte-identical affected tree outputs on the same revision baseline and backend, including repeated runs. Verify that clearing an environment returns to the original open-sky result. No environment GPU resources, picking cache or additional draws exist while empty.

**R3. Solid fidelity.** All five placement choices support add, select, reposition, resize and delete. Test world-axis conversion, yaw, plane signs, convex approximation error and intersection agreement between preview and growth geometry. Invalid dimensions, root-enclosing opaque solids and non-finite data produce named errors without replacing the working tree.

**R4. Directional growth.** Sunlit Alcove uses the same geometry as `a_beech_in_a_solid_alcove_leans_out_from_its_first_years` in `crates/telperion-core/src/pipeline/grow/side_light_tests.rs`. At seed 1001, the leader's +X displacement relative to open sky exceeds 0.03 m at age 3, 0.05 m at age 4 and 0.08 m at age 5. Verify the same scenario through the browser-facing input conversion.

**R5. Side wall and overhang.** Side Wall reproduces the existing `occluder_wall_moves_the_crown_away_and_thins_its_near_side` test in `environment_tests.rs`, including its crown displacement and near-side shoot assertions at age 30. **[inferred]** Freeze a reproducible overhang fixture from a measured run that demonstrates a visible directional response. Record the seed, dimensions, ages and paired measurements.

**R6. Botanical pruning.** Topped Trunk reproduces `cut_topped_ordinary_sprouts_and_raises_a_new_leader` in `cut_tests.rs`. At age 25 the cut severs at least one axis and removes segments. By age 27 at least three epicormic shoots have emerged according to the existing `sprouts` definition. At age 40 the tree is alive, at least 1.5 times the cut height and has a new leader above the cut. Continue the Studio demonstration to age 45. Retain the existing date-palm and spruce trait-response tests.

**R7. [inferred] Timeline correctness.** Automated tests cover direct jumps, fractional-year playback, consecutive cuts, same-year cuts, backwards seeks, cut deletion and changing an obstacle after pruning. A continuous run and a fresh replay to the same target produce identical outputs and cut outcomes. A cut at year 25 is absent at 24.70, occurs once at 25 and remains represented in the survivor thereafter.

**R8. [inferred] Picking accuracy.** Test projected known points through the actual camera at both target viewport sizes, device pixel ratios 1 and 2, after orbit, pan, zoom and resize. Ground placement and obstacle selection agree with their projected positions within two CSS pixels. A selected structural branch maps to the correct botanical segment at the selected year. Include a scaled or displaced family and verify the cut against its structural mapping.

**R9. Live WebGPU geometry.** Obstacles and cuts remain attached to their world positions while orbiting, zooming and changing age. Foreground wood correctly occludes background guides. Translucent faces leave the crown legible. The layer does not enter tree bounds, isolated Leaf view or biological output. Hiding guides changes no generated tree bytes.

**R10. [inferred] Interaction cost and cancellation.** A continuous obstacle drag produces preview updates and zero botanical rebuilds until commit. Releasing the pointer creates one edit and one current replay. Superseded submissions cannot overwrite newer results. Measure cold and warm scenario start, growth replay, backward seek and preview-frame cost on the named machine. Confirm that a stationary, calm editor returns to the existing idle scheduling behaviour.

**R11. Desktop and phone usability.** At 1280 × 900 and 390 × 844, a person can launch each scenario in one action from Environment, place and adjust every shape, cut a branch, top a trunk, replay, undo and clear without clipped controls or unintended orbit movement. Phone editing works without hover or keyboard. Verify keyboard traversal, labelled controls, visible focus and cancellation.

**R12. [inferred] Recovery and isolation.** Invalid placements, cuts leaving no tree, failed builds and cancelled previews preserve the last valid specimen and environment. Undo after Clear restores the same result. Tree presets, Fit, Explore, library previews, existing recipe links, ordinary Grow In and Play Year continue to work without acquiring accidental environment state.

**R13. Live visual proof.** Run the actual Studio WebGPU page. Inspect the rendered results at both target sizes, including motion through the cut year and regeneration. Record paired open-sky and alcove views, before/after topping, later regrowth, and active phone placement. The tree remains the principal subject, the editing affordances are legible, and the biological changes are visible from the chosen camera. A missing WebGPU adapter is inconclusive.

**R14. Placement (operator, 13 Dec 2026).** The editor is reached inside the `Scene` tab through a segmented switcher `Lighting` | `Obstacles & Pruning`. The tab bar stays exactly `Trees · Blend · Sculpt · All Traits · AI Fit · Scene`. This supersedes the "Environment destination" wording in R11 and in the layout sketches.

**R15. Honest boundary (operator, 13 Dec 2026).** The inspector carries a one-line note that obstacles block growing light and do not stop wood from passing through them (`fn-16`).

## Boundaries

In scope:

- Single-tree Studio environment editing.
- Static opaque growth occluders and scheduled summer cuts.
- Real botanical playback, direct age seeking and reversible editing.
- Architectural previews and structural wood picking in the existing renderer.
- Four editable demonstration scenarios.

Outside this spec:

- New growth physics, species rules or phototropism algorithms.
- Guaranteed hard collision prevention or continuous branch–solid contact resolution. fn-16 models obstruction of growing light. Any demonstrated penetration requiring physical exclusion belongs to a generator capability spec.
- Animated obstacles, falling debris, wound textures and destruction simulation.
- Forest editing, terrain modelling or Grove integration.
- Independent mesh editing or a second tree renderer.
- Persistent environment sharing, multiplayer editing and a new family schema.
- Server-side generation or a second Wasm growth implementation.

## Decision Context

**Existing engine capability.** The core already has the two required botanical operations. The internal growth and damage tests provide reproducible scenario fixtures. Reusing them makes the Studio implementation accountable to the same biological behaviour.

**Rendering and growth are separate concerns.** A transparent wall on the canvas remains an opaque sky blocker for the grower. Moving the presentation sun must not change growth history.

**Year semantics.** Whole ages represent the summer pose in `SeasonPose::at_age`. Applying cuts at that boundary agrees with the existing core. Scrubbing backwards reconstructs the actual previous tree.

**Picking must account for conversion.** `convert.rs` applies presentation transformations after growth. Treating every visible coordinate as a raw growth coordinate would misplace cuts on some supported families.

**Minimal scope.** The current age dock, latest-build queue, renderer camera, incremental growth handle and navigation shell already provide the surrounding machinery. Extend those surfaces and keep the standalone generator ABI unchanged.

**Verification status.** Architecture and existing test assertions were read directly on the specified remote commit. Scenario performance, overhang dimensions, approximation cost, registration of transformed picks and final UI appearance require implementation-time measurement. No new visual result is claimed here.

## Build record (13 Dec 2026, branch `feat/studio-environment-and-pruning` from `18f5fab83`)

Summary, measurements and the status of every criterion: `.flow/evidence/studio-environment-and-pruning/RESULT.md`.

**Where things landed.**

- Scene input, convex solids, preview geometry and pointer picking: `crates/telperion-render/src/environment.rs` and `environment/preview.rs`, platform-neutral and tested natively; the bindings are `web/environment.rs`. One `Convex` is the grower's `Solid`, the preview's faces and the pointer's hit test.
- The guide layer: `guides.rs` and `shaders/guide.wgsl`, drawn last in the single tree's vegetation pass, depth-tested, no depth write, absent in Leaf view and in timed frames, allocated only while a preview is set.
- Wood picking: `mesh::GrowthSession::pick_wood` (`crates/telperion-core/src/mesh_pick.rs`). It converts the committed summer tree through the one conversion (`convert.rs` now also returns each drawn segment's owner) and keeps the result until the next growth or cut.
- Timeline: `drawScene` and `reusable` in `apps/studio/grow-in.ts`. The open sky at the tree's own age still takes `setTree` and the old playback, untouched.
- Editor: `apps/studio/environment.ts` (pure model), `environment-draft.ts` (the cut being placed), `environment-tools.ts` (canvas tools), `environment-session.ts` (history, recovery, what a build passes), `Environment.tsx` (panel and canvas bar). The scene fixtures are `apps/studio/scenarios.json`, read by Studio and by the renderer's own tests.

**Measured.**

- Tessellation frozen at a 24-sided cylinder and an 80-face geodesic sphere, each balanced about the true radius: greatest radial deviation 0.43 % (cylinder) and 3.40 % (sphere).
- Topped Trunk: the Ordinary at seed 1001 stands 8.37 m at 25, so the cut is at 2.51 m. The core's test prints "cut 2.51 m, 18 sprouts, 6.46 m" at 40. Through the browser-facing reader: drawn top 9.21 m before the cut, 3.12 m after (4 axes severed, 337 segments removed), 7.30 m at 40.
- Overhang, frozen: European beech, seed 1001, a roof 4 × 0.5 × 20 m centred at `[-1.5, 3.5, 0]`, to age 12. Against the open sky the crown centre moves +0.037, +0.144 and +0.371 m towards +X at ages 4, 8 and 12, the leader +0.27, +0.63 and +0.44 m, and the tree tops out at 3.79 m against 4.85 m.
- Sunlit Alcove through the reader: crown centre +0.019, +0.039 and +0.067 m at ages 3, 4 and 5; its solids are asserted equal to the core test's, whose leader thresholds (R4) hold in the core test itself. Side Wall: crown centre −0.365 m at 30.

**Decisions made while building.**

- *Preview cut runs on the session held, not on a second one.* A try makes the cut on the growth the canvas shows and reports its `CutOutcome`; Cancel, or any change, grows the uncut tree again from the seed. A second session would double the memory of a large tree for the length of a preview. The uncut state is kept as the spec asks: nothing joins the scene's history until Apply.
- *A backward seek replays from the seed; no checkpoints.* The spec asks for a measurement first, and this host could not run the browser (see RESULT.md), so the measurement is open and no machinery was added.
- *Blend and AI Fit grow under the open sky.* The scene stays in the session, but exploratory and fitting builds do not pass it (R12).
- *The phone uses the drawer Studio already has as its sheet.* Compact is the drawer closed with a bar on the canvas (what the tool is doing, **Edit**, **Done**); expanded is the drawer. No drag handle or snap points were added: the existing drawer already leaves the canvas visible above it.
- *A cut's marker sits on the age dial* and opens that cut in the panel, where Before, After, Replay, Edit and Delete are.
- *A refused edit is taken back by the editor.* When a build under an edited scene fails, the history returns to the last scene that built, the refused obstacle is drawn once in the warning pattern with the grower's own words beside it, and the tree that stood is grown again.
- *Share links stay tree-only*, and the panel says so while a scene is edited.

**Decisions made in review (round 1).**

- *A growing tree's draw is a way back from Two Trees.* A scene's tree has no `setTree`, so `drawGrowth` and `drawUnfolding` no longer refuse over a pair: a draw that goes up lets the second tree go, as `setTree` does, and the stage hands back the camera and the clock. A draw refused by name still leaves the pair standing.
- *Two fingers are the camera's, on every tab.* The phone line above says pinch zoom and two-finger pan "remain available"; at the base the stage had neither. Both are now on the stage itself: fingers apart or together scale the distance by the ratio of their spread, and the pair sliding carries the subject as a shifted drag does. A second finger still ends a tool's or the brush's uncommitted press.
- *The dials say when they refuse.* A connected Fit session refuses a change of tree, age or seed. `setParams` now returns whether it took the change, and a scene card, Use on my tree, undo, redo and Grow 20 more years commit nothing beside a specimen that stayed.
- *The cut being placed is a value with plain steps* (`apps/studio/environment-draft.ts`): begun, chosen, restated, and regrown when the tree under it changes, which untries it, brings its year back within the age and lets go of wood chosen on another specimen.
- *Export and colliders take the tree alone* (integration with #222). Both rebuild the tree from its parameters, so they are refused with a reason while the canvas shows a tree the scene shaped or cut, or an earlier year of it. Carrying a scene into the exporter is a later spec's.
- *The note is one line*: "Obstacles block light, not wood.", the longer wording its tooltip.

## Verification Commands

During development, run the relevant named narrow checks through the repository's normal resource controls.

```bash
cargo test --profile ci -p telperion-core --lib \
  a_beech_in_a_solid_alcove_leans_out_from_its_first_years

cargo test --profile ci -p telperion-core --lib \
  occluder_wall_moves_the_crown_away_and_thins_its_near_side

cargo test --profile ci -p telperion-core --lib \
  occluder_and_cut_scenario_repeats_bit_for_bit

cargo test --profile ci -p telperion-core --lib \
  cut_topped_ordinary_sprouts_and_raises_a_new_leader

cargo test --profile ci -p telperion-core --lib \
  cut_response_follows_the_traits
```

Add focused Rust and TypeScript tests for the new conversion, picking, preview and event scheduler contracts. Proposed test locations:

```bash
cargo test --profile ci -p telperion-render --lib environment

npx vitest run \
  apps/studio/environment.test.ts \
  apps/studio/grow-in.test.ts \
  packages/render/rust-stage.test.ts \
  packages/render/orbit.test.ts \
  packages/render/render.test.ts

npm run typecheck
npm run dev
```

Use the served Studio root page in the MergeFoundry session browser first, following `docs/gpu-tests.md`, "Live harness proof". Exercise the complete interactive sequence at both target viewport sizes. Use `npm run test:render` for scripted browser proof when the built-in browser cannot provide the required WebGPU or regression measurements. Record the reason for any fallback.

Before the closing gate:

```bash
cargo test --profile ci -p telperion-core \
  --test generation_limit_guard

cargo test --profile ci -p telperion-render \
  --lib compile_size
```

On the clean committed implementation, run the single declared closing gate, using the full form before the final PR.

```bash
telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full
```

Record the named hardware, revision, browser, feature measurements, visual verdicts and acceptance results under `.flow/evidence/studio-environment-and-pruning/` following `docs/evidence-retention.md`. Record friction as it occurs.

## Open Questions

None required for the proposed scope. Physical collision exclusion remains a separate generator capability if the owner wants obstacles to guarantee impenetrable boundaries.
