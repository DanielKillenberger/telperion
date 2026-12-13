# Result — smooth-organic-twigs

13 Dec 2026. Base `11f1460fa` (master), measured in a separate checkout with its own `target/`.

## Summary

- **R1.** No joint of a carried twig turns more than 18°. A sharper joint is laid as a bend of several nodes between two straight internodes; the internodes stay straight, so every spray still sits on its wood (0.00000 mm gap, limit 0.5 mm).
- **R2.** No twig wood is thinner than a living shoot, no shoot thickens outward, and a shoot leaves thicker wood with a flared base. A fork's first ring is drawn at 0.73 to 0.85 of its bearer's radius (0.37 to 0.83 before).
- **R3.** A near view's stroke is wider: its least half-width rises from 0.46 px to 0.54 px as the view nears from 65 to 160 pixels a metre, so every stretch of it has a pixel with two of its four samples where it had one. It stays within the two existing contracts (half a pixel off the wood's edge, two pixels across). At 65 pixels a metre and further, wood of any radius keeps its width. **Not rendered on a GPU here**; see "Local GPU".
- **R4.** Coarse (14 mm) wood is unchanged on every species. Full-detail whole-tree wood: birch +30.0% triangles and +7.5% vertices, spruce +5.5% and +1.7%, beech and oak under 1%. The host accepted this bound on 13 Dec 2026 (spec, "R4, the bound").
- No species branch, no new catalogue parameter, no wire change.

## Before and after, full detail

`measure_twigs` (`crates/telperion-core/src/pipeline/grow/twig_shape_tests.rs`, ignored test), age 40, default seed, leaf floor 0, build time the median of 5. Raw output: `raw/twig_before.txt`, `raw/twig_after.txt` (ignored). "Whole" frames the tree in 626 of 720 pixels; "close" stands a quarter as far.

| | Silver birch | European beech | Oregon white oak | Norway spruce |
|---|---|---|---|---|
| Sharpest joint | 102.0° → 18.0° | 19.9° → 17.4° | 24.8° → 17.9° | 33.4° → 18.0° |
| Joint turn, p99 | 50.4° → 17.7° | 11.8° → 11.8° | 15.2° → 14.9° | 27.5° → 17.6° |
| Joint turn, p90 | 35.4° → 15.1° | 7.7° → 7.7° | 9.5° → 9.5° | 19.0° → 14.7° |
| Joints over 18° | 57.6% → 0 | 0 → 0 | 0.2% → 0 | 12.1% → 0 |
| Thinnest wood | 0.324 → 0.450 mm | 0.389 → 0.540 mm | 0.389 → 0.540 mm | 0.778 → 1.080 mm |
| First internode's end / bearer, median | 0.32 → 0.48 | 0.44 → 0.66 | 0.34 → 0.50 | 0.32 → 0.48 |
| Fork's first ring as drawn / bearer, median | 0.60 → 0.73 | 0.39 → 0.85 | 0.37 → 0.75 | 0.83 → 0.83 |
| Tree nodes | 24,328 → 31,029 (+27.5%) | 30,811 → 30,812 | 11,229 → 11,233 | 67,752 → 69,766 (+3.0%) |
| Curve points | 45,701 → 46,904 (+2.6%) | 57,058 → 57,213 | 20,981 → 21,010 | 129,893 → 129,893 |
| Curve runs | 21,120 → 15,622 | 25,804 → 25,958 | 9,471 → 9,496 | 61,668 → 59,654 |
| Curve clusters | 21,145 → 15,645 (−26.0%) | 25,834 → 25,987 (+0.6%) | 9,485 → 9,510 (+0.3%) | 61,693 → 59,679 (−3.3%) |
| Sprays | 39,392 → 39,392 | 58,094 → 58,094 | 31,515 → 31,515 | 44,769 → 44,521 (−0.6%) |
| Build, median | 0.060 → 0.063 s | 0.093 → 0.095 s | 0.040 → 0.041 s | 0.124 → 0.132 s |
| Whole: triangles | 123,332 → 160,384 (+30.0%) | 178,808 → 177,228 (−0.9%) | 82,364 → 82,076 (−0.3%) | 315,172 → 332,496 (+5.5%) |
| Whole: vertices | 150,029 → 161,315 (+7.5%) | 197,946 → 197,220 (−0.4%) | 80,372 → 80,231 (−0.2%) | 410,686 → 417,637 (+1.7%) |
| Close: triangles | 242,288 → 307,184 (+26.8%) | 551,052 → 573,988 (+4.2%) | 225,676 → 240,240 (+6.5%) | 513,480 → 557,560 (+8.6%) |
| Close: vertices | 207,925 → 236,773 (+13.9%) | 377,127 → 386,118 (+2.4%) | 149,941 → 156,098 (+4.1%) | 507,137 → 526,715 (+3.9%) |
| Forest detail page, segments | 22,882 → 29,259 (+27.9%) | 28,538 → 28,783 (+0.9%) | 10,467 → 10,517 (+0.5%) | 64,290 → 66,683 (+3.7%) |

The last row is `pack_detail_tree_curve` (`measure_detail_pack`, ignored test in `crates/telperion-render/src/forest/curve_arena/tests.rs`).

The birch's cost is its bends: 58% of its joints were corners, and each bend is one or more further stretches of wood. The spruce loses 0.6% of its sprays where a bend shortened an internode below the shootlet.

## Before and after, coarse (14 mm floor)

| | Silver birch | European beech | Oregon white oak | Norway spruce |
|---|---|---|---|---|
| Tree nodes | 6,524 → 6,524 | 10,359 → 10,359 | 3,810 → 3,810 | 18,521 → 18,521 |
| Curve points | 10,147 → 10,147 | 15,786 → 15,786 | 5,994 → 5,994 | 30,978 → 30,978 |
| Curve clusters | 3,485 → 3,485 | 5,333 → 5,333 | 2,015 → 2,015 | 12,314 → 12,314 |
| Whole: triangles | 47,992 → 47,992 | 88,660 → 88,660 | 48,272 → 48,272 | 116,640 → 116,640 |
| Whole: vertices | 40,950 → 40,950 | 70,214 → 70,214 | 33,383 → 33,383 | 113,749 → 113,749 |
| Close: triangles | 149,832 → 149,832 | 356,216 → 360,028 (+1.1%) | 158,716 → 159,448 (+0.5%) | 299,056 → 299,096 (+0.0%) |
| Close: vertices | 90,032 → 90,032 | 200,597 → 202,465 (+0.9%) | 87,673 → 88,027 (+0.4%) | 202,595 → 202,611 (+0.0%) |

The close rows move with the flared base alone.

## The bend angle, measured (birch, age 40)

| Bend from | Whole: triangles | Forest detail segments | Joints left as corners over 18° |
|---|---|---|---|
| 18° (built) | 160,384 (+30.0%) | 29,259 (+27.9%) | 0 |
| 25° | 144,548 (+17.2%) | 25,999 (+13.6%) | 20% |
| 30° | 136,280 (+10.5%) | 24,831 (+8.5%) | 32% |

The host kept 18° (13 Dec 2026).

## Contact

- `packed_bases_touch_emitted_wood` runs every catalogue preset at floors 0 and 0.014 (age 8, seed 101). Seven presets bear cauline sprays; the worst gap is 0.00000 mm on each at both floors. Date palm bears a rosette only and has no twig to test.
- `a_floor_between_prunes_no_wood_from_under_a_spray` holds the birch and the spruce at floors of 0.5, 1, 2, 4 and 8 mm. Before its fix the birch stood 533 mm off at 2 mm.
- `a_fine_shoots_bend_survives_the_detail_pack` holds a 22° bend through the forest's detail pack.

## Local GPU

The NVIDIA Vulkan driver on this machine is unavailable until the desktop restarts, so no GPU test and no render ran locally, and R3 was not looked at. What stands in for it:

- a simulation of the 4× sample pattern over every half degree of slope: at 0.46 px the worst stretch of a stroke has no pixel with more than 1 of 4 samples, at 0.54 px every stretch has one with 2;
- the same simulation on the slope `twig_coverage.rs` draws: the stroke touches two pixels of a row at most, as that GPU test requires, and would touch three from 0.62 px;
- tests that the stroke is unchanged at 65 pixels a metre and further and that the CPU tessellation's edges stand at it; the existing half-pixel test is unchanged and green;
- a test that `ribbon.wgsl` carries the CPU reference's four numbers.

CI did not render it either: run 49175386277 passed all 13 checks on `764f97305`, but its render job has no GPU adapter, and `twig_coverage`'s two tests returned in 13 and 16 ms without drawing. The stroke has not been seen on any GPU; the first close-up on the owner's machine is its first proof.

## Verification

The measurements above compare `11f1460fa` with this change on it. Master then moved to `23080aa02` (five pull requests, among them a growth change, #219) and was merged in; the tables were not re-measured on the merged tree, and the checks below were.

Run on this machine, 13 Dec 2026, profile `ci`, on the merged tree.

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | clean |
| `cargo test --profile ci -p telperion-core --test generation_limit_guard` | 2 passed |
| `cargo test --profile ci -p telperion-core --lib` | 585 passed, 38 ignored |
| `cargo test --profile ci -p telperion-core --tests` | 0 failed |
| `cargo test --profile ci -p telperion-core --no-default-features --lib` | 165 passed, 6 ignored |
| `cargo test --profile ci -p telperion-wasm` | 16 passed |
| `cargo test --profile ci -p telperion-render --lib -- compile_size shader_tests a_fine_shoots_bend forest_pack` | 9 passed |
| `npm run build`, `node scripts/artifact-budgets.mjs` | every artifact under its ceiling |
| `npm run typecheck` | clean |
| `npm test` | 52 files, 500 passed |

The full gate ran once, on the first commit (`590ec832e`): 1,086 run, 938 passed, 148 failed, every failure `the GPU device was refused on the device request: Parent device is lost` in `telperion-render` (146) or `telperion-tune` (2). It was not repeated after the review fixes (host, 13 Dec 2026: it competes with the GPU work running overnight); CI runs the suites.

## Artifact sizes

On the merged tree.

| Artifact | Bytes | Ceiling |
|---|---|---|
| `dist/telperion.wasm` | 1,060,561 | 1,338,000 |
| `dist/telperion.js` | 2,544 | 200,000 |
| `dist/presets.js` | 90,944 | 200,000 |
| `dist/three.js` | 12,586 | 16,000 |
| growth path | 315,128 Brotli (1,078,181 raw) | |

Before the merge `dist/telperion.wasm` was 1,057,035 bytes; the core module before packaging was 1,267,382 bytes on `11f1460fa` and 1,270,619 with this change (+0.26%). The per-PR growth limit (5%) is checked by CI.
