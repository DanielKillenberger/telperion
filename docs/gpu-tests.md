# GPU tests beside the harness

On the owner's desk a card test, a still or a page looked at once runs under
`telperion-heavy <GB> --share`, beside others ([heavy-queue.md](heavy-queue.md),
"Which form"). To time frames without holding the card alone while growing or
building, run under `--share` and spawn `telperion-heavy quiet --seconds N`
(1 to 20 s) with an open stdin pipe around the timed loop: wait for its `quiet`
line, measure, close stdin, and discard the result unless it exits `0` (`124`
means the limit cut it short; `75` means the window was disturbed or
unverifiable). `--card` alone still works for Unreal and callers not yet
changed.

The render crate's GPU tests share the card with whatever else is open on
it, the harness included. A test run that takes the driver's address
space can leave an open page's WebGPU device lost, and in Chrome a lost
GPU process can take WebGPU away until a reboot (fn-235).

- **Device-limit probes run only when asked.** A test that takes the device
  toward its limits (a tree at 80 built on it, a budget or out-of-memory
  probe) is marked `#[ignore = "device limits: <what it measures>"]`. The
  default run (`cargo test --profile ci -p telperion-render`) leaves it
  out; `-- --ignored <name>` runs it, alone, under the GPU lock and with
  no harness open. `device_limit_probes_run_only_when_asked` holds every
  marked test to that.
- **The default suite stays small.** Measured 2026-10-09 on the RTX 3080,
  the heaviest default test's device peaks at 2.6 GiB of owned buffers,
  and whole-tree tests take the device one at a time in a process
  (`whole_tree`).
- **The forest's cost has a ceiling.** `forest/cost_tests.rs` holds two
  counts: the values a leaf's corner hands to its pixels, and the vertices
  and triangles each pass draws for eight trees from two views. They are the
  same on a busy card. The gate prints the card's time beside them, to be
  compared by hand. A change that must draw more raises the ceiling and says
  why; the vertex counts are an RTX 3080's, and another card's may differ.
- **A cold driver cache is part of the picture.** The NVIDIA driver caches
  compiled pipelines on disk; a fresh browser profile does not have them.
- **Release checks run only when asked, on a quiet machine.** A test whose
  answer depends on the machine's load or on a fetched tool is marked
  `#[ignore = "release check: <what it needs>"]`, held to that by the same
  test as the device-limit probes, and run before a release PR (fn-237 R9,
  R14):
  - `every_pipeline_within_2_5_s_cold` builds a first tree with the
    driver's cache off (`__GL_SHADER_DISK_CACHE=0`), holds every pipeline
    to 2.5 s and reports the cold total. A compile time measures the
    machine's load as much as the shader (fn-246 FRICTION.md), so the
    default suite holds each entry's inlined size to a ceiling instead
    (`compile_size::tests::every_entry_inlines_under_the_ceiling`), and
    `compile_size::tests::every_entry_made_cold_alone` measures what that
    ceiling is read from.
  - `every_shader_passes_tint` runs every shipped module through Tint, the
    WGSL compiler in Chrome, one entry at a time as Dawn makes a pipeline.
    Tint refuses WGSL that naga accepts (a NaN constant, a barrier under
    non-uniform control, `|` beside `<<` without parentheses). The binary
    is the prebuilt `bin/tint` in Dawn's Linux release tarball, from
    Dawn's GitHub releases (checked with v20261009.190412): `gh release
    download -R google/dawn -p '*ubuntu-latest-Release.tar.gz'`, unpack,
    then `TINT=<dir>/bin/tint cargo test --profile ci -p telperion-render
    every_shader_passes_tint -- --ignored`. It needs no device. The
    default suite holds Tint's NaN, uniformity and operator-mixing rules
    with checks of its own (`tint_rules`, `tint_mix`).
- **The release scorecard's probe** is `frames`, natively (fn-259 R1, R4):
  `AGE=<years> SEED=<seed> cargo run --profile ci -p telperion-render
  --example frames -- <preset> full whole mid close` prints one JSON line
  with the age and seed asked, `fresh_ms` (from `Renderer::new`, shader
  compilation included, to a fenced first frame), `warm_ms` (a second
  build to a fenced frame), frame time per view, `peak_rss_mb` and
  `device_memory` with its source. Its `wgpu_internal_mib` grows with the
  timing loop's pipelined frames, not with the tree. `ONE_BUILD=1` builds
  once and draws four hero frames for rows that only need memory; its
  timing keys are null.
- **A scorecard row runs under `node scripts/gpu-row.mjs <rows.jsonl> --
  <probe command...>`**, inside `telperion-heavy` (fn-259 R4). It holds
  `${XDG_RUNTIME_DIR}/telperion-heavy.lock` for the whole row, so no heavy
  job is admitted meanwhile, and lets it go while it waits. It starts only
  when no other `telperion-heavy-*` unit runs and no process naming
  telperion is on the card. It samples `nvidia-smi --query-compute-apps`
  every 250 ms and appends the probe's JSON with the card's state at the
  start and the end. A process that appears during the row and is not the
  probe's makes the row `valid: false`, as a non-zero exit or no JSON
  does. The processes on the card at the start, the desktop's clients
  among them, are written into the row and do not invalidate it, so a
  compute job outside Telperion already running at the start is recorded,
  not caught (host, 2026-10-19). A GPU user that lives under 250 ms is not
  caught either.
- **Two stills are compared by `node scripts/pixel-diff.mjs <a.png>
  <b.png>`**, which counts the pixels where any channel differs and where
  any differs by more than 8/255, over the whole frame. ImageMagick 7's
  `compare -metric AE` weighs pixels by how much they differ and
  understated a difference 100× (fn-258 FRICTION.md).

## The browser suites

- **The binding suite needs no GPU.** `tests/browser/bindings.mjs` holds
  the Wasm core to its contract in a plain headless Chromium with no
  WebGPU flag: `npm run test:bindings` (`scripts/test-bindings.mjs`)
  builds the core, serves the source on a free port and runs it alone.
  CI's `bindings` job runs it unless `scripts/ci-key.mjs` finds its inputs
  proven by a green run. That job and `three-newest` keep only the paths their
  key covers, with an empty crate for each one they do not build, so a test
  that reads a new file fails there until the file is listed. A check that needs an adapter does not belong in it.
- **The moving Three.js tree needs WebGL 2 and no adapter.**
  `tests/browser/three-motion.mjs` draws a moving oak with `WebGLRenderer`
  and runs the bend's GLSL through transform feedback against `deformPoint`:
  `npm run test:three` (`scripts/test-three.mjs`), in a headless Chromium on
  its software renderer (SwiftShader), beside the binding suite in CI's
  `bindings` job. CI splits the command into four parts that run side by side
  (`--part=1/4`): each of the three trees that take long, and all the rest.
  With no WebGL 2 context the run is `inconclusive` and fails.
  `three-light.mjs` measures the light in the crown, and
  `three-versions.mjs` draws an oak and a cherry with both renderers.
- **A tree's steps of detail need the same.**
  `tests/browser/three-steps.mjs`, run by the same command, draws young trees
  leaf by leaf and at each step of `buildThreeSteps`, and holds the pictures'
  height, outline, cover and brightness together, the steps for a tree a few
  pixels tall from overhead too. The light is held to the
  tree drawn many times as sharp: a needle narrower than a pixel is lit
  wrongly by any card. The steps that may miss a bar are listed there by name,
  each with its own bound. The steps of a hundred triangles or a few are held
  by the mean of three trees of fixed seeds, of ten on a graphics card. Grown
  trees need that card, and are held with each renderer, `webgl` and `webgpu`,
  a few species a job, so that others get the card in between: `telperion-heavy
  8 --share --gpu 3 --minutes 30 -- env STEPS_TREES="webgl silver-birch" npm
  run test:three -- three-steps`.
- **What a game's map costs is measured by one command, and gates nothing.**
  `npm run bench:game` (`scripts/bench-game.mjs`) draws 3,788 spruces of six
  models as the README of `telperion/three` instances them, at 1920×1080, from
  60, 150 and 1,070 m, with two builds of the package: npm's 0.6.0, or a build
  you name, and this checkout. It gives the card's time for colour and shadow
  apart, the triangles, the memory and a picture a view, says when a build
  differs from itself by more than 5 %, and gives no time where the card has
  no timer: `npm run build`, then `telperion-heavy 6 --card -- npm run
  bench:game`. `-- --counts` leaves the times out, and `--share` will do.
- **It runs on two versions of three.** The installed three is the lowest the
  peer range allows. `npm run test:three -- --newest`, CI's `three-newest`
  job, fetches the one npm's `latest` tag names at that moment, runs the same
  checks and holds its pictures against the lowest one's. It is red when the
  newest three draws the tree wrong, or right but outside the peer range; the
  message names the version, when it was published and that the change under
  test is not at fault. `THREE_GPU=1` draws `WebGPURenderer`'s half on WebGPU
  itself and needs an adapter, so no CI job does it.
- **The field suite needs WebGPU.** `tests/browser/field.mjs` grows its
  trees on a WebGPU device in a worker. `npm run rust:test:wasm`
  (`scripts/test-wasm.mjs`) runs it, only in a browser that has WebGPU,
  and no CI job runs it: CI has no GPU runner.
- **The Studio's phone layout needs no GPU; its pictures do.**
  `BROWSER_URL=<npm run dev> node tests/browser/studio-phone.mjs` opens every
  sheet at 390, 375 and 320 px and on its side, and checks sizes, overlaps, the
  keyboard, the notch and the free part the stage is told. `PHONE_GPU=1` draws
  the tree and adds the Two Trees and the export; `PHONE_SHOTS=<dir>` saves the
  pictures and `PHONE_ONLY=390` keeps a run to one screen. No CI job runs it.
- **The Studio's address needs no GPU.** `npm run test:studio-address` walks
  the page with an agent paired and reads its address and history. The stage
  is `tests/browser/mock-stage.mjs`; the library and the relay are stand-ins.
  CI runs it after the export check, in `npm run studio:export:verify`.

## Live harness proof

Any change touching `apps/`, `packages/render/`, `crates/telperion-render/src/web/`, or
`ForestRenderer` streaming/LOD must prove the affected browser page live
before handoff or PR (`.flow/criteria.md` `G1`, `AGENTS.md`):

- **Inside MergeFoundry (default when `browser_open` / `browser_run` are
  available):** open the served harness page (`index.html` or `landscape.html`)
  in MergeFoundry's built-in session browser first so the owner can watch live
  in the Browser tab and step in at any moment. Reach for the standalone
  headless script below only when MergeFoundry's browser cannot do the job
  (e.g., it lacks a hardware WebGPU adapter, or scripted frame-pacing /
  regression assertions are needed), and state why.
- **Outside MergeFoundry (or scripted fallback):**
  - **Single-tree harness (`index.html`):** `RENDER_HEADLESS=1 npm run test:render`
    (`scripts/test-render.mjs`). Set this flag explicitly because the hardware
    benchmark otherwise opens a desktop window. Set `RENDER_EVIDENCE` to the
    spec's ignored `raw/` directory for the timing data.
  - **Valley landscape harness (`landscape.html`):** `npm run test:landscape`
    (`scripts/test-landscape.mjs` -> `tests/browser/landscape.mjs`), launched
    strictly headless (`--headless=new` with Vulkan WebGPU flags, never opening
    a visible desktop window) at default density `256` (small-before-large; no
    1,024-tree capture burn). It needs more than 6 GB of memory (killed silently
    under a 6 GB cap on 25 Dec 2026); give `telperion-heavy` 10 GB
    (e.g. `telperion-heavy 10 --card --threads 2 -- npm run test:landscape`). It verifies zero page/console errors, non-blank
    WebGPU output, active streaming Hero promotions *during* camera motion,
    bounded main-thread `rAF` frame pacing (catching multi-hundred-MB GPU
    upload stalls), and calm post-stop pixel deltas (catching delayed pop-in
    bursts). It checks for Hero uploads and visible detail during growth, then
    measures new uploads from the Creekside chapter. Set `LANDSCAPE_STILLS_DIR`
    under ignored `raw/` to save a growth still when a Hero appears, one
    moving view and the two stopped views.
  - **A first visit to each page:** `npm run test:first-visit`
    (`scripts/test-first-visit.mjs` -> `tests/browser/first-visit.mjs`, e.g.
    `telperion-heavy 8 --share --threads 8 -- npm run test:first-visit`). It
    opens home, Landscape and Grove with a fresh profile and an empty driver
    cache while a second tab times the GPU process, and fails where that tab
    waited over 2 s, a program was made synchronously, or one task handed over
    several shaders. Run it after a change to what a page asks the device for.
    `PAGES=home` picks pages, `BROWSER_URL` a served site, and `STILLS_DIR`
    keeps each canvas; a screenshot of the page leaves a WebGPU canvas out.
- If the browser cannot obtain a hardware WebGPU adapter on the host, report
  `inconclusive` (the standalone script exits with `INCONCLUSIVE`), never pass.
