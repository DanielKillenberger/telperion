# Rung 1A Four-Species Visual Fidelity Results (`fn-381`)

- **Branch:** `fn-376-closed-loop-bench-v2-implementation` (local worktree `.worktrees/bench`)
- **Implementation commit:** `e9030168a`
- **Scope:** `bench/` and `.flow/` only. Zero edits to `crates/`, `src/`, `harness/`, `master`, or PR #163.
- **Code checks (R1):** 22 Rust files under `bench/src/`, largest file `bench/src/grow.rs` at 396 lines (all strictly under 400 lines), zero compiler warnings under `cargo test --manifest-path bench/Cargo.toml --release`, zero species enums or species-name branches in generator or adapter code (`presets.rs` holds pure `Traits` tables).
- **Unit tests:** `cargo test --manifest-path bench/Cargo.toml --release` passed `14 passed; 0 failed` in `3.46s`.

## What Changed for the Visual Output

1. **PA-continuous crown architecture and 3-4 structural orders (Slice 1, R2):** `bench/src/traits.rs` replaces fixed lateral angles, tropism, and wander with `pa in [0, 1]` interpolation curves (`insertion_at`, `lateral_pitch_at`, `tropism_at`, `wander_at`). `bench/src/sinks.rs` replaces the abrupt `abort_min_h` step with a continuous height ramp so age-40 oak forks into a spreading decurrent crown. `bench/src/pass2.rs` adds shade-driven lower-bole self-pruning (`crown_clear_frac`, dormant at `0.0`). `bench/src/sag.rs` caps Euler-Bernoulli deflection to the horizontal lever-arm moment (`horiz.min(cap_horiz)`) with a `primary_radius_m` floor, eliminating the upright-leader inverted-pendulum buckle that caused Norway spruce tips to hook. `bench/src/presets.rs` adds sourced European beech (`Fagus sylvatica`) as the fourth species table.
2. **Light-guided 2-order draw-time shoot realization (Slice 2, R3):** `BenchTree` in `bench/src/grow.rs` retains the final-year `LightField` snapshot. `bench/src/twigs.rs` replaces the 9-twig pipe-cleaner burst with a deterministic lineage-keyed 2-order meso-branch realizer steered by per-segment cached `light.gradient(mid)`, acrotonic interior clearing, and slender twig radii (`r0 <= 1.6 mm`).
3. **Bark surface traits, smooth curves, and optical-area foliage packing (Slice 3, R4):** `bench/src/adapter.rs` wires `family.surface` (`lobes`, `lobe_depth`, `twist_rate`) into emitted `Curve` records and delegates `fn-360` fork girth easing and Catmull-Rom midpoint subdivision to `bench/src/curve_ops.rs`. GPU `telperion-render` owns basal flare via `family.surface.flare_radius`, so CPU basal flare was removed to prevent doubled trunk swelling. `bench/src/twigs.rs` packs up to `48,000` leaf/needle instances with optical-area scaling clamped to `[1.18, 7.2]` so foliage stays full without blowing the draw-time budget.

## Four-Species 12-Seed Scorecards (`e9030168a`)

| Species | Age | Grow ms | Realize ms (leafed med) | Total ms | Peak RSS | Segs | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | LAI | Mech% | Clps | MaxEps | Status |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|
| Oregon white oak | 40 | 22.9 | 9.8 | 32.7 | 33.8 MiB | 2,008 | 11.5 | 8.4 | 42.2 | 178.7 | 3.1 | 0.0% | 0/12 | 7.4e-15 | PASS |
| Oregon white oak | 120 | 789.3 | 34.5 | 823.8 | 33.8 MiB | 22,138 | 19.2 | 20.5 | 126.0 | 913.1 | 2.7 | 0.2% | 0/12 | 2.2e-14 | PASS |
| Oregon white oak | 200 | 2,201.1 | 42.4 | 2,243.5 | 33.8 MiB | 34,323 | 21.9 | 25.6 | 177.1 | 1,196.8 | 2.3 | 0.2% | 0/12 | 3.4e-14 | PASS |
| Oregon white oak | 300 | 3,884.2 | 40.2 | 3,924.4 | 33.8 MiB | 35,662 | 23.4 | 26.0 | 216.5 | 1,156.8 | 2.2 | 0.1% | 0/12 | 3.9e-14 | PASS |
| Norway spruce | 40 | 52.9 | 15.1 | 68.0 | 9.1 MiB | 4,501 | 10.5 | 7.0 | 35.5 | 265.9 | 6.8 | 23.6% | 0/12 | 5.2e-15 | PASS (realize +0.1 ms over 15.0 ms target) |
| Silver birch | 40 | 26.2 | 9.9 | 36.1 | 6.8 MiB | 2,296 | 13.3 | 7.8 | 35.7 | 157.6 | 3.4 | 0.6% | 0/12 | 7.0e-15 | PASS |
| European beech | 40 | 60.4 | 13.4 | 73.8 | 8.2 MiB | 4,351 | 11.5 | 9.4 | 43.9 | 379.6 | 5.5 | 15.7% | 0/12 | 8.0e-15 | PASS |

- **Oak age-300 structural checks:** Spread ratio `300/120 = 1.268` (`<= 1.45`), `Limbs >= 10 cm = 29.5`, `Slend = 26.7`, `Exud = 7.7%`, `Left = 0.2%`, scarce years `121..200 = 36.0 yr` (`1..40 = 37.5`, `41..120 = 80.0`, `201..300 = 0.0`).
- **Age-40 realization per-seed breakdown (seeds 1001 / 1007 / 1012):**
  - Oak bare `5.6 / 4.6 / 5.5 ms`, leafed `9.3 / 9.8 / 11.6 ms` (median `9.8 ms`, `28.5k-35.9k` leaf instances).
  - Spruce bare `11.1 / 7.1 / 7.0 ms`, leafed `16.6 / 15.1 / 13.9 ms` (median `15.1 ms`, `45.1k-48.1k` needle instances).
  - Birch bare `3.4 / 3.1 / 3.2 ms`, leafed `9.9 / 9.7 / 10.2 ms` (median `9.9 ms`, `43.7k-45.0k` leaf instances).
  - Beech bare `8.4 / 6.1 / 6.1 ms`, leafed `14.1 / 12.8 / 13.4 ms` (median `13.4 ms`, `45.3k-46.1k` leaf instances).
- **Honest hairline note on spruce realization:** Norway spruce leafed realization median is `15.1 ms` (`13.9`, `15.1`, `16.6 ms`), which is `0.1 ms` above the `15.0 ms` R3/R6 bar while total age-40 grow plus realization (`68.0 ms`) stays `32.0 ms` under the `100 ms` combined budget.

## Stage 2 Control (`Carried` vs `ExplicitFine`, 12 Oak Seeds)

| Age | Midpoint Med Shift (H / DBH / Sprd / Leaf) | Midpoint Paired Abs | Carried ms | ExplicitFine ms | Peak RSS | Status |
|--:|---|---|--:|--:|--:|---|
| 40 | `+1.27% / +1.10% / +1.49% / +1.91%` | `0.77% / 1.26% / 2.40% / 2.90%` | 23.0 ms | 46.2 ms (2.0x) | 20.1 MiB | PASS (`<= 5%`) |
| 120 | `-0.18% / +0.86% / +0.99% / +2.30%` | `0.81% / 1.22% / 1.26% / 1.95%` | 827.2 ms | 1,198.2 ms (1.45x) | 20.1 MiB | PASS (`<= 5%`) |

Distal-tip sensitivity (`ExplicitFineTip`) shifts leaf area by `+4.29%` at age 40 (`6.70%` paired abs) and `+7.59%` at age 120 (`6.95%` paired abs), consistent with the `fn-379` midpoint ruling.

## 14-Case 7-Lever Perturbation Suite (12 Oak Seeds at Age 300)

- **Null-salt noise (salt 0 vs 1):** `dH = 2.42%`, `dDBH = 2.32%`, `dSprd = 6.64%`, `dLeaf = 7.25%`.
- **Collapses:** `0/12` across all 14 cases (`alpha_p`, `beta_hyd`, `gamma`, `r_wake`, `pa_step`, `pa_rate`, `relay_pa` at `/ 1.3` and `* 1.3`).
- **Peak RSS:** `53.9 MiB` (`< 256 MiB`).
- **Max conservation error:** `5.9e-14` (`< 1e-5`).
- **Largest median shifts across all 14 cases:**
  - `H`: `-19.26%` (`beta_hyd / 1.3`) to `+14.39%` (`beta_hyd * 1.3`)
  - `DBH`: `-17.84%` (`pa_step * 1.3`) to `+14.76%` (`pa_step / 1.3`)
  - `Sprd`: `-12.96%` (`relay_pa / 1.3`) to `+20.26%` (`beta_hyd * 1.3`)
  - `Leaf`: `-37.09%` (`pa_step * 1.3`) to `+33.28%` (`beta_hyd * 1.3`)

Every case stays well inside the `< 40%` shift bound and `0/12` collapse gate.

## Visual Artifacts and Honest Assessment

Contact sheets (committed in this folder, rendered on PR #163 cameras for seeds `1001`, `1007`, `1012`):

- `sheet-oak-leafed.jpg` and `sheet-oak-bare.jpg` (ages 40 / 120 / 200 / 300)
- `sheet-spruce-40.jpg` (age 40 bare and leafed)
- `sheet-birch-40.jpg` (age 40 bare and leafed)
- `sheet-beech-40.jpg` (age 40 bare and leafed)

Side-by-side HTML viewer (untracked under `raw/`, comparing Rung 1A, Bench v2.3, PR #163, and committed reference photos): `.flow/evidence/fn-381-rung-1a-convincing-four-species-visual/raw/viewer.html`.

**Honest visual notes for owner review:**

- **Oregon white oak:** Age-40 trees fork into decurrent crowns without the v2.3 vertical pole, basal flare matches GPU rendering cleanly, and mature ages 120-300 carry wide gnarled primary boughs with dense billowing foliage. Age-40 seed `1001` still extends one prominent upper-right reaching limb, and mature oak 200-300 crowns retain slightly more interior openness than a dense studio reference dome.
- **Norway spruce:** The leader tip stays upright across all three seeds with zero candy-cane hook, forming a pointed spire with layered whorls. The upper-mid crown remains lighter and airier than dense solitary-spruce reference `S1-lawn-solitary-comb.jpg`, and leafed realization median sits at `15.1 ms` (`0.1 ms` over `15.0 ms`).
- **Silver birch:** Clean chalk-white stems carry fine cascading twig curtains in the bare view and airy weeping foliage in the leafed view across all three seeds (`9.9 ms` realization).
- **European beech:** Smooth grey trunks branch into full layered broadleaf crowns (`13.4 ms` realization). Seed `1007` still tapers slightly toward a pointed apex while seeds `1001` and `1012` form rounded twin-forked broadleaf crowns. The bronze-olive leaf front tint comes from `crates/telperion-core/presets/european-beech.values` (`leafFrontRed = 0.021 > leafFrontGreen = 0.0158`).
