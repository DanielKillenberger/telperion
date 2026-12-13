---
id: studio-glb-export-and-colliders
title: Preview collision capsules and export GLB from Tree Studio
---

## Goal & Context

A game developer can grow a tree in Tree Studio, inspect the collision shapes fitted to its trunk and limbs, and download that exact specimen as a usable glTF 2.0 binary. The entire operation runs locally in the browser.

The owner requested that the capabilities delivered by the generator become playable in Studio, each through its own spec. `colliders-and-glb-export` delivered the native implementation in #189. This spec brings its collision and export capabilities into the existing Studio experience.

The defining interaction is **inspect the tree, see what will collide, choose what to include, download the asset**. The user keeps their specimen, camera, parameters and editing session throughout.

## Design & Architecture

### 1. Existing implementation and integration points

Checked against `origin/master` at `18f5fab83b394ab205439da369e8a0fc02b2d021`.

| Existing source | Verified behaviour |
|---|---|
| `crates/telperion-export/src/lib.rs` | `export(&Family, Options)` builds and writes a GLB. `write(&Scene)` serializes an existing CPU mesh. `Options` contains `skin`, `colliders` and `scaffold`. |
| `crates/telperion-export/src/rig.rs` | `joints` constructs the skin from `MotionHierarchy` and the selected scaffold. Joint indices use unsigned shorts. |
| `crates/telperion-export/src/foliage.rs` | `foliage` exports instanced leaves and florets through `EXT_mesh_gpu_instancing`. Flagged rachises are omitted. |
| `crates/telperion-export/src/capsules.rs` | `capsules` emits `extras.telperion.collider` nodes, attached to joints where present. |
| `crates/telperion-export/src/doc.rs` | `Doc::finish` assembles the JSON and BIN chunks and fallibly reserves the final GLB buffer. |
| `crates/telperion-core/src/colliders.rs` | `fit`, `scaffold`, `orders` and `Fit` implement collision fitting and scaffold selection. |
| `crates/telperion-core/src/mesh.rs` | `build` and `rigged` produce CPU wood. `drawn` and `drawn_with_detail` produce the renderer's curve without CPU wood. |
| `crates/telperion-core/src/pipeline.rs` | `Detail` controls `min_wood_radius` and `foliage_prefix`. `Request::mesh()` requests CPU wood, curve and leaves. |
| `crates/telperion-core/src/pipeline/drawn.rs` | `rings` traces every CPU wood run at a zero radius floor. Foliage placement consumes `request.detail.foliage_prefix`. |
| `crates/telperion-render/src/web.rs` | `WebRenderer::set_tree` parses a family through `params::parse`, calls `mesh::drawn`, and submits the result. |
| `crates/telperion-render/src/lib.rs` | `Renderer::submit_at` receives the CPU curve and sets up the wind solver and GPU wood. The final vegetation pass draws wood, leaves, flowers and dew. |
| `packages/render/render.ts` and `rust-stage.ts` | The typed browser renderer and Stage interfaces own the renderer boundary and redraw scheduling. |
| `apps/studio/GrowerDev.tsx` | Owns the canvas, `working` parameters, latest successful submission, generation state, top header bar (`Two Trees`), bottom-left canvas tools (`LimbPoke`), and responsive tools drawer. |
| `apps/studio/grow-in.ts` | `stageRun` and `draw` coordinate builds, Grow In and Play Year. |
| `packages/render/family.ts` | `toFamily` clones the edited family and applies the actual seed. |

There is currently no `export_glb` browser function. The exporter always writes available foliage, and its `Options` has no detail controls. The implementation adds those capabilities explicitly.

### 2. Keep the exporter outside the npm binding

`[inferred]` Add a small workspace crate, `crates/telperion-studio-export`, built as a `cdylib` for `wasm32-unknown-unknown`. It exposes browser bindings around `telperion-export` and the core's existing family parser.

Use the workspace's pinned `wasm-bindgen` version and the web-target glue conventions established by `scripts/build-render.mjs`. Add a dedicated build script and `studio-export:build` npm command. Make the module available to Studio development, type checking, browser tests and `site:build`.

Keep the exporter out of `crates/telperion-wasm`, the npm `dist/` recipe and the ordinary renderer module. Only the capsule drawing code belongs in the renderer.

The proposed dependency direction is:

```text
Tree Studio
├── existing Stage → telperion-render.wasm
│   └── optional capsule overlay
└── lazy export worker → telperion-studio-export.wasm
    ├── telperion-export
    └── telperion-core
```

`crates/telperion-export/Cargo.toml` currently depends only on `telperion-core` and `serde_json`. Its library is separate from its filesystem CLI. The browser wrapper must compile the library using the core's geometry and JSON capabilities without requiring a native thread pool. Use Cargo feature or target-specific dependency wiring as necessary to keep native behaviour intact.

Verify the target build before developing the UI. The existing renderer and browser binding demonstrate that the core supports this target. They do not establish that the exporter has already been built and linked for it.

`vite.site.config.ts` already configures ES module workers and stages browser Wasm. Use a worker-local, fingerprinted Wasm asset URL. The worker and its Wasm must remain absent from the initial Studio network waterfall until the user requests export or collision inspection.

The existing `scripts/artifact-budgets.json` ceilings remain unchanged.

| npm artifact | Ceiling in bytes |
|---|---:|
| `dist/telperion.wasm` | 1,338,000 |
| `dist/telperion.js` | 200,000 |
| `dist/presets.js` | 200,000 |
| `dist/field.js` | 16,000 |
| `dist/voxelize.js` | 16,000 |
| `dist/three.js` | 16,000 |

Keep the existing 5% per-PR growth check. Measure the new site-only module separately, recording raw and Brotli sizes, along with any change in renderer Wasm size.

### 3. One export implementation and one growth pipeline

Extend the Rust exporter with an explicit export configuration for foliage and detail while preserving `export(&Family, Options)`, `write(&Scene)` and their existing defaults for native callers.

`[inferred]` Use a prepared export object that owns the generated mesh, optional hierarchy, fitted capsules and material parameters. Its preparation and serialization methods become the common implementation behind the existing convenience API and the browser binding.

The browser can therefore obtain accurate counts before writing a file without growing the same export twice.

| Studio control | Rust behaviour |
|---|---|
| Skinned Rig off | CPU mesh without a `MotionHierarchy` skin |
| Skinned Rig on | CPU mesh and hierarchy from the same pipeline request with `motion: true` |
| Foliage off | Omit leaves, dead leaves, flowers and their instancing data from serialization |
| Foliage on | Existing foliage exporter, including its existing treatment of flowers and rachises |
| Collision Capsules on | `colliders::fit(&mesh.curve, Fit::default())` |
| Collision Capsules off | No fitted nodes or collider group in the GLB |
| Wood detail | Adjust the CPU surface's radial tessellation on a cloned export family |
| Foliage detail | Set the request's existing `Detail::foliage_prefix` |

For detail-aware CPU requests, add a narrow public helper in `crates/telperion-core/src/mesh.rs` that delegates to the private pipeline using `Request::mesh()`, the requested detail and the motion flag. Share implementation with `build` and `rigged`. Keep the pipeline private.

`[inferred]` Offer these detail values initially.

| Setting | Wood radial segments | Foliage prefix |
|---|---|---:|
| Full | Authored value | 1.0 |
| Balanced | `min(authored, 12)` | 0.5 |
| Light | `min(authored, 6)` | 0.25 |

The two selectors operate independently. Full is the default for both. The wood control describes its effect as reducing roundness and triangle cost. The foliage control describes a target share of the leaf instances.

`SurfaceParams::radial_segments` is the existing surface parameter in `crates/telperion-core/src/pipeline/surface.rs`. Its tessellation respects lobes and the existing adaptive side selection. An option can have no effect on an already economical tree. Show the actual resulting count.

Keep `min_wood_radius` at zero for these exports. The CPU path in `pipeline/drawn.rs::rings` traces the full curve when drawing wood. Altering the realized skeleton would also introduce a mismatch between the previewed scaffold and the exported collider runs.

The first implementation may omit foliage at serialization while retaining the pipeline's foliage preparation where required by `mesh::assembled`. Measure this cost. Remove unused generation work only through the existing pipeline when its output contract supports that change.

The GLB retains the existing family-derived bark, leaf, dead-leaf and bloom PBR colours, roughness where provided, double-sided materials, Y-up coordinates and metre units.

### 4. Capture the displayed specimen

`[inferred]` Introduce a Studio submission revision that advances only when the stage accepts a complete tree.

Capture an immutable snapshot from the latest successful `working` parameters using `wire(toFamily(working))`, matching the renderer's existing encoding in `packages/render/render.ts`. Capture its display name, age and seed alongside that wire value.

Do not reconstruct the family from a preset ID. The export includes every supported dial edit, Explore interpolation, catalogue selection, recipe and seed override.

During a pending rebuild, failed submission, Grow In or Play Year, disable preparation of a new export and explain which state the user is waiting for. Never export intermediate playback geometry under the mature specimen's filename. Re-enable the action when the complete requested specimen is displayed.

If the displayed revision changes during preparation, invalidate the prepared result, terminate its work and refresh the export panel against the new specimen. A late worker reply cannot replace a newer result or initiate a download.

### 5. Worker protocol, estimates and downloads

`[inferred]` Add `apps/studio/export-worker.ts` and a typed worker client with an explicit lifecycle. Start a module worker on demand.

The worker accepts the family wire, revision, request ID and export settings. It passes the wire through Rust's existing `params::parse`. Settings are validated in Rust.

| Request | Response |
|---|---|
| `inspectColliders` | Packed fitted capsules, count and measured maximum fit error |
| `prepare` | Prepared export ID, wood triangles, instanced foliage triangles, capsule count, joint count and estimated bytes |
| `encode` | Complete GLB as a transferable `ArrayBuffer`, with exact byte length |
| Cancel or dispose | Terminate the worker and invalidate outstanding requests |

Use progress messages for real stages, such as **Loading exporter**, **Growing tree**, **Fitting capsules**, **Preparing geometry** and **Writing GLB**. Omit irrelevant stages. Show an indeterminate indicator and elapsed time when the underlying synchronous Rust operation has no measurable completion fraction.

Count wood triangles from the actual CPU mesh. Count foliage triangles as each exported element's indexed triangle count multiplied by the instances that will actually be written, excluding non-exported rachises. Report this as rendered triangles and distinguish it from stored instanced geometry.

Derive file estimates from the prepared buffers, index widths, attributes, instance transforms, rig and collider metadata. Label estimates with `≈`. Replace the estimate with the exact final GLB byte length on completion. Do not use the stage's camera-dependent `FrameStats` as an export estimate.

Keep one prepared export per worker. Changing options invalidates its preparation. Debounce rapid option changes and coalesce them to the latest request. Terminate obsolete synchronous work when necessary.

Use a transferable buffer, a `Blob` with MIME type `model/gltf-binary`, an object URL and a download anchor. Initiate download immediately upon completion. Leave an explicit **Download again** action available if the browser requires another user gesture. Release obsolete URLs and workers on replacement, cancellation and unmount.

No file travels to a server.

### 6. Fit and render collision capsules

The existing `colliders::Fit::default()` selects:

- Minimum radius of 0.03 m.
- Maximum branching order of 2.
- Segment error target of 0.02 m.

It also retains the widest run. Single-ring spans produce spheres.

`[inferred]` Add a diagnostic result to `crates/telperion-core/src/colliders.rs` through a shared fitting implementation. Preserve `fit` as the ordinary capsule-returning API.

Calculate the measured maximum radial excess while the fitter still knows the covered ring interval for each emitted capsule.

```text
segment excess = capsule radius − smallest covered ring radius
maximum fit error = maximum segment excess across emitted capsules
```

A single-ring sphere has zero excess. For an empty result, display zero capsules and an unavailable error value.

The current `segments` implementation accepts its initial two-ring span before checking additional rings against `segment_error`. The displayed measurement must include those two-ring segments and may exceed the configured 2 cm target. Do not report the target itself as the measured error.

For an already displayed tree, the worker's inspection request builds the matching full-detail curve through the existing `mesh::drawn` path, fits it once, and returns a compact array of capsule endpoints, radius, run and order. Reuse a matching prepared export's fitted data when available. Cache only the current inspected revision while inspection is active.

This avoids retaining a second CPU curve for every ordinary Studio submission. `crates/telperion-render/src/wood.rs::Wood::submit` currently uploads a `CurveGpu`; it does not retain the original `Curve` for later queries.

Add a typed optional collider update through `packages/render/render.ts`, `packages/render/rust-stage.ts` and `crates/telperion-render/src/web.rs`.

The renderer owns the visualization:

- Lazily create one small wire capsule mesh and a per-instance buffer containing endpoints, radius and limb mapping.
- Render rings, four longitudinal rails and rounded ends. Handle `a == b` as a sphere without normalizing a zero vector.
- Draw visible edges in high-contrast cyan and occluded edges at low opacity through the existing depth attachment. Disable depth writes.
- Use the main tree camera and the renderer's scene bindings. Draw at the end of the solo vegetation pass, before its multisample resolve.
- Use `WindSolver::run_to_limb` and the same limb transform logic as `crates/telperion-render/src/shaders/wood.wgsl` so the preview follows moving limbs. Exported collider metadata remains in rest-space coordinates.
- Keep the overlay out of shadows, bounds, botanical geometry, ordinary triangle statistics, leaf-only views and benchmark sessions.
- Schedule a redraw when the preview changes. Do not introduce a new animation loop.

When the toggle is off, perform no collision fit, allocate no overlay GPU resources, submit no overlay draw and schedule no ongoing frame callbacks for the feature.

Hide the old overlay immediately when a new specimen is submitted or playback begins. Refit after the accepted mature revision changes if the toggle remains enabled.

### 7. Resource safety and error recovery

`[inferred]` Audit the entire browser export path for address-space and allocation failures. The current `Doc::finish` includes a fallible final allocation, while earlier paths construct and extend buffers and JSON values through ordinary allocation.

At minimum:

- Check byte counts and multiplication with checked arithmetic before allocation or narrowing to `usize` and `u32`.
- Account for wood attributes, indices, rig data, transforms, JSON, BIN, final GLB and the browser transfer copy when calculating peak requirements.
- Reserve large exporter buffers fallibly, including intermediate staging buffers.
- Check the GLB format's 32-bit length fields before allocating the final output.
- Preserve the existing named refusal for more than 65,536 skin joints.
- Propagate core `Error::Memory` and resource failures with the affected store and required bytes.
- Handle Wasm initialization errors, worker failures, allocation traps, failed buffer transfers and Blob construction errors without losing the renderer or editing state.
- Reclaim the worker's Wasm memory after cancellation, completion or failure when its prepared state is no longer needed.

The existing core must continue to enforce its own real platform constraints. Do not add a specimen-age, shoot, vertex or capsule cap as a substitute for memory accounting.

When the browser cannot expose its actual available memory, present the measured requirement and the failure reported by the runtime. Avoid claiming a precise device memory limit that was never measured.

Offer an explicit retry with reduced detail, foliage disabled or static geometry. Keep the user's requested settings intact until they change them. Never silently omit requested content.

## UX & Interaction Design

### 1. Stage controls (operator-approved unified Studio placement, 13 Dec 2026)

- **Top header bar:** Place the **`Export .glb`** button beside `Two Trees` in the Studio header navigation row. Keep the header clean and uncluttered on both desktop (`1280 × 900`) and phone (`390 × 844`), and keep `Export .glb` reachable when the tools drawer is closed.
- **Bottom-left canvas pill row:** Place the **`Colliders`** toggle pill beside `Orbit | Push branches` in `.gd-canvas-tools`.

Use Studio's existing glass surface, border, typography and accent treatment from `apps/studio/grower-dev.css`. Extend `apps/studio/Dock.tsx::Icon` with original capsule and download icons.

The export button has clean primary emphasis in the header. The collider toggle uses a capsule outline and an active cyan indicator. The active state is also exposed through `aria-pressed`.

When enabled, show a compact readout anchored neatly beside/above the canvas pill row:

```text
◉ Colliders on · 162 capsules · Max fit error 1.8 cm
```

These values are illustrative. The displayed numbers always come from the current fit.

While calculating, show **Fitting capsules…**. On failure, leave the tree intact and offer **Retry** or **Hide**.

The toggle affects only the preview. It never changes what the user exports. The export dialog separately controls whether collider metadata is included.

### 2. Desktop at 1280 × 900

Keep the tree as the largest visual element. Keep header actions and bottom-left canvas pills clear of the desktop drawer and bottom dock.

Open a compact export dialog approximately 380–420 CSS pixels wide, aligned to the viewport's action edge. The tree remains visible beside it. Use a native dialog with appropriate focus management, accessible heading, Escape dismissal and focus restoration.

The dialog reads in this order:

```text
Export .glb                                ×

Oregon white oak · 80 years
oregon-white-oak-80y-seed-42.glb

Include
[ ] Skinned rig
    MotionHierarchy joints for animation
[x] Foliage
    Instanced leaves and flowers
[x] Collision capsules
    Engine-readable capsule metadata

Detail
Wood                         Full       ▾
Foliage                      Full       ▾

≈ 184,320 triangles
162 capsules                  ≈ 10.9 MB

[ Cancel ]               [ Download .glb ]
```

The example statistics are illustrative.

Default (operator-approved) to static geometry, foliage enabled, collision capsules enabled and full detail. Static is the simplest first import. The existing native export defaults remain unchanged.

Use straightforward supporting text:

- **Skinned rig** — “Adds MotionHierarchy joints and skin weights. No animation clips.”
- **Foliage** — “Includes instanced leaves and flowers. Requires instancing support.”
- **Collision capsules** — “Stores fitted capsule shapes in glTF extras for your engine.”
- **Wood detail** — “Lower settings reduce roundness and geometry.”
- **Foliage detail** — “Lower settings keep a smaller share of leaves.”

When foliage is disabled, disable its detail selector while retaining the user's last selection. When the rig is enabled, include joint count in the estimate.

Provide an editable filename with a derived initial value:

```text
<species-or-look-slug>-<age>y-seed-<seed>.glb
```

Use the accepted specimen's display name. Fall back to `custom-tree` or `tree-space` for unlabelled custom and interpolated specimens. Sanitize filesystem separators and control characters, maintain one `.glb` extension and preserve the seed.

Keep preparation feedback in the space reserved for the statistics. The primary action remains disabled until the matching preparation succeeds. During serialization, replace it with **Writing GLB…** and expose **Cancel export**.

On success show the exact downloaded size and **Download again**. On failure keep the dialog, settings and filename available.

### 3. Phone at 390 × 844

Keep the top header clean and non-wrapping at `390 × 844` with `Export .glb` beside `Two Trees` (using a compact icon+label button so nothing clips or overflows). Keep `Colliders` in the bottom-left canvas pill row beside `Orbit | Push branches` with ≥ 44 × 44 CSS px touch targets.

When Studio's mobile tools drawer is open, collapse the drawer when opening the export sheet so actions never overlap.

Open export as a bottom sheet:

- Full available width with safe-area padding.
- Maximum height of 85 dynamic viewport units.
- Scrollable settings and a sticky action footer.
- At least 44 × 44 CSS pixels per interactive target.
- Filename input legible at native mobile text size (≥ 16px).
- Detail selectors stacked where necessary.
- Close button, Cancel and Escape support without requiring a swipe.
- The progress or error message and primary action remain reachable with the virtual keyboard open.

Show the active capsule count and error as a compact line above the canvas pill row without covering the main trunk.

### 4. Interaction states

| State | What the user sees |
|---|---|
| Renderer starting | Disabled controls and the existing startup feedback |
| Stable specimen | Both actions available |
| Tree rebuilding or playing | Preparation unavailable, with an explanation |
| Fitting | Visible tree and cancellable fitting status |
| Preparing | Selected settings and progress replace stale estimates |
| Ready | Current triangle, capsule and size estimates with Download enabled |
| Writing | Progress and Cancel export |
| Complete | Exact file size and Download again |
| Refused | Specific reason, retained settings and retry options |

Use a polite live region for progress and completion. Announce errors through an alert. Respect reduced-motion preferences and ensure the active toggle remains identifiable without colour.

## Acceptance Criteria

- **R1 — Displayed specimen.** A browser export of a preset, a dial-edited specimen, a changed seed and an Explore interpolation uses the exact accepted family wire. Reopening the same specimen with identical options produces repeatable bytes within the implementation. Pending, refused, cancelled and intermediate playback submissions cannot produce a mislabelled download.

- **R2 — Live fitted preview.** Enabling Colliders renders the fitted trunk and limb capsules on the live WebGPU tree. Their count, endpoints, radii, run indices, orders and parent relationships agree with `colliders::fit` for the same full-detail family. A sphere, vertical limb and branching limb render correctly. Orbit, pan, zoom, resize and wind preserve alignment.

- **R3 — Measured fit error.** The readout reports the maximum actual radial excess in centimetres. A Rust test independently recomputes the value from covered rings, including a two-ring segment whose excess exceeds the target and a single-ring sphere. The ordinary fit API retains its existing capsule output.

- **R4 — Dormant preview.** `[inferred]` With the feature never opened, instrumentation records zero export worker creation, exporter Wasm requests, capsule fits, overlay buffer allocations and overlay draws. Turning inspection off removes the current overlay and releases its resources. An idle calm canvas returns to its existing no-callback state.

- **R5 — Export controls.** Static or skinned wood, foliage inclusion, collider inclusion and independent wood and foliage detail selectors work in all eight combinations of the three inclusion switches. The file's contents match the selected combination. The preview toggle and export collider checkbox remain independent.

- **R6 — Detail integrity.** `[inferred]` Full-detail export preserves the existing native exporter output for corresponding settings on the same backend. Reduced wood detail produces fewer wood triangles on a fixture with reducible radial geometry. Reduced foliage produces fewer exported leaf instances on a populated fixture. Every detail combination preserves the full scaffold's fitted capsule geometry and valid skin associations. The live tree's authored parameters remain unchanged.

- **R7 — Static and skinned GLB.** Every file has a valid glTF 2.0 header, aligned JSON and BIN chunks and consistent byte lengths. Static files contain no skin or skin attributes. Skinned files contain valid inverse bind matrices, weighted wood vertices, valid joint indices and `extras.telperion.limb` metadata. A test rotates a scaffold joint in Three.js and verifies that its bound wood and attached content follow.

- **R8 — Foliage and materials.** Enabled foliage reproduces the exporter's existing instancing contract, including applicable dead leaves and florets. Disabled foliage contains no leaf or bloom draw nodes, associated instance accessors or unused instancing extension declaration. Bark and enabled foliage materials come from the submitted family's material values.

- **R9 — Usable collider metadata.** When included, capsule nodes carry `shape`, `radius`, `height`, `a`, `b`, `run`, `parent` and `order` in `extras.telperion.collider`. Reconstructing each node's rest-space segment from its transform and metadata agrees with the fitted preview within `0.0001 m` on the test fixtures. Static and skinned parenting both pass. Disabling capsules removes all such nodes.

- **R10 — Validator and importer.** Run Khronos `gltf-validator` against browser-downloaded files covering all eight switch combinations on a compact specimen, plus representative ordinary, oak, spruce, palm and legendary specimens at their shipped ages. Require zero validator errors and warnings. Record informational findings separately. Load the same files with a pinned development-only Three.js `GLTFLoader`, inspect meshes, materials, instancing, skin and extras, and verify finite world bounds and matrices.

- **R11 — Estimates and feedback.** `[inferred]` Displayed prepared wood and rendered foliage triangle counts equal the decoded GLB counts for the chosen settings. Capsule and joint counts agree exactly. The estimated file size is within 15% of the final byte length or 64 KiB, whichever is larger, across the representative fixtures. Completion reports the exact byte length. Progress never displays a fabricated percentage.

- **R12 — Responsive export.** GLB generation and serialization execute in a dedicated Web Worker. Browser instrumentation confirms that the main thread performs no export mesh build or GLB encoding. On the reference desktop, an export lasting over one second allows an interaction or cancellation acknowledgement within 250 ms. Record cold module loading, warm preparation, encoding, transfer and peak memory separately.

- **R13 — Safe refusal.** Exercise checked-length overflow, an injected failed allocation, a 32-bit address-space refusal, a worker trap and a failed Blob construction without materializing a multi-gigabyte test file. Each failure leaves Studio responsive, preserves the accepted tree and settings, prevents an invalid download and permits a subsequent successful export. Named resource refusals include required byte counts when known. No artificial growth or age limit is introduced.

- **R14 — Cancellation and stale replies.** `[inferred]` Cancel during preparation and serialization, change settings in rapid succession, replace the specimen and unmount Studio under React StrictMode. No obsolete request downloads a file or restores stale statistics. Worker and object URL lifecycle tests show no outstanding resources after disposal.

- **R15 — Desktop and mobile.** At 1280 × 900 and 390 × 844, inspect the ordinary stage, collider overlay, export settings, in-progress state, completion and refusal. No action overlaps the header, drawer, dock or another control. The tree remains identifiable during inspection. The export sheet scrolls without horizontal overflow or unreachable actions. Keyboard navigation, Escape, focus restoration, accessible labels and mobile touch targets pass.

- **R16 — Browser packaging.** `[inferred]` A clean `wasm32-unknown-unknown` build succeeds for the exporter library and Studio wrapper. Both Vite development and production builds load the lazy worker and its Wasm. The npm package contains no exporter module or glue. `node scripts/artifact-budgets.mjs` passes without raising any existing ceiling. Record the package sizes, renderer delta, lazy exporter bytes and compressed transfer cost.

- **R17 — Existing contracts.** `[inferred]` The native CLI, existing export round-trip and refusal tests, pipeline boundary tests, normal Studio editing, Grow In, Play Year, leaf view and renderer timing still work. The workspace checks pass. Add the new workspace crate and browser tests to the relevant existing CI suite keys and execution paths so changes cannot bypass them.

## Boundaries

Included:

- One complete accepted tree per `.glb`.
- Static and skinned wood.
- Optional instanced foliage and flowers.
- Optional fitted capsule metadata.
- Live Studio collider visualization and actual error readout.
- CPU export detail controls, browser preparation, download and refusal handling.
- Local worker execution and the build integration needed to ship it.

Outside this spec:

- GLTF JSON plus external files, FBX, OBJ, USD or engine-specific import plugins.
- Embedded animation clips, wind simulation playback in the file or growth timelines.
- Procedural shader baking, texture generation, export of lighting, ground, camera, scale figure or Studio UI.
- New physics simulation, collision authoring, manual capsule editing or per-species fitting logic.
- Forest, landscape or multi-tree export.
- A second serializer in TypeScript, a parallel growth pipeline or a second scene renderer.
- A public npm export API, increased artifact ceilings or a package version bump.

The GLB stores collider metadata in the existing Telperion extras contract. Studio explains that an importing engine consumes this metadata to construct physics bodies. The file does not promise automatic collision setup in every glTF viewer.

## Decision Context

**Operator alignment (13 Dec 2026).** Unified Studio placement locks `Export .glb` in the top header bar beside `Two Trees`, `Colliders` in the bottom-left canvas pill row beside `Orbit | Push branches`, and export defaults to Static wood (Skinned rig opt-in), Foliage on, Colliders on, and Full detail.

**Reuse the existing exporter.** The native implementation already handles rigging, instancing, material colours, capsule transforms and binary serialization. The browser wrapper supplies another caller of that implementation.

**Isolate the browser cost.** `scripts/build-render.mjs` already demonstrates a generated web binding kept outside `dist/`. A separate lazy export module lets Studio reclaim its linear memory by terminating the worker and avoids charging every npm consumer or ordinary renderer startup for serialization.

**Preserve the previewed scaffold.** The current CPU surface path traces every run. Radial detail and instance prefix provide independent controls without changing the tree's growth or the collision scaffold.

**Report measured error.** The present fitter's initial two-ring segment is admitted before the error check for subsequent rings. Displaying `Fit::segment_error` as the achieved maximum would give users incorrect information.

**Separate live and file geometry counts.** The renderer adapts surface and foliage detail to its camera. The worker prepares the CPU mesh requested by the export controls. Only the latter supplies relevant file estimates.

**Existing evidence.** `.flow/evidence/colliders-and-glb-export/SUMMARY.md` records native validator runs on all eight shipped presets with zero errors and warnings. Browser results are collected independently under `.flow/evidence/studio-glb-export-and-colliders/`.

## Open Questions

None.
