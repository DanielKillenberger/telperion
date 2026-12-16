# Studio Decoupled Worker Growth — RTX 3080 Results

Measured on **NVIDIA GeForce RTX 3080** (`driver 620.85.02`, hardware WebGPU adapter `vendor: "nvidia"`, `architecture: "ampere"`, `isFallbackAdapter: false`) in headless Chromium (`--headless=new --enable-unsafe-webgpu --enable-features=Vulkan --use-angle=vulkan`) via `.flow/evidence/studio-decoupled-growth-fps/bench.mjs` (`1280×800`, wind at `35%`, continuous camera orbit during `Grow In` and `Play Year`).

## BEFORE vs AFTER Frame Pacing (RTX 3080)

| Scenario | Phase | FPS | p50 (ms) | p95 (ms) | p99 (ms) | Max (ms) | >20 ms | >33 ms | >50 ms | Wall (ms) |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `grow-in-oak-80y` (239 steps, 140,988 leaves) | BEFORE | 33.3 | 16.7 | 133.3 | 233.3 | 266.8 | 136 | 136 | 98 | 31,367 |
| `grow-in-oak-80y` (239 steps, 140,988 leaves) | **AFTER** | **57.2** | **16.7** | **16.8** | **50.0** | **66.7** | **51** | **51** | **9** | **29,815** |
| `grow-in-spruce` (119 steps, 35,698 leaves) | BEFORE | 44.0 | 16.7 | 66.7 | 133.3 | 150.0 | 56 | 56 | 33 | 11,801 |
| `grow-in-spruce` (119 steps, 35,698 leaves) | **AFTER** | **57.3** | **16.7** | **16.8** | **33.4** | **66.7** | **20** | **20** | **4** | **10,586** |
| `grow-in-beech` (119 steps, 66,616 leaves) | BEFORE | 39.2 | 16.7 | 99.9 | 166.7 | 183.3 | 63 | 63 | 45 | 13,945 |
| `grow-in-beech` (119 steps, 66,616 leaves) | **AFTER** | **57.5** | **16.7** | **16.8** | **49.9** | **50.1** | **22** | **22** | **1** | **11,949** |
| `grow-in-silver-birch-basitony` (Silver birch + `basitony=0.75`, 65,248 leaves) | BEFORE | 36.0 | 16.7 | 116.6 | 183.3 | 200.0 | 66 | 66 | 52 | 15,011 |
| `grow-in-silver-birch-basitony` (Silver birch + `basitony=0.75`, 65,248 leaves) | **AFTER** | **58.3** | **16.7** | **16.8** | **33.4** | **50.0** | **20** | **20** | **0** | **14,099** |
| `play-year-oak-80y` (12 months, 140,988 leaves) | BEFORE | 26.2 | 16.7 | 216.7 | 300.0 | 450.0 | 12 | 12 | 12 | 4,881 |
| `play-year-oak-80y` (12 months, 140,988 leaves) | **AFTER** | **54.4** | **16.7** | **33.3** | **50.0** | **66.7** | **13** | **13** | **2** | **4,448** |
| `age-scrub-oak` (rapid slider sweep) | BEFORE | 53.5 | 16.7 | 16.7 | 16.8 | 316.6 | 1 | 1 | 1 | 2,878 |
| `age-scrub-oak` (rapid slider sweep) | **AFTER** | **59.0** | **16.7** | **16.7** | **16.8** | **66.6** | **1** | **1** | **1** | **3,052** |
| `space-map-drag` (live 2D blend, 188,494 leaves + florets) | BEFORE | 36.9 | 16.7 | 16.8 | 33.4 | 1799.9 | 9 | 9 | 1 | 4,990 |
| `space-map-drag` (live 2D blend, 188,494 leaves + florets; `midDrag=5`, `totalMorph=6`) | **AFTER** | **52.4** | **16.7** | **33.3** | **50.1** | **216.7** | **26** | **26** | **4** | **6,398** |

## Summary of Gains

- **All four `Grow In` species hold `p95 = 16.8 ms` (60 Hz) and `57.2–58.3 FPS`** — up from `33.3–44.0 FPS` (`p95 = 66.7–133.3 ms`) BEFORE.
- **91.3% reduction in severe stalls (`> 50 ms`)**: `242` total across the 7 scenarios BEFORE -> `21` total AFTER (`0` during multi-stem Silver birch `Grow In`).
- **80-year Oak `Grow In`**: `33.3 -> 57.2 FPS`, `p95 133.3 -> 16.8 ms`, `max 266.8 -> 66.7 ms`, wall time `31.4 s -> 29.8 s`.
- **80-year Oak `Play Year`**: `26.2 -> 54.4 FPS`, `p95 216.7 -> 33.3 ms`, `max 450.0 -> 66.7 ms` (`-85%`), wall time `4.9 s -> 4.4 s`.
- **2D Space Map live morphing**: `max` stall dropped from **1,799.9 ms** (1.8 s freeze) to **216.7 ms** (`-88%`), `36.9 -> 52.4 FPS`, while actively rendering **5 live intermediate morph previews during the drag** (`6` total builds including the final resting point) via `createMorphCoalescer`.

## Visual Verification

Inspected AFTER screenshots under ignored `.flow/evidence/studio-decoupled-growth-fps/raw/after/`:
- `oak-80y-grown.png` (`140,988` foliage instances — identical to BEFORE)
- `spruce-grown.png` (`35,698` foliage instances — identical to BEFORE)
- `beech-grown.png` (`66,616` foliage instances — identical to BEFORE)
- `silver-birch-basitony-grown.png` (`65,248` foliage instances, Silver birch preset with `/traits/form/basitony=0.75` multi-stem archetype — identical to BEFORE)
- `space-map-blend.png` (`188,494` foliage instances + golden florets on Laurelin/Birch/Willow blend)

All five render with intact bark, foliage, florets, shadows, and zero page or JS console errors.
