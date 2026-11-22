# Child 1 (Bench v2.3): Oak and spruce fidelity recovery, wind-drag girth, light-lattice speedup, and carried-twig realization

Child of goal `fn-377-closed-loop-bench-overnight-goal` serving criteria G1, G2, G3, and G6.

## Goal & Context

Close all four fidelity gaps exposed in `fn-376` (`612db620f`) without species branches and while holding `< 50 ms` age-40 and `< 5 s` age-300 runtimes:
1. Optimize `bench/src/light.rs` (hoist per-ray bilinear offsets/weights, skip bounds checks on interior voxels, fast-path zenith ray and zero-depth sky voxels) to cut the `2.9 s` light sweep by `>= 3x`.
2. Add continuous aerodynamic wind-drag moment (`wind_drag_pa` in `ModelConstants`) to `bench/src/mechanics.rs` so open-grown mature limbs thicken mechanically (`Mech% > 0%` at oak 300).
3. Restore multi-order sub-crown ramification, oak `LAI >= 2.0` (40 and 300), oak height `>= 21.0 m` (200 and 300), mature carbon scarcity (`scarce_years(121..300) > 0`), and decurrent young oak silhouette with lower-bole self-pruning, while keeping Norway spruce clearing every frozen Stage 3 bar on the exact same continuous code path.
4. Add deterministic keyed carried-twig realization to `bench/src/adapter.rs` (using only continuous species traits) so bare and leafed stills draw real fine branchlets with seated leaves rather than floating leaf clouds.
5. Refresh all 12-seed oak, spruce, 7-lever perturbation, and unit-test logs, render PR #163 comparison sheets, pass Fable 5.2 audit (`VERDICT: SHIP`), and update the local side-by-side viewer.

## Acceptance Criteria

- **C1 (Architecture & tests):** Zero species branches; every `.rs` file `< 400` lines; zero edits outside `bench/` and `.flow/`; `cargo test --release` passes all strengthened R2 tests plus new light-equivalence and wind-drag moment tests.
- **C2 (Oak 12-seed bars & fidelity):** Age-40 `< 50 ms`, age-300 `< 5,000 ms`, RSS `< 256 MiB`, conservation `< 1e-5`, ALL frozen height/DBH/spread/ratio/slenderness bars PASS (including H `>= 21.0 m` at 200 and 300), oak `LAI >= 2.0` at 40 and 300, `Mech% > 0%` at oak 300, `scarce_years(121..300) > 0`, `Exud < 25%`, `Left < 5%`, `0 / 12` collapses across all 7 levers (`x1.3` and `/1.3`) with H/DBH/spread shifts `< 40%`.
- **C3 (Spruce 12-seed bars):** Age-40 `< 50 ms`, H `10 to 17 m`, DBH `20 to 38 cm`, spread `4 to 10 m`, leaf `100 to 320 m^2`, excurrent conifer form on stills.
- **C4 (Carried-twig stills, viewer, Fable 5.2 SHIP):** Bare and leafed PR #163 sheets rendered via `telperion-heavy 12 --gpu 2 --threads 4`, inspected directly, side-by-side PR #163 comparison live in `http://127.0.0.1:8766/raw/viewer.html`, and Fable 5.2 audit returns `VERDICT: SHIP`.
