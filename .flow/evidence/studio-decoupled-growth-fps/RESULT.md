# Studio Decoupled Worker Growth — RTX 3080 Results

Measured on **NVIDIA GeForce RTX 3080** (`driver 620.85.02`, hardware WebGPU adapter `vendor: "nvidia"`, `architecture: "ampere"`, `isFallbackAdapter: false`) in headless Chromium (`--headless=new --enable-unsafe-webgpu --enable-features=Vulkan --use-angle=vulkan`) via `.flow/evidence/studio-decoupled-growth-fps/bench.mjs` (`1280×800`, wind at `35%`, continuous camera orbit during `Grow In` and `Play Year`).

## BEFORE vs AFTER Frame Pacing (RTX 3080)

| Scenario | Phase | FPS | p50 (ms) | p95 (ms) | p99 (ms) | Max (ms) | >20 ms | >33 ms | >50 ms | Wall (ms) |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `grow-in-oak-80y` (239 steps, 140,988 leaves) | BEFORE | 33.3 | 16.7 | 133.3 | 233.3 | 266.8 | 136 | 136 | 98 | 31,367 |
| `grow-in-oak-80y` (239 steps, 140,988 leaves) | **AFTER** | **58.7** | **16.7** | **16.8** | **33.3** | **50.1** | **27** | **27** | **1** | **25,634** |
| `grow-in-spruce` (119 steps, 35,698 leaves) | BEFORE | 44.0 | 16.7 | 66.7 | 133.3 | 150.0 | 56 | 56 | 33 | 11,801 |
| `grow-in-spruce` (119 steps, 35,698 leaves) | **AFTER** | **58.6** | **16.7** | **16.8** | **33.3** | **50.1** | **11** | **11** | **1** | **9,040** |
| `grow-in-beech` (119 steps, 66,616 leaves) | BEFORE | 39.2 | 16.7 | 99.9 | 166.7 | 183.3 | 63 | 63 | 45 | 13,945 |
| `grow-in-beech` (119 steps, 66,616 leaves) | **AFTER** | **59.4** | **16.7** | **16.8** | **16.8** | **33.4** | **6** | **6** | **0** | **10,455** |
| `grow-in-silver-birch-basitony` (Silver birch + `basitony=0.75`, 65,248 leaves) | BEFORE | 36.0 | 16.7 | 116.6 | 183.3 | 200.0 | 66 | 66 | 52 | 15,011 |
| `grow-in-silver-birch-basitony` (Silver birch + `basitony=0.75`, 65,248 leaves) | **AFTER** | **59.4** | **16.7** | **16.8** | **16.8** | **33.4** | **6** | **6** | **0** | **11,450** |
| `play-year-oak-80y` (12 months, 140,988 leaves) | BEFORE | 26.2 | 16.7 | 216.7 | 300.0 | 450.0 | 12 | 12 | 12 | 4,881 |
| `play-year-oak-80y` (12 months, 140,988 leaves) | **AFTER** | **57.1** | **16.7** | **16.8** | **33.4** | **50.0** | **8** | **8** | **0** | **3,642** |
| `age-scrub-oak` (rapid slider sweep) | BEFORE | 53.5 | 16.7 | 16.7 | 16.8 | 316.6 | 1 | 1 | 1 | 2,878 |
| `age-scrub-oak` (rapid slider sweep) | **AFTER** | **59.1** | **16.7** | **16.8** | **33.3** | **33.4** | **2** | **2** | **0** | **3,164** |
| `space-map-drag` (live 2D blend, 188,494 leaves + florets) | BEFORE | 36.9 | 16.7 | 16.8 | 33.4 | 1799.9 | 9 | 9 | 1 | 4,990 |
| `space-map-drag` (live 2D blend, 188,494 leaves + florets) | **AFTER** | **56.5** | **16.7** | **16.8** | **33.3** | **183.3** | **8** | **8** | **1** | **5,218** |

## Summary of Gains

- **All 7 scenarios now hold `p95 = 16.8 ms` (60 Hz)** — down from `66.7–216.7 ms` during `Grow In` and `Play Year`.
- **98.8% reduction in severe stalls (`> 50 ms`)**: `242` total across the 7 scenarios BEFORE -> `3` total AFTER (`0` during Beech, multi-stem Silver birch, Play Year Oak, and Age Scrub).
- **80-year Oak `Grow In`**: `33.3 -> 58.7 FPS`, `p95 133.3 -> 16.8 ms`, `max 266.8 -> 50.1 ms`, wall time `31.4 s -> 25.6 s` (`-18%` via double-buffered pipelining).
- **80-year Oak `Play Year`**: `26.2 -> 57.1 FPS`, `p95 216.7 -> 16.8 ms`, `max 450.0 -> 50.0 ms`, wall time `4.9 s -> 3.6 s` (`-25%`).
- **2D Space Map live morphing**: `max` stall dropped from **1,799.9 ms** (1.8 s freeze) to **183.3 ms** (`-89.8%`), `36.9 -> 56.5 FPS`.

## Visual Verification

Inspected AFTER screenshots under ignored `.flow/evidence/studio-decoupled-growth-fps/raw/after/`:
- `oak-80y-grown.png` (`140,988` foliage instances — identical to BEFORE)
- `spruce-grown.png` (`35,698` foliage instances — identical to BEFORE)
- `beech-grown.png` (`66,616` foliage instances — identical to BEFORE)
- `silver-birch-basitony-grown.png` (`65,248` foliage instances, Silver birch preset with `/traits/form/basitony=0.75` multi-stem archetype — identical to BEFORE)
- `space-map-blend.png` (`188,494` foliage instances + golden florets on Laurelin/Birch/Willow blend)

All five render with intact bark, foliage, florets, shadows, and zero page or JS console errors.
