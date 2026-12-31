# Developing Telperion

## Build and develop

The root package builds the generator from `crates/telperion-core/`, `crates/telperion-wasm/` and `src/`. The private `@telperion/render` workspace in `packages/render/` wraps `crates/telperion-render/` for the browser. Run npm commands from the repository root.

| App | Source | Path on the dev server |
| --- | --- | --- |
| Tree Studio | `apps/studio/` | `/`, and `/tree/<species>` for a known tree |
| What Telperion is | `apps/about/` | `/about` |
| Valley Landscape | `apps/landscape/` | `/landscape.html` |
| Field probe | `apps/field-probe/` | `/field-probe.html` |

Install Rust through rustup, then:

```sh
rustup toolchain install 1.98.1 --profile minimal --component rustfmt --component clippy --target wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.128   # the version Cargo.lock pins
npm ci
npm run rust:build
npm run wasm:build
npm run render:build
npm run rust:test
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
npm test
npm run typecheck
npm run build
npm run test:dist
npm run site:build
npx playwright install chromium
npm run test:bindings
npm run test:three
npm run test:render
npm run dev
```

The repository pins Rust in `rust-toolchain.toml`. The renderer build checks the installed `wasm-bindgen` version before generating the browser bindings.

- `npm run dev` builds the Wasm modules, checks the preset metadata and starts Vite for the apps. `npm test` does the same preparation before running the tests. `npm run typecheck` builds the renderer bindings before checking TypeScript.
- `npm run build` writes the npm package files to `dist/`. The generator loads `telperion.wasm` beside `telperion.js` or `field.js`. Consumers need neither Rust nor the reference renderer. `npm run test:dist` checks the built package.
- `npm run site:build` writes Tree Studio, Valley Landscape, Gift, Use it and About to `dist-site/` for static hosting on Cloudflare Pages. The field probe is development-only.
- [Deploy the public library](https://github.com/DanielKillenberger/telperion/blob/master/docs/public-library-deploy.md) for instant publishing with Pages Functions, D1 and R2.

`npm run test:bindings` holds the Wasm binding to its contract (`tests/browser/bindings.mjs`) in a plain headless Chromium, which needs no adapter at all; CI's `bindings` job runs it when one of its inputs changed. `npm run test:three` draws a moving tree through `@telperion/three` in the same Chromium, on its software WebGL 2, and holds the GPU's bend to `deformPoint` (`tests/browser/three-motion.mjs`), then checks that a tree merged into one mesh is lit like the tree it came from (`tests/browser/three-light.mjs`), and that two small trees' steps of detail look like the tree they stand for (`tests/browser/three-steps.mjs`); CI's `three` jobs run it. `npm run rust:test:wasm` runs the field package's browser suite (`tests/browser/field.mjs`), which grows its trees on the CPU in a browser worker: it needs Chromium and Playwright, and no CI job runs it. `npm run test:render` drives the page on hardware WebGPU: it needs a display, and skips with the renderer's own words when the machine offers no hardware adapter.

## Running a narrow Rust test between edits

From the repository root, pass a core library test filter to Cargo.

```sh
cargo core-test growth_transition_tracks_survivors_without_changing_summer
```

This alias runs `cargo test --profile quick -p telperion-core --lib`. The
`quick` profile inherits `ci` and builds workspace code incrementally without
optimization. Dependencies stay optimized. Cargo keeps the extra build in
`target/quick`. Keep a separate target directory per checkout.

Use this for short tests while editing. Growth runs more slowly without
optimization. Keep using the prescribed commands for guards, gates, benchmarks
and release checks.

## Architecture

Every tree is grown year by year from its seed through one cycle, on one grower, on the CPU, and the tree at any year on the way to a later age is the tree asked for at that year ([docs/pipeline.md](https://github.com/DanielKillenberger/telperion/blob/master/docs/pipeline.md), fn-355). The core uses pinned
pure-Rust `libm` for transcendental functions. Run
`npm run wasm:build && npx vitest run tests/parity.test.ts` to compare the
preset node buffers byte for byte across native and wasm targets. An earlier,
separate growth path was removed on 2026-10-02 (fn-181); [docs/growth-path.md](https://github.com/DanielKillenberger/telperion/blob/master/docs/growth-path.md)
keeps its design and why it did not hold.

Rust can call `mesh::{build, drawn, GrowthSession}` and `pipeline::build` in `telperion-core`, without a promise that they stay as they are ([docs/native-entry.md](https://github.com/DanielKillenberger/telperion/blob/master/docs/native-entry.md)); the pipeline's stages are private to it, so no stage is called on its own. The Wasm binding builds through the same pipeline; `src/browser` loads it and copies output arrays, the wood chunk by chunk. There is no TypeScript generator and no TypeScript renderer.

| Owner | Responsibility |
|---|---|
| `pipeline/grow` | Closed-loop physiological growth engine (`/traits`): continuous physiological age, voxel light field, carbon balance, pipe-model sapwood, living wood biomechanics, and annual `GrowthSession` unfolding |
| `pipeline/surface` | The wood as curves and as a chunked swept mesh: transported frames, lobes, twist, sockets, and portable `MotionRig` / `MotionHierarchy` metadata |
| `pipeline/foliage` | The leaf element, the leaf plan and its stations, conifer shootlets, and flowers |
| `pipeline/field` | Wood, foliage, and flower cell occupancy, independently of render meshes |
| `colliders` | Collision capsules fitted to the wood's curve along the trunk and scaffolds, a query no build runs unless asked |
| `presets`, `params`, `catalogue` | Named parameter sets, the wire, and every row's declaration |

Paths below `pipeline/` are in `crates/telperion-core/src`.

`crates/telperion-export` writes a grown tree as glTF 2.0 binary for game engines and DCC tools: the wood's CPU surface, the leaves, flowers and flower stalks instanced with `EXT_mesh_gpu_instancing`, a lobed or toothed leaf cut to its outline by an alpha texture, a skin whose joints are the scaffold limbs of `MotionHierarchy`, and the fitted capsules as nodes with `extras` (the layout is in the crate's documentation). `telperion.wasm` does not link it; Tree Studio loads it lazily on demand through its own browser Wasm worker (`crates/telperion-studio-export`). `cargo run --release -p telperion-export -- <preset-id> <out.glb>` writes a preset's tree.

## The reference renderer

`crates/telperion-render` draws that output on wgpu, and is the repository's reference WebGPU renderer and demo suite (not shipped in the npm package). It compiles to two targets from one code path: a Wasm module the apps load through `packages/render/render.ts`, which takes a family's parameters as every other entry does and generates and uploads inside its own linear memory, and a native offscreen target whose `headless` example writes a PNG at the hero pose and, on request, a GPU timing record. The renderer owns the whole scene - ground, sky, one sun and the single depth map it casts its shadow through, a 1.75 m person for scale, camera, physical hierarchical spring-damper wind (`windStrength`, `windDirection`, `windGust` on `SceneRow`) driven from the core's `MotionRig`, and the whole, bare, single-leaf and clay views - and it never names a species: only the headless entry point resolves a preset id. `beginGrowth(family)` advances a tree incrementally year by year and renders either full seasonal phenology (`draw(age)`) or smooth multi-year unfolding (`drawUnfolding(age)`). The same handle takes what stands in the tree's light and what is cut from it: `setObstacles` installs solid light occluders from germination, `cut` removes everything inside a region from the last year grown, limbs, twigs and leaves, and returns what went, and `pickWood` finds the wood a ray meets, at the place it is drawn, which is where `cut` takes it; Tree Studio's Scene tab edits both under **Obstacles & Pruning** and draws them as guides that are no part of the tree. Appearance is numbers, not textures: a material row on the family carries the bark and leaf colours, the bark's roughness, the hue and brightness ranges each leaf varies inside and how far the crown's interior is darkened, while a separate scene row carries the sun, the sky, the ground, wind, and the shadow controls; both reach the shaders as uniforms and no shader path branches on a species. Every lit pass, the forest's included, draws linear radiance into one float picture (`Rgba16Float`, at four samples a pixel where the adapter offers them for the colour, the float picture and the depth alike, and at one otherwise), lit by the sun and by the sky: the scene row's sky and ground baked into a 64-texel cube whose levels run from a mirror's view to diffuse light, rebaked only when the row's sky, ground or sun changes (`ibl.rs`). Ground, terrain, water, undergrowth, bark, leaves, and specular reflections all read the cube; a shared half-resolution depth prepass feeds Ground-Truth Ambient Occlusion (GTAO, applied strictly to indirect/IBL light) and short screen-space sun-ray contact shadows (`ssao.rs`). One post pass closes every lit frame (`hdr.rs`): a soft glow from whatever outshines a lit white surface and a neutral photographic daylight AgX tone curve, written as linear light the sRGB target encodes. The clay view draws the neutral room this renderer started as - no material, no sun, no SSAO, no tone map - so geometry can still be judged with nothing over it. The crown is not one draw: a compute pass reads every placement, projects the leaf element's extent to a pixel size and gives that leaf the coarsest level whose outline deviation projects under half a pixel, or the unseen bucket if it is outside the frustum; the renderer caches that selection when the camera holds the whole tree and issues one indexed indirect draw per level. A level is a subset of the element's own sections, so a coarse leaf's vertices are a fine leaf's and no placement, count or bound changes with the level drawn.

Studio and Landscape share a world-space wind field. Choose **Send gust** in Studio’s Wind section or beside Landscape’s wind slider to launch a three-second pulse, even in calm weather. **Wind field** toggles the travelling fronts while retaining the mechanical wind and contact response. Both WebGPU renderers expose `setWindField(enabled)` and `addWindEmitter(x, z, radius, strength)` in world metres. Advance `WebForestRenderer.setWindTime(seconds)` through the pulse. Studio’s `WebRenderer.frame()` advances time automatically. The reference renderer samples one 128×128 velocity texture in the colour and shadow passes and on the creek. In Rust, `MotionHierarchy::merge_schedule()` orders joints by cumulative tip travel. Use `mapping_for_error(metres)` or `mapping_for_count(k)` for the surviving ancestor of each run.

The sun writes one 2,048-square depth map with contact-hardening PCSS filtering (blocker search + distance-scaled Vogel-disk PCF, falling back to 3×3 box PCF when the sun angular radius is zero). Where a texel covers more than two pixels the search asks all round the place and wherever the filter would read; further off it asks eight texels, since a miss is too small to see there, and the two blend in between. A forest does without the closer search. Wood casters are a prefix of whole runs ordered by largest radius; foliage casters use a fixed placement stride at the coarsest level, scaling each retained surface by the square root of the stride about its centre, and move with the structural wind limbs. The connector stays fixed. The shared read offsets the receiver along its normal and treats taps outside the map as lit. The caster sets do not depend on camera selection.

The tree grows; no authored envelope shapes it. Each bud carries a continuous physiological age governed by `/traits` wood and form parameters, light read through the tree and a carbon balance decide which shoots live, and the crown's outline is the grown tree's. No species has a rule or a stage the others lack: an oak and a spruce are two sets of rows of the same table, and a walk between them changes the tree by degree. The leaf is a row too - lobe count, lobe depth and section roundness draw the outline, forward lean, lean rise and surface contact place it on its shoot - so there is no anatomy to switch between. A branch's section is the sapwood its leaf needs plus the heartwood it has kept.

Botanical and output changes have separate owners. A representative development exercise and the retained test mapping are in [the migration guide](https://github.com/DanielKillenberger/telperion/blob/master/tests/migration/README.md#changing-a-rule-or-an-output). Native mesh-free examples are exercised in `crates/telperion-core/src/suite/field.rs`; browser binding ownership and failure recovery are checked in `tests/browser/bindings.mjs`, and the page on a real GPU in `tests/browser/render.mjs`.

Foliage selection compacts each level in placement-index order. Equal-depth
leaf samples therefore resolve consistently when the same frame is redrawn.

## Drawing stills and walks

Flowering families can emit light through the numeric rows under `/supernatural/light`.
The studio supplies presentation seconds independently of season. Native callers use
`Renderer::set_time(seconds)`. A zero strength or a disabled group leaves the tree unlit
by its own flowers. Period and phase set the cycle length in seconds and offset in turns.
Depth controls the dip, and shape sharpens the peak. Below one second the dip fades
to steady light at zero. Below one metre per second the drop count fades to zero too.
Dew requires a target that supports additive blending. Native callers can check
`Renderer::frame_error()` after drawing. The still runner accepts `--time`
and `--beside` for a pair on shared ground, with
separate sun maps and two diffuse sources. For example, at the first crossover

```sh
cargo run --profile ci -p telperion-render --example headless -- \
  --preset telperion --beside laurelin --seed 1 --time 7 --size 1152x680 \
  --camera '{"azimuth":0,"elevation":-6,"fill":0.72,"targetHeight":0.47}' --out /tmp/pair.png
```

A still without a browser, from the same renderer:

```sh
cargo run --release -p telperion-render --example headless -- \
  --preset norway-spruce --seed 7 --view whole --out /tmp/spruce.png \
  [--timing /tmp/spruce.json] [--orbit] [--level <n>] [--scene <json>]
```

`--view` takes `whole`, `bare`, `leaf` or `clay`; the first three are lit and the last is the neutral room, which is how geometry is inspected with no material, sun or tone map over it. `--scene <json>` replaces the default scene row for the frame - the sun's azimuth, elevation and colour, the sky's zenith and horizon and the ground, plus the shadow controls - as the row's own JSON under the field names the panel shows (`{"sunElevation": 24, "skyHorizonBlue": 1.1}`, every field optional); an unknown field is refused with the list of the real ones and a value outside its range with the range it wanted. The default is the clear neutral day: the sun at azimuth 135 and elevation 30, `skyGlow: 0.6` (0–4), the glow round the sun as a multiple of the sun's colour; `groundDryRed/Green/Blue: 0.145/0.15/0.075` (each 0–1), the colour the ground turns toward in broad patches, by `groundVariation: 0.5` (0–1); and `hazeDistance: 500` (0–5000 metres), over which the floor beyond the subject fades into the horizon - the tree and the figure are never hazed. Each of glow, variation and haze at zero is off. The shadow defaults are `casterStride: 4` (1–64), `shadowFilterTexels: 1` (0–3) and `shadowNormalOffset: 1` (0–4). Offset uses the fitted world size of a map texel, and the wood is surfaced for the sun at half a texel's error; stride and kernel radius truncate to whole counts. Stride one keeps every placement, and filter radius zero keeps a single hardware comparison. A stride above the placement count legally empties that caster set. The material row is the family's, so it arrives with the preset. `--level <n>` holds every leaf of the frame at one level instead of letting selection choose, which is how a single level's cost is measured on its own. `--orbit` turns the camera one full revolution about the subject at the hero pose's elevation and distance while the timing session runs; the still beside it is always the hero pose, because the orbit is what is measured and not what is judged.

The same target walks between two presets:

```sh
cargo run --release -p telperion-render --example headless -- \
  --preset oregon-white-oak --to norway-spruce --seed 7 --frames 240 \
  --out /tmp/walk/frame.png
```

`--to <preset>` renders a numbered PNG sequence instead of one still: `--frames <n>` frames, 240 by default, each the blend of the two families at the one seed, all of them at the hero pose the first frame's bounds fixed. `--out` names the sequence, so `--out /tmp/walk/frame.png` writes `/tmp/walk/frame-0001.png` onward with `transition.json` beside them, naming both presets, the seed, the size, the frame count, the rate of 24 a second and what the encoder did. When `ffmpeg` is on the path the frames are assembled into `transition.mp4` at that rate; when it is not, the run says so in one line and keeps the sequence, which is the artefact either way.

The same walk stated in seconds, eased, with the camera between the two trees:

```sh
cargo run --release -p telperion-render --example headless -- \
  --preset oregon-white-oak --to norway-spruce --seed 7 \
  --walk 12 --hold 2 --sweep 35 --size 1920x1080 --out .flow/evidence/fn25/whole/frame.png
```

`--walk <seconds>` gives the blend a length in seconds at 24 frames a second instead of a frame count, and eases it with a smoothstep so the walk leaves and arrives at rest. `--hold <seconds>` holds that many seconds of frames at each end, at the near family before the walk and the far one after it. `--sweep <degrees>` turns the camera that many degrees of azimuth across the whole sequence, holds included, so the shot keeps drifting while the tree stands still. A walk also changes what the camera is: instead of the first frame's pose held throughout, it eases between the two ends' own hero poses - what it looks at, how far back it stands and how high - so neither tree is framed for the other. `--view leaf` walks the same way on the leaf of each end. `--walk` and `--frames` are two ways to say one length and refuse each other; a walk of zero seconds, a negative hold, or a sweep outside -360 to 360 degrees is refused by the name of the flag. `transition.json` carries the walk, the hold, the sweep and the ease beside the frames.

```sh
node scripts/scenic-cut.mjs --out .flow/evidence/fn25/scenic.mp4
```

`scripts/scenic-cut.mjs` cuts a whole-tree sequence and a leaf sequence, both already on disk, into the one clip: a half-second crossfade from the first into the second, a light grade of contrast, warmth and a soft vignette, and one ffmpeg encode to 1920 by 1080 H.264 at 24 frames a second. It writes `scenic.json` beside the clip naming every input, the grade and the exact invocation, and it re-reads the finished file rather than assuming it. It renders nothing itself, refuses a sequence it cannot find by naming the path, and on a machine with no `ffmpeg` says so in one line and leaves the sequences standing.

## Measurements and limits

Rendering is measured by the renderer's own GPU timing session - conditioning frames, warmup and measured samples, with a verdict that is `valid`, `unavailable`, `disjoint` or `contended`, and no millisecond figure at all unless the verdict is valid. A record carries `p50_ms` and `p95_ms` for the vegetation span (depth prepass, half-res SSAO, room, vegetation shading and HDR tone/composite on lit frames), `selection_p50_ms` and `selection_p95_ms` for the compute pass that chose the levels, `shadow_p50_ms` and `shadow_p95_ms` for the depth pass the sun writes its map in, `total_p50_ms` and `total_p95_ms` for the three added frame by frame and then ranked, `multisample`, the samples a pixel the frame was actually drawn at, `caster_triangles` and `caster_instances`, the wood triangles and foliage placements submitted to the sun, and `levels`, one entry per level with its tolerance in metres and the median instance count it drew, the last being the leaves no level drew. An orbit session adds `wall_p50_ms`, `wall_p95_ms`, `wall_max_ms` and `wall_frames`, the frame-to-frame wall clock of the loop that drew them. An invalid GPU record omits GPU percentiles and level medians; multisample and caster counts remain, and a valid wall series is reported independently. The adapter line identifies the comparison sampling mode (WebGPU reports the requested mode; native adapters are checked for linear filtering). The [FN22 report](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn22/REPORT.md) records the native and browser sessions for oak and spruce before level selection, the [FN23 report](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn23/REPORT.md) the same sessions after it, and the [FN14 report](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn14/REPORT.md) the same sessions again with the sun, its shadow map and four samples a pixel in the frame, each beside the stills they were measured on. The [FN27 report](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn27/REPORT.md) adds the coarse casters and filtered comparison: it closes fn-14's coarse-caster, browser-type and stale-view-documentation follow-ups, returns the native oak under 3.8 ms, and records the spruce with needle aggregation as its next performance step. Its visual verdicts remain with the owner. That is the rendering path, and it is unrelated to the rejected GPU query backend below, which was about generation and occupancy rather than drawing.

The [FN8 report](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn8/REPORT.md) owns the matched full-build measurements, binding costs, native observations, memory-domain limits and GPU results. CPU generation latency and GPU frame time are separate measurements. Wasm linear-memory capacity is a high-water allocation, not live heap or total browser memory; release allows allocator reuse and dispose allows host reclamation once references are gone. Scene replacement retains the previous tree until the new build succeeds, so transient coexistence matters.

The [FN12 generation report](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn12/REPORT.md) records a **rejected
production GPU query candidate**. All cold workloads were slower and f32 contact
results differed from the f64 CPU reference. A giant 64³ resident query improved
locally, but did not qualify a complete lifecycle or the general precision contract.
Skeleton and field-construction GPU performance remain inconclusive; only their
CPU stages and code dependencies were examined. That experiment introduced no
production GPU query entry point. The rejected WebGPU implementation, runner and dedicated tests have
been removed. The report retains final timing and correctness evidence from Linux
Chromium 151 and an RTX 3080. The field snapshot and cube query its
[CPU reproduction tools](https://github.com/DanielKillenberger/telperion/blob/master/scripts/benchmarks/generation.md) read were removed in
0.2.0 (fn-257: the field is read out to a grid), so those tools are the report's
record and no longer run against the package.

Every tree grows on one grower, on the CPU (`mesh::build`, the main entry's
`TreeEngine.build`, the repo renderer's `setTree`); the device draws the built tree.

The archived [FN7 surface experiment](https://github.com/DanielKillenberger/telperion/blob/master/experiments/rust-surface-benchmark/REPORT.md) measured a narrower and older workload. Its numbers are historical, not a full-engine migration result. Further botanical realism and species visual QA remain future work. Bark and foliage are now judged lit - colour, sun, shadow and the crown's own depth, beside the reference photographs - and the clay view remains for judging geometry alone; procedural bark relief, leaf veins and two-sided leaf transmission are implemented, with owner judgments at the close-up scales still pending. Full lifecycle simulation is not implemented.

## Historical measurements

Historical measurement payloads and the frozen FN7 implementation live in Git history. The reports link to their pinned archive. The remaining generation benchmark runners live in `scripts/benchmarks/` and write results outside the repository by default; the browser rendering runners retired with the Three.js stage. Retrieve the old evidence without changing this checkout:

```sh
mkdir -p /tmp/telperion-history
git archive 1922505a8a396d73b335974eabf6a9faf33ccd62 .flow/evidence experiments/rust-surface-benchmark | tar -x -C /tmp/telperion-history
```
