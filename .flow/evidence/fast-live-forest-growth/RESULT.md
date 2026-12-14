# Result · fast-live-forest-growth

14 Dec 2026. Host: 32 threads, RTX 3080 whose driver refused every new device for the whole build (`FRICTION.md`).

**Verdict: `inconclusive`.** R1 to R3 are built and tested without a device. R4 has no WebGPU run: no renderer test that opens a device ran, and no browser run presented a frame of this forest. The numbers below measure everything up to the arena copy (workers, transfer, scheduler, the page's frame loop) and none of the GPU upload or drawing.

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
| Old: a mesh every year, worker side only | 6 | 36.37 s | 10,120 | 17,760.7 MB |
| Packed, every year (all foreground) | 6 | 35.56 s | 10,120 | 4,730 MB |
| Packed, every year | 12 | 21.32 s | 10,120 | 4,730 MB |
| Packed, every year | 24 | 18.32 s | 10,120 | 4,730 MB |
| Packed, every fourth year (all far) | 12 | 10.81 s | 2,823 | 1,241.7 MB |
| Packed, every fourth year | 24 | 9.92 s | 2,855 | 1,256.6 MB |

The old path's 36.37 s is only what its workers did; the other 58 s of its 94.2 s were the render thread's, which a packed year no longer asks for. The page's whole apply time over the run is 18 to 76 ms.

`+5 yr` after a felling (1,280 steps, 256 packs, 5 trees within 25 m): the clearing shows year five after 1.07 s (12 workers) and 1.36 s (24); the whole forest after 2.52 s and 2.48 s.

### In a browser without WebGPU (`bench/browser/`)

MergeFoundry's headless Chrome 159, 12 Web Workers, the page's real pool, scheduler and frame loop, a forest that counts. `frame p95` is `requestAnimationFrame` spacing with nothing drawn.

| View | Growth | First tree | Packs | Transferred | Frame p95 | Frame max |
| --- | --- | --- | --- | --- | --- | --- |
| Every tree in the foreground | 24.47 s | 147 ms | 10,120 | 4,730 MB | 16.7 ms | 66.6 ms |
| Every tree far | 11.3 s | | | | | |
| The valley's opening camera, warm | 13.05 s | 86 ms | 3,598 | 1,577 MB | 16.7 ms | |
| The opening camera, cold (first load after a rebuild) | 15.57 s | 2,169 ms | | | | |
| The opening camera, 8 trees at Hero | 15.82 s | 99 ms | 3,535 | 1,544.1 MB, and 908.8 MB for 99 Hero meshes | 16.8 ms | 50.1 ms |

At the opening camera the 256 trees fall into pack intervals of one to four years as 1, 51, 94 and 110. `+5 yr`: the clearing after 1.07 to 1.12 s, the whole forest after 2.53 to 2.67 s.

### Against the bars

| Bar | Measured without a GPU | Reading |
| --- | --- | --- |
| 256-tree maturity `<= 20.0 s` | 13.05 s warm, 15.82 s with Heroes, at the page's camera; 24.47 s if all 256 stood in the foreground | Inside the bar for the page's view with the GPU's share unmeasured. A camera that holds every tree at 12 px a metre does not exist in this valley. |
| First sprout `<= 1.0 s` | 86 to 147 ms warm; 2,169 ms on the first load after a rebuild | The cold figure is the dev server compiling, not growth; the built page was not measured. |
| `+5 yr` clearing `<= 1.5 s` | 1.07 to 1.12 s at the clearing; 2.5 to 2.7 s for the whole forest | The clearing meets it. The rest of the forest is five whole years of 256 trees and their final packs, about 21 CPU-seconds on 12 workers. |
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
| `flock /tmp/telperion-gpu.lock cargo test --profile ci -p telperion-render --lib` | 263 passed, 28 failed, 3 ignored. All 28 open a device and fail at `Gpu::request` with `Parent device is lost`; they include this change's own `forest::streaming` tests. |
| `npm run render:build && npm run typecheck` | exit 0 |
| `npm run build && node scripts/artifact-budgets.mjs` | exit 0; `dist/telperion.wasm` 1,056,340 B of 1,338,000 |
| `npx vitest run apps packages` | 33 files, 363 tests passed |
| `flock /tmp/telperion-gpu.lock npm run test:landscape` | exit 2, `INCONCLUSIVE: headless Chromium WebGPU unavailable` |

What the device-free tests hold: the `TPK1` wire returns every field it was given and refuses a truncated or foreign buffer (`forest::wire::packed`); six trees grown through eight to thirteen years refill more than 20 holes, never hold twice their peak, and after one settle occupy the same words, spans, bounds and table rows as a forest built fresh from the final trees (`forest::tree::packed::tests`); `stepTreeYear` returns the crowns `advanceTreeCoarse` does, and `packTree` and `refineHero` return the same bytes whether or not the years between were drawn (`landscape-competition.test.ts`).

## To close R4

With the driver reset, in this order, each under the lock:

1. `flock /tmp/telperion-gpu.lock cargo test --profile ci -p telperion-render --lib -- forest::streaming`
2. `flock /tmp/telperion-gpu.lock cargo test --profile ci -p telperion-render --test forest`
3. `flock /tmp/telperion-gpu.lock npm run test:landscape`, then the 256-tree page for the four bars above.
