# GPU tests beside the harness

The render crate's GPU tests share the card with whatever else is open on
it, the harness included. A test run that takes the driver's address
space can leave an open page's WebGPU device lost, and in Chrome a lost
GPU process can take WebGPU away until a reboot (fn-235).

- **Device-limit probes run only when asked.** A test that takes the device
  toward its limits (a tree at 80 built on it, a budget or out-of-memory
  probe) is marked `#[ignore = "device limits: <what it measures>"]`. The
  default run (`cargo test --profile ci -p telperion-render`) leaves it
  out; `-- --ignored <name>` runs it, with nothing else on the card and
  no harness open. `device_limit_probes_run_only_when_asked` holds every
  marked test to that.
- **The default suite stays small.** Measured 2026-10-09 on the RTX 3080,
  the heaviest default test's device peaks at 2.6 GiB of owned buffers,
  and whole-tree tests take the device one at a time in a process
  (`whole_tree`).
- **The forest's cost has a ceiling.** `forest/cost_tests.rs` holds two
  counts: the values a leaf's corner hands to its pixels, and the vertices
  and triangles each pass draws for eight trees from two views. They are the
  same on a busy card. `scripts/gate.py` prints the card's time beside them, to be
  compared by hand. A change that must draw more raises the ceiling and says
  why; the vertex counts are an RTX 3080's, and another card's may differ.
- **A cold driver cache is part of the picture.** The NVIDIA driver caches
  compiled pipelines on disk; a fresh browser profile does not have them.
- **Release checks run only when asked, on a quiet machine.** A test whose
  answer depends on the machine's load or on a fetched tool is marked
  `#[ignore = "release check: <what it needs>"]`, held to that by the same
  test as the device-limit probes. `npm run release:check`
  (`scripts/release-check.mjs`) runs them before a release, with every test
  that draws and what else no pull request waits for; a name after `--` runs
  one part. Where other work shares the card, `CARD_LOCK=<file>` names the file
  it is locked by with `flock`: the checks that draw on the card build first and
  then wait for it, and the grown trees' steps take it for one tree at a time.
  Among the parts:
  - `bake`: the sky's bake in its time.
  - `tint`: every shipped module through Tint, the WGSL compiler in Chrome,
    one entry at a time as Dawn makes a pipeline. Tint refuses WGSL that naga
    accepts (a NaN constant, a barrier under non-uniform control, `|` beside
    `<<` without parentheses). It is fetched from Dawn's newest GitHub release,
    and needs no device. The default suite holds Tint's NaN, uniformity and
    operator-mixing rules with checks of its own (`tint_rules`, `tint_mix`).

  How long a pipeline takes to compile measures the machine's load as much as
  the shader (fn-246 FRICTION.md), so the default suite holds each entry's
  inlined size to a ceiling instead
  (`compile_size::tests::every_entry_inlines_under_the_ceiling`);
  `every_entry_made_cold_alone` beside it measures what that is read from.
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
  <probe command...>`** (fn-259 R4), with nothing else on the card. It stops
  at once, naming them, when processes with telperion in their command line
  or programs cargo built are on the card, and writes no row. It samples `nvidia-smi --query-compute-apps`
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
  proven by a green run. That job keeps only the paths its
  key covers, with an empty crate for each one they do not build, so a test
  that reads a new file fails there until the file is listed. A check that needs an adapter does not belong in it.
- **The moving Three.js tree needs WebGL 2 and no adapter.**
  `tests/browser/three-motion.mjs` draws a moving oak with `WebGLRenderer`
  and runs the bend's GLSL through transform feedback against `deformPoint`:
  `npm run test:three` (`scripts/test-three.mjs`), in a headless Chromium on
  its software renderer (SwiftShader), in CI's `three` jobs.
  With no WebGL 2 context the run is `inconclusive` and fails.
  `three-light.mjs` measures the light in the crown, and
  `three-versions.mjs` draws an oak, a cherry, a birch beside a cherry and a
  cut cherry with both renderers. `WebGPURenderer` draws two materials by the
  nodes of the first where their keys agree: the program's name, the attributes,
  and whether the mesh takes a shadow. A test of two trees needs all three alike.
- **A tree's steps of detail need the same.**
  `tests/browser/three-steps.mjs`, run by the same command, draws a spruce of
  nine years in its step of 0.28 m against the sun, and a birch of eight in
  every near step of `buildThreeSteps`, beside the tree leaf by leaf. It holds
  the pictures' height, outline, cover and brightness together. The light is
  held to the tree drawn many times as sharp: a needle narrower than a pixel is
  lit wrongly by any card. The steps that may miss a bar are listed there by
  name, each with its own bound.
  `STEPS_TREES=norway-spruce` or `silver-birch` draws one of the two.
  Before a release the same file draws a bare oak, `STEPS_TREES=winter`, and on
  a graphics card the seven grown trees, with each renderer, `webgl` and
  `webgpu`, all seven in a run or the species named:
  `STEPS_TREES="webgl silver-birch" npm run test:three -- three-steps`. Those
  runs hold the steps for a tree a few pixels tall too, from overhead as well,
  by the mean of trees of fixed seeds: ten on the card, three in software.
- **The grown trees' steps are read a tree at a time.** Each of the ten trees is
  kept in `.flow/tmp/steps/` once it is read, for the commit, the renderer, the
  card and its driver, and the settings it was read with. Started again, a run
  goes on where it stopped, and it judges a species once all ten are there:

  ```sh
  export CARD_LOCK=<file>                          # where the card is shared
  export STEPS_TREES="webgpu norway-spruce@40"     # one age; without @40, both
  STEPS_SEEDS=0-3 npm run test:three -- three-steps   # some of the trees 0 to 9
  STEPS_SEEDS=none npm run test:three -- three-steps  # draws nothing and judges the ten
  npm run test:three -- three-steps                # the ones missing, and judges
  ```

  A tree is not kept when the browser reported a graphics error or a reading is
  no number: the run is `inconclusive`, names the tree and fails. Nothing is kept
  while a file differs from the commit, on another three.js, or from a server or
  Wasm this run did not make. To read a tree again on the same commit, remove
  `.flow/tmp/steps/`.
  Seconds a spruce holds an RTX 3080, tree 0 with every step and the others with
  the coarser ones (28 Dec 2026, other work on the machine; WebGL at 25 years is
  all ten trees, the rest two or three):

  | Age | Renderer | Tree 0 | Trees 1 to 9 |
  |---|---|---|---|
  | 25 | WebGL | 59 | 16 to 41 |
  | 25 | WebGPU | 72 | 28 and 33 |
  | 40 | WebGL | 152 | 58 |
  | 40 | WebGPU | 188 | 83 |
- **A page that draws with `WebGPURenderer` in a loop is white in a headless
  screenshot**, with a tree or without one (28 Dec 2026). Read the canvas with
  `toDataURL` right after a drawing instead.
- **What a game's map costs is measured by one command, and gates nothing.**
  `npm run bench:game` (`scripts/bench-game.mjs`) draws 3,788 spruces of six
  models as the README of `telperion/three` instances them, at 1920×1080, from
  60, 150 and 1,070 m, with two builds of the package: npm's 0.6.0, or a build
  you name, and this checkout. It gives the card's time for colour and shadow
  apart, the triangles, the memory and a picture a view, says when a build
  differs from itself by more than 5 %, and gives no time where the card has
  no timer: `npm run build`, then `npm run bench:game` with nothing else on the
  card. `-- --counts` leaves the times out.
- **It runs on two versions of three.** The installed three is the lowest the
  peer range allows. `npm run test:three -- --newest`, a part
  of the release check and of no CI job, fetches the one npm's `latest` tag names at that moment, runs the same
  checks, goes on after a red one so that one run names them all, and holds its pictures against the lowest one's. It is red when the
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
  sheet at 768, 390, 375 and 320 px and on its side, and checks sizes, overlaps, the
  keyboard, the notch and the free part the stage is told. At 375, 390 and 768 px
  it also checks cut and obstacle placement. `PHONE_GPU=1` draws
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
    under a 6 GB cap on 25 Dec 2026), and nothing else on the card. It verifies zero page/console errors, non-blank
    WebGPU output, active streaming Hero promotions *during* camera motion,
    bounded main-thread `rAF` frame pacing (catching multi-hundred-MB GPU
    upload stalls), and calm post-stop pixel deltas (catching delayed pop-in
    bursts). It checks for Hero uploads and visible detail during growth, then
    measures new uploads from the Creekside chapter. Set `LANDSCAPE_STILLS_DIR`
    under ignored `raw/` to save a growth still when a Hero appears, one
    moving view and the two stopped views.
  - **A first visit to each page:** `npm run test:first-visit`
    (`scripts/test-first-visit.mjs` -> `tests/browser/first-visit.mjs`). It
    opens home (the explorer's sheet, turned once, until twelve new trees are
    grown and drawn), an open find, a known tree, Landscape and a small
    Landscape until its last tree is grown
    (`valley`), each with a fresh profile and an empty driver cache, while a
    second tab times the GPU process. It fails where that tab waited over 2 s, a
    program was made synchronously, one task handed over several shaders, or the
    page's own thread was held for over 2 s. Run it after a change to what a
    page asks the device for.
    `PAGES=home` picks pages, `BROWSER_URL` a served site, and `STILLS_DIR`
    keeps each canvas; a screenshot of the page leaves a WebGPU canvas out.
- If the browser cannot obtain a hardware WebGPU adapter on the host, report
  `inconclusive` (the standalone script exits with `INCONCLUSIVE`), never pass.
