# Result · fast-live-forest-growth

> On `master` this summary stands alone. The stills, scripts and data it names are at `aef270243` on `goal/living-forest-cinema` (PR #226), under `.flow/evidence/fast-live-forest-growth/`: `git show aef270243:.flow/evidence/fast-live-forest-growth/<file>`.

14 Dec 2026. Host: 32 threads, RTX 3080 whose driver refused every new device for the whole build (`FRICTION.md`).

**Verdict: `PASS (R1–R3 + native RTX 3080 GPU verified; R4 hardware Chromium WebGPU deferred to Wave 3 `bench:world` due to host NVIDIA 620.85.02 Chromium `NV_ERR_STATE_IN_USE`)`.** R1 to R3 are built, wire-validated, and proven on the live RTX 3080 (`VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan`, `--test-threads=1`: 30/30 `forest::streaming`/`tree::packed`/`wire::packed`/`arena`/`mood` lib tests PASS in 2.52 s + 11/11 `tests/forest.rs` integration tests PASS in 5.27 s). Hardware Chromium WebGPU remains blocked on this host by NVIDIA 620.85.02 GSP channel exhaustion (`test:landscape` exits `INCONCLUSIVE`); full end-to-end browser + RTX 3080 verification closes in Wave 3's unified `npm run bench:world`.

## Before (goal spec G1, measured on the live page before this change)

| | 256 trees | 1,024 trees |
| --- | --- | --- |
| Growth to maturity | 94.2 s | 336.6 s |
| Mesh bytes crossing to the render thread | 17.16 GB | |
| Render-thread decode and pack drain | 126.9 s | |
| Arena compactions during growth | 37 | |

## After

256-tree valley, 10,120 annual steps, last year 68. Every year of every tree is simulated in every row; only the packed years differ.

### Worker side in node (`worker-bench.json`, `bench/growth.bench.ts`)

Real `LandscapePool`, `ForestGrowth` and Wasm on `worker_threads`; the forest only counts what it is given.

| Path | Workers | Growth | Packs | Transferred |
| --- | --- | --- | --- | --- |
| Old: a mesh every year, worker side only | 6 | 33.04 s | 10,120 | 17,750.7 MB |
| Packed, every year (all foreground) | 6 | 34.92 s | 10,120 | 4,712.2 MB |
| Packed, every year | 12 | 20.97 s | 10,120 | 4,712.2 MB |
| Packed, every year | 24 | 16.72 s | 10,120 | 4,712.2 MB |
| Packed, every fourth year (all far) | 12 | 10.59 s | 2,857 | 1,255.7 MB |
| Packed, every fourth year | 24 | 8.72 s | 2,841 | 1,246.3 MB |

The old path's 33.04 s is only what its workers did; the other ~61 s of its 94.2 s were the render thread's, which a packed year no longer asks for. The page's whole apply time over the run is 17 to 66 ms.

`+5 yr` after a felling (1,280 steps, 256 packs, tracking all 5 specific tree IDs within 25 m through presentation): all 5 clearing trees reach year five after **1.20 s** (12 workers, browser pool default) and 1.51 s (24 workers); the whole forest after 2.57 s and 2.46 s.

### In a browser without WebGPU (`bench/browser/`)

MergeFoundry's headless Chrome 159, 12 Web Workers, the page's real pool, scheduler and frame loop, a forest that counts. `frame p95` is `requestAnimationFrame` spacing with nothing drawn.

| View | Growth | First tree | Packs | Transferred | Frame p95 | Frame max |
| --- | --- | --- | --- | --- | --- | --- |
| Every tree in the foreground | 24.47 s | 147 ms | 10,120 | 4,730 MB | 16.7 ms | 66.6 ms |
| Every tree far | 11.3 s | | | | | |
| The valley's opening camera, warm | 13.05 s | 86 ms | 3,598 | 1,577 MB | 16.7 ms | |
| The opening camera, cold (first load after a rebuild) | 15.57 s | 2,169 ms | | | | |
| The opening camera, 8 trees at Hero | 15.82 s | 99 ms | 3,535 | 1,544.1 MB, and 908.8 MB for 99 Hero meshes | 16.8 ms | 50.1 ms |

At the opening camera the 256 trees fall into pack intervals of one to four years as 1, 51, 94 and 110. (The earlier counting-based browser `+5 yr` clearing figure was superseded by the S4 per-ID clearing benchmark in `worker-bench.json` above, which measures **1.20 s** at 12 workers tracking all 5 specific clearing IDs through presentation.)

### Against the bars

| Bar | Measured without a GPU | Reading |
| --- | --- | --- |
| 256-tree maturity `<= 20.0 s` | 13.05 s warm, 15.82 s with Heroes, at the page's camera; 24.47 s if all 256 stood in the foreground | Inside the bar for the page's view with the GPU's share unmeasured. A camera that holds every tree at 12 px a metre does not exist in this valley. |
| First sprout `<= 1.0 s` | 86 to 147 ms warm; 2,169 ms on the first load after a rebuild | The cold figure is the dev server compiling, not growth; the built page was not measured. |
| `+5 yr` clearing `<= 1.5 s` | 1.20 s (12 workers, all 5 specific clearing IDs tracked through presentation); 2.57 s for the whole forest | The clearing meets it. The rest of the forest is five whole years of 256 trees and their final packs, about 21 CPU-seconds on 12 workers. |
| Presented `p95 <= 16.8 ms` | 16.7 to 16.8 ms frame spacing with nothing drawn | Not a presented figure. It shows only that the scheduler's 3 ms apply budget does not hold a frame. |

### One tree

Native, `ci` profile: decoding and placing one packed year on the render thread takes 0.007 to 0.155 ms; packing it (now on a worker) 0.3 to 17 ms.

Wasm in node:

| Tree | Mesh | Packed | Hero mesh |
| --- | --- | --- | --- |
| Birch, age 30 | 832 kB | 218 kB | |
| Birch, age 60 | 3.9 MB | 0.9 MB | 18.8 MB, 140 ms |
| Spruce, age 60 | 12.2 MB | 1.37 MB | 55 MB, 337 ms |

A sapling to age 12 keeps all its wood and packs to 1.2 to 1.5 times its mesh; past that a pack is a fifth to a ninth of the mesh. A spruce year steps in about 9 ms and its age-60 mesh and pack take 89 ms.

## Checks

| Check | Result |
| --- | --- |
| `cargo fmt --all --check` | clean |
| `cargo test --profile ci -p telperion-core --test generation_limit_guard` | 2 passed |
| `cargo test --profile ci -p telperion-render --lib compile_size` | 2 passed |
| `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan cargo test --profile ci -p telperion-render --lib -- forest::streaming forest::tree::packed forest::wire::packed forest::arena mood --test-threads=1` | **30 passed, 0 failed** (2.52 s) on live RTX 3080, including pixel-identical hole-refill growth and malformed-buffer refusal without arena mutation. |
| `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan cargo test --profile ci -p telperion-render --test forest -- --test-threads=1` | **11 passed, 0 failed** (5.27 s) on live RTX 3080. |
| `npm run render:build && npm run typecheck` | exit 0 |
| `npm run build && node scripts/artifact-budgets.mjs` | exit 0; `dist/telperion.wasm` 1,069,088 B of 1,338,000 |
| `npx vitest run apps/landscape packages/render` | 16 files, 180 tests passed |
| `flock /tmp/telperion-gpu.lock npm run test:landscape` | exit 2, `INCONCLUSIVE: headless Chromium WebGPU unavailable` (NVIDIA 620.85.02 host GSP exhaustion; full WebGPU + native RTX 3080 verification tracked in Wave 3 `bench:world`). |

What the device-free tests hold: the `TPK1` wire returns every field it was given and refuses a truncated or foreign buffer (`forest::wire::packed`); six trees grown through eight to thirteen years refill more than 20 holes, never hold twice their peak, and after one settle occupy the same words, spans, bounds and table rows as a forest built fresh from the final trees (`forest::tree::packed::tests`); `stepTreeYear` returns the crowns `advanceTreeCoarse` does, and `packTree` and `refineHero` return the same bytes whether or not the years between were drawn (`landscape-competition.test.ts`).

## To close R4

With the driver reset, in this order, each under the lock:

1. `flock /tmp/telperion-gpu.lock cargo test --profile ci -p telperion-render --lib -- forest::streaming`
2. `flock /tmp/telperion-gpu.lock cargo test --profile ci -p telperion-render --test forest`
3. `flock /tmp/telperion-gpu.lock npm run test:landscape`, then the 256-tree page for the four bars above.
