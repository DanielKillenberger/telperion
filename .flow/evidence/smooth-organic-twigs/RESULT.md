# Result — smooth-organic-twigs

13 Dec 2026. Base `11f1460fa` (master), measured in a separate checkout with its own `target/`.

## Summary

- **R1.** No joint of a carried twig turns more than 18°. A sharper joint is laid as a bend of several nodes between two straight internodes; the internodes stay straight, so every spray still sits on its wood (0.00000 mm gap, limit 0.5 mm).
- **R2.** No twig wood is thinner than a living shoot, no shoot thickens outward, and a shoot leaves thicker wood with a flared base. A fork now starts at 0.81 of its bearer's radius (0.27 to 0.44 before).
- **R3.** The close-up stroke's least half-width rises from 0.46 px to 0.75 px for shoots whose own radius is 0.12 px to 0.36 px on screen. Wood finer than that keeps its width. **Not rendered on a GPU here**; see "Local GPU".
- No species branch, no new catalogue parameter, no wire change.

## Before and after

`measure_twigs` (`crates/telperion-core/src/pipeline/grow/twig_shape_tests.rs`, ignored test), age 40, default seed, leaf floor 0, build time the median of 5. Raw output: `raw/twig_before.txt`, `raw/twig_after.txt` (ignored).

| | Silver birch | European beech | Oregon white oak | Norway spruce |
|---|---|---|---|---|
| Sharpest joint | 102.0° → 18.0° | 19.9° → 17.4° | 24.8° → 17.9° | 33.4° → 18.0° |
| Joint turn, p99 | 50.4° → 17.7° | 11.8° → 11.8° | 15.2° → 14.9° | 27.5° → 17.6° |
| Joint turn, p90 | 35.4° → 15.1° | 7.7° → 7.7° | 9.5° → 9.5° | 19.0° → 14.7° |
| Joints over 18° | 57.6% → 0 | 0 → 0 | 0.2% → 0 | 12.1% → 0 |
| Thinnest wood | 0.324 → 0.450 mm | 0.389 → 0.540 mm | 0.389 → 0.540 mm | 0.778 → 1.080 mm |
| Shoot base / bearer, median | 0.32 → 0.48 | 0.44 → 0.66 | 0.34 → 0.50 | 0.32 → 0.48 |
| Shoot base / bearer, p10 | 0.14 → 0.21 | 0.18 → 0.27 | 0.13 → 0.19 | 0.15 → 0.23 |
| Fork start / bearer, median | 0.44 → 0.81 | 0.29 → 0.81 | 0.27 → 0.81 | 0.69 → 0.95 |
| Tree nodes | 24,328 → 31,029 (+27.5%) | 30,811 → 30,812 | 11,229 → 11,233 | 67,752 → 69,766 (+3.0%) |
| Curve points | 45,701 → 46,904 (+2.6%) | 57,058 → 57,213 | 20,981 → 21,010 | 129,893 → 129,893 |
| Curve runs | 21,120 → 15,622 (−26%) | 25,804 → 25,958 | 9,471 → 9,496 | 61,668 → 59,654 (−3.3%) |
| Sprays | 39,392 → 39,392 | unchanged | unchanged | 44,769 → 44,521 (−0.6%) |
| Build, median | 0.060 → 0.062 s | 0.094 → 0.095 s | 0.041 → 0.042 s | 0.128 → 0.132 s |
| Wood triangles, whole tree | 123,332 → 160,384 (+30.0%) | 178,808 → 177,228 (−0.9%) | 82,364 → 82,076 (−0.3%) | 315,172 → 332,496 (+5.5%) |
| Wood triangles, close | 242,288 → 307,184 (+26.8%) | 551,052 → 573,988 (+4.2%) | 225,676 → 240,240 (+6.5%) | 513,480 → 557,560 (+8.6%) |

At the 14 mm floor (the coarse forest build) nodes, curve points, runs, sprays and whole-tree triangles are identical on all four; close triangles rise 0% (birch), 1.1% (beech), 0.5% (oak) and 0.0% (spruce), which is the flared base.

The birch's cost is its bends: 58% of its joints were corners, and each bend is one or more further stretches of wood. The spruce loses 0.6% of its sprays where a bend shortened an internode below the shootlet.

## Contact

`packed_bases_touch_emitted_wood` now runs every catalogue preset at floors 0 and 0.014 (age 8, seed 101). Seven presets bear cauline sprays; the worst gap is 0.00000 mm on each at both floors. Date palm bears a rosette only and has no twig to test.

## Local GPU

The NVIDIA Vulkan driver on this machine is unavailable until the desktop restarts, so no GPU test and no render ran locally, and R3 was not looked at. What stands in for it:

- a simulation of the 4× sample pattern over every half degree of slope: at 0.46 px the worst stretch of a stroke has no pixel with more than 1 of 4 samples, at 0.75 px every stretch has one with 3;
- tests that fine wood (under 0.12 px) keeps its width and that the CPU tessellation's edges stand at the stroke;
- a test that `ribbon.wgsl` carries the CPU reference's four numbers.

CI's render job is the first GPU run of this change.

## Verification

Run on this machine, 13 Dec 2026, profile `ci`.

| Check | Result |
|---|---|
| `cargo test --profile ci -p telperion-core --test generation_limit_guard` | 2 passed |
| `cargo test --profile ci -p telperion-render --lib compile_size` | passed |
| `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` | 1,086 run, 938 passed, 148 failed, 55 skipped; test run 188 s against 1,560 s |
| of which `telperion-core`, `telperion-wasm` | every test passed |
| of which `telperion-render`, `telperion-tune` | 146 and 2 failed, each on `the GPU device was refused on the device request: Parent device is lost`; no other failure |
| core without geometry (`cargo build`, `cargo test --lib`, `--no-default-features`) | 162 passed, 6 ignored |
| `npm run build`, `node scripts/artifact-budgets.mjs` | every artifact under its ceiling |
| `npm run typecheck` | clean |
| `npm test` | 50 files, 461 passed |
| `cargo fmt --all -- --check` | clean |

The gate exits 1 here because of the 148 GPU tests. They fail the same way on any commit on this machine today; they are not evidence for or against this change.

## Artifact sizes

| Artifact | Bytes | Ceiling |
|---|---|---|
| `dist/telperion.wasm` | 1,056,901 | 1,338,000 |
| `dist/telperion.js` | 2,544 | 200,000 |
| `dist/presets.js` | 90,736 | 200,000 |
| `dist/three.js` | 12,586 | 16,000 |
| growth path | 313,587 Brotli (1,074,521 raw) | |

The core module before packaging (`cargo build --release --target wasm32-unknown-unknown -p telperion-wasm`) is 1,267,382 bytes on the base and 1,270,619 here, +3,237 (+0.26%). The per-PR growth limit is checked by CI.
