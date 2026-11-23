# Overnight Closed-Loop Bench Goal Summary (fn-377)

All three planned children of `fn-377-closed-loop-bench-overnight-goal` completed locally on branch `fn-376-closed-loop-bench-v2-implementation` (worktree `.worktrees/bench`, zero edits to `crates/`, `src/`, `harness/`, root `Cargo.toml`, `master`, or PR #163; never pushed; zero PRs opened), and every child passed an independent Fable 5.2 (`claude-fable-5-2` at `--effort high`) audit with `VERDICT: SHIP`.

## 1. Delivered Children and Audit Trail

1. **Child 1 (`fn-378-bench-v23-oakspruce-fidelity-recovery`, closed DONE, Fable 5.2 R2 `SHIP`, code `2e3c7d145`):**
   - Hoisted 9-direction Beer-Lambert light sweep (`bench/src/light.rs`), continuous 3D aerodynamic wind-drag moment + `SectionScratch` reuse + safeguarded secant-bisection solver (`mechanics.rs`, `solver.rs`), deterministic keyed carried-twig realization (`twigs.rs`, `adapter.rs`), and continuous oak + spruce calibration (`traits.rs`).
   - All frozen Stage 1 oak bars, Bench v2.3 fidelity targets, 14-case 7-lever perturbation checks (`0/12` collapses), and Norway spruce Stage 3 bars passed post-commit (`BENCH-V23-RESULTS.md`).
2. **Child 2 (`fn-379-stage-2-carried-vs-explicitfine-12-seed`, closed DONE, Fable 5.2 R2 `SHIP`, code `b487f3f0a`):**
   - Added `FineMode::ExplicitFine` (`0.5 * fine_shoot_len_m` ratified leaf-centroid midpoint) and `FineMode::ExplicitFineTip` (`1.0 * fine_shoot_len_m` distal-tip sensitivity) in `bench/src/explicit.rs` (`353` lines) sharing the exact same traits, `LightField`, mechanics, and Pass 3/4 solver.
   - Diagnosed and fixed an origin grid-vertex self-shading singularity in `LightField` by cell-centering `(x, y)` by `+0.5` cells.
   - Re-ran post-commit 12-seed oak, spruce, and full 14-case perturbation non-regression checks on `b487f3f0a`: every G2, G3, and midpoint G4 bar passed (`STAGE2-CONTROL-RESULTS.md`).
3. **Child 3 (`fn-380-silver-birch-3rd-species-check-and`, closed DONE, Fable 5.2 R3 `SHIP`, code `95c163b8b`, comment fix `60a872bb9`):**
   - Moved `Traits::oak()`, `Traits::spruce()`, and new `Traits::birch()` into pure value-table module `bench/src/presets.rs` (20 Rust files, all strictly `< 400` lines, largest `light.rs` at `394` lines, zero species enums/branches, `10/10` release tests passing, `0` warnings).
   - Exhaustively partitioned all 44 birch fields into `11` sourced from `silver-birch.values` / `fn-373/BENCH-SOURCES.md`, `12` inherited oak/shared defaults, and `21` bench-calibrated/unverified estimates (`BIRCH-RESULTS.md`).
   - Rendered all 36 bare and leafed stills for oak, spruce, and birch from unified commit `95c163b8b`, viewed every contact sheet directly, and refreshed the live side-by-side owner viewer at `http://127.0.0.1:8766/raw/viewer.html`.

## 2. Final Unified Scorecard (Post-Commit 12-Seed Medians)

| Suite | Age | Runtime | Peak RSS | H (m) | DBH (cm) | Spread (m) | Leaf (m^2) | LAI | Mech% | MaxEps | Collapses |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Oak (`b487f3f0a`, 12 seeds) | 40 | 30.3 ms | 25.6 MiB | 12.3 | 45.3 | 9.8 | 219.1 | 2.9 | 0.0% | 5.7e-15 | 0/12 |
| Oak (`b487f3f0a`, 12 seeds) | 120 | 771.7 ms | 25.6 MiB | 20.2 | 126.7 | 21.6 | 930.6 | 2.4 | 0.4% | 1.9e-14 | 0/12 |
| Oak (`b487f3f0a`, 12 seeds) | 200 | 1,758.7 ms | 25.6 MiB | 22.0 | 176.3 | 24.4 | 1,093.3 | 2.2 | 0.5% | 3.6e-14 | 0/12 |
| Oak (`b487f3f0a`, 12 seeds) | 300 | 3,220.3 ms | 25.6 MiB | 23.2 | 215.0 | 24.5 (1.137x) | 1,002.2 | 2.035 | 0.2% | 3.6e-14 | 0/12 |
| Norway Spruce (`b487f3f0a`, 12 seeds) | 40 | 44.8 ms | 5.9 MiB | 13.8 | 34.5 | 6.5 | 230.4 | 6.8 | 35.9% | 5.6e-15 | 0/12 |
| Silver Birch (`95c163b8b`, 12 seeds) | 40 | 31.0 ms | 5.1 MiB | 14.8 | 35.5 | 8.1 | 159.0 | 3.0 | 0.3% | 5.6e-15 | 0/12 |

- **Oak mature scarcity & stability (`b487f3f0a`):** scarce years `1..40 = 34.5`, `41..120 = 75.5`, `121..200 = 2.0`, `201..300 = 0.0`; `Exud = 8.4%`, `Left = 0.3%`; `Limbs = 34.0`, `Slend = 33.6`; `0/12` collapses across all 14 perturbation cases (`max H/DBH/Sprd` median shift `+20.99%`, `23.02%` paired abs DBH).
- **Stage 2 Control (`b487f3f0a`, 12 oak seeds, cell-centered lattice):**
  - Ratified midpoint (`0.5 * L`): Age 40 med shifts `+1.53% H, +1.58% DBH, -0.90% Sprd, +2.61% Leaf` (paired abs `<= 3.32%`); Age 120 med shifts `+0.72% H, +1.73% DBH, +4.06% Sprd, +3.79% Leaf` (paired abs `<= 2.98%`); `Carried` is `2.00x` faster at 40 (`29.1` vs `58.3 ms`) and `1.55x` faster at 120 (`779.0` vs `1,208.8 ms`), `15.7 MiB` RSS.
  - Distal-tip sensitivity (`1.0 * L`): misses 3 bars narrowly by `+0.08` to `+1.19` percentage points (`Age 40` leaf `+5.08%` med / `6.19%` paired abs; `Age 120` spread `+5.76%` med).

## 3. Owner Decisions Flagged Before Closing fn-377 or Starting Stage 3

1. **Visual verdict in the morning viewer (`http://127.0.0.1:8766/raw/viewer.html`):**
   - **Oak:** Age-40 seed 1007 keeps a straight central leader reaching the top of the `14 m` frame (`abort_min_h = 3.4 m` removed the 1/12 low-fork perturbation collapse at the cost of a more monopodial young oak), and ages 120-300 still show interior woody scaffold through leaf-coated radial boughs rather than a solid dome.
   - **Spruce:** Conical tiered silhouette with order-2 twigs inside the `14 m` frame, with slight upper-leader hooks and visible trunk gaps between upper whorls.
   - **Birch:** Chalk-white leaning stems (seed 1012 arcs ~30 degrees off vertical) with 3-5 open ascending boughs and feathery ascending sprays rather than multi-meter hanging pendulous curtains.
2. **G4 ratification (`fn-379`):** Confirm whether the leaf-centroid midpoint control (`0.5 * fine_shoot_len_m`, matching `Carried`'s bearer midpoint convention) satisfies G4, given the `0.08-1.19 pp` narrow misses under literal distal-tip (`1.0 * L`) sampling.
3. **Stage 3 production transfer requirement (`crates/telperion-space/src/light.rs`):** Because equivalence fails on the origin-anchored production lattice (`shift = 0.0`, Age-40 leaf `+11.00% / 5.58%`), any Stage 3 production port should sweep lattice phase across forest stem placements and cell-center or decouple stem roots from grid vertices.
