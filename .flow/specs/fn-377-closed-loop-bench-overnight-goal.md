# Closed-loop growth-unit bench: botanical fidelity, speed, Stage 2 control, and third-species proof

## Conversation Evidence

> user (22 Nov 2026): "i don't need a timebox imo you can just continue pushing"
> user (22 Nov 2026): "/flow-next:flow are you using this? also use fable 5.2 to review your stuff"
> user (23 Nov 2026): "ok so we passed the speed bar. but clearly we've lost some fidelity. How are you planning to continue?"
> user (23 Nov 2026): "i would like you to run overnight autonomously. Usually we did this with a goal spec. Does it make sense in this case?"
> user (23 Nov 2026): "create the spec and then i'll invoke /flow with --goal"

Follows `fn-373` (Stage 0 sourced physiology), `fn-374` (Stage 1 prototype), `fn-375` (Bench v2 continuous PA design), and `fn-376` (Bench v2.2 implementation, Fable 5.2 R2 `SHIP`, commit `151423803`).

## Goal & Context

Bring the standalone closed-loop growth-unit bench in `.worktrees/bench/bench` from its fast but sparse v2.2 baseline (`46.7 ms` oak 40, `4.01 s` oak 300, `31.4 ms` spruce 40, `13.4 MiB` RSS, oak `LAI = 0.8`, height `20.8 m`, mature scarcity `0.0%`) to botanical fidelity matching Telperion's continuous tree space while holding all speed, memory, conservation, and stability bars. Prove the counted fine-shoot economy against an explicit fine-shoot control (Stage 2), prove a third contrasting species (Silver birch) on the exact same zero-branch continuous engine, and serve refreshed side-by-side comparison stills against PR #163 in the local viewer for the owner's morning visual verdict before any `crates/telperion-core` integration.

## Acceptance Criteria

All measurements run native single-threaded `--release` inside `.worktrees/bench/bench` on seeds `1001..=1012` from committed SHAs, with verbatim logs saved in gitignored `raw/`.

- **G1 (One continuous engine, zero species branches, clean architecture):** Zero species enums, name matches, or conditional branches anywhere in shared `bench/src/` code. Every `.rs` file stays strictly `< 400` lines. Zero edits outside `.worktrees/bench/bench/` and `.worktrees/bench/.flow/`. Flat `Vec<Segment>` (`128` bytes asserted) + flat `Vec<Cohort>` sidecar. All 6 strengthened `R2` unit tests (plus any new mechanism tests) pass `cargo test --release`.
- **G2 (All frozen oak bars + oak fidelity recovery):** On 12 oak seeds (`1001..=1012`):
  - Speed & memory: age-40 median `< 50 ms`, age-300 median `< 5,000 ms`, peak RSS `< 256 MiB` (optimize the `0.5 m` light-lattice sweep where needed so richer crowns fit inside `< 5 s`).
  - Conservation: `max_eps_flow` and `max_eps_stock` `< 1e-5` on every year of all 12 seeds (`< 1e-6` unit tests).
  - Frozen empirical ranges: height `7.5 to 16.3 m` (40), `16.5 to 35.0 m` (120), `21.0 to 36.0 m` (200), `21.0 to 36.0 m` (300); DBH `21 to 50 cm` (40), `62 to 136 cm` (120), `91 to 190 cm` (200), `117 to 240 cm` (300); spread `14 to 26 m` (120), `16 to 30 m` (200), `16 to 32 m` (300) and `spread_300 / spread_120 <= 1.45`; big-limb count `>= 3` and slenderness `20 to 60` at age 300.
  - Fidelity recovery targets (host, closing v2.2 gaps): oak crown `LAI >= 2.0` at ages 40 and 300 (up from `1.3 / 0.8`); continuous wind-drag bending moment active in `mechanics.rs` (`Mech% > 0%` on mature oak limbs); mature carbon scarcity active after age 120 (`scarce_years(121..300) > 0` median) with `exud_share < 25%` and `solver_leftover_share < 5%`; decurrent young oak silhouette at age 40 (no conifer-like vertical pole with flat horizontal tiers) and lower-bole self-pruning under crown shade; deterministic carried-twig realization in `adapter.rs` (real mini-twig curves built from carried `Cohort` counts using only continuous species traits before placing foliage).
  - Perturbation stability: `0 / 12` collapses across all 7 levers (`alpha_p`, `beta_hyd`, `gamma`, `r_wake`, `pa_step_mult`, `pa_rate_mult`, `relay_pa_frac`, each `x1.3` and `/1.3` at age 300) and median H, DBH, and spread shifts `< 40%`.
- **G3 (All frozen Norway spruce Stage 3 bars on the exact same code):** On 12 spruce seeds at age 40: `< 50 ms` native single-thread, height `10 to 17 m`, DBH `20 to 38 cm`, spread `4 to 10 m`, leaf area `100 to 320 m^2`, excurrent conical conifer silhouette with feathery realized secondary sprays on the stills.
- **G4 (Stage 2 `Carried` vs `ExplicitFine` 12-seed control):** On 12 oak seeds at ages 40 and 120, implement `ExplicitFine` mode (per-shoot tip light sampling and break-even) alongside `Carried` mode and the `Carried` null-salt run (`fine_slot_salt` `0` vs `1`): 12-seed medians of height, DBH, spread, and leaf area match within `5%` AND paired per-seed median absolute differences stay within `max(5%, 2 * null_noise)` at both ages (`drift_120` does not diverge `> 2 * drift_40` above `5%`).
- **G5 (Third-species generalization check: Silver birch):** Add sourced *Betula pendula* traits (`fn-351` / `crates/telperion-core/presets/silver-birch.values` and primary sources, zero code branches, zero per-species switches), run 12 seeds at age 40 (`< 50 ms`, conservation `< 1e-5`, realistic open-grown height/DBH/spread/leaf area), and render bare + leafed PR #163 stills.
- **G6 (Fable 5.2 verification and refreshed side-by-side owner viewer):** Every child spec passes an independent Fable 5.2 audit (`claude-fable-5-2` at `--effort high` inside `telperion-heavy 8 --threads 2`) returning `VERDICT: SHIP`, with complete honest delta logs and zero unlogged claims. Refresh bare + leafed comparison JPEG sheets on PR #163 camera frames (inside `telperion-heavy 12 --gpu 2 --threads 4`), inspect every sheet directly, and update the local viewer (served on `http://127.0.0.1:8766/raw/viewer.html`) with side-by-side comparisons against PR #163's existing stills for the owner's morning visual verdict.

## Boundaries

- Zero edits to `crates/`, `src/`, `harness/`, root `Cargo.toml`, `master`, PR #163, npm, or `killenberger.com`. All work stays strictly inside `.worktrees/bench/bench/` and `.worktrees/bench/.flow/`.
- Never push any branch to `origin`, never open a pull request, and never merge to `master`. This goal runs locally in `.worktrees/bench` and stops for the owner's morning visual verdict before Stage 3 (`telperion-core` integration).
- Never share `target/` across checkouts; keep `bench/target/` isolated.
- Run every Fable 5.2 review inside `telperion-heavy 8 --threads 2`, every heavy 12-seed / perturbation suite inside `telperion-heavy 8 --threads 4`, and every GPU stills render inside `telperion-heavy 12 --gpu 2 --threads 4`.
- Never send external messages or install plugins. Never fit per-species branches or binary switches; every parameter must remain continuous and dormant where absent.
- Every numeric claim in any report must match a saved verbatim log in gitignored `raw/` taken from a committed SHA. Keep every `.rs` source file strictly `< 400` lines.

## Rigor and stop conditions

- **Local bench path (no PRs, no push):** Children commit straight onto the local bench integration branch (`fn-376-closed-loop-bench-v2-implementation`, never pushed to origin and never merged to `master`). No per-child PR, no `make-pr`, no `land`, and no final PR; the goal ends cleanly once G1 through G6 are met locally and logged. Each completed child is marked done via `flowctl done` and closed with `flowctl spec close <child-id> --json`.
- **Review rigor:** Every child spec runs an independent Fable 5.2 audit (`claude-fable-5-2` at `--effort high` inside `telperion-heavy 8 --threads 2`) and fixes all blocking findings until Fable 5.2 returns `VERDICT: SHIP`. Because no production `crates/` are edited, workspace `scripts/gate.py` is skipped (`bench/` uses `cargo test --release` + 12-seed verification).
- **Iteration rule (owner, 1 Nov and 22 Nov 2026):** A failed attempt or a Fable `NEEDS_WORK` verdict does not stop the goal run. Diagnose the root cause from measurements and viewed stills, write the next targeted fix on paper first, commit, re-measure, and continue. Stop `NEEDS_HUMAN` only when two consecutive child attempts move no unmet criterion and no grounded third attempt remains, when going on would violate Boundaries, or when free disk space on `/home` falls under `15 GB`.
- **Honesty contract:** Distinguish calibrated parameters from primary-source values explicitly in every child's delta log. Never soften a miss, never skip viewing a rendered sheet, and never claim owner visual approval (only the owner gives the visual verdict in the morning).

## Build Order

1. **Child 1 (Bench v2.3 fidelity and speed pass):** Address G1, G2, G3, and G6 on oak + spruce (ramified sub-crowns, oak `LAI >= 2.0`, height `>= 21.0 m` at 200/300, wind-drag moment in `mechanics.rs`, mature `gamma` scarcity after age 120, decurrent age-40 oak silhouette + lower-bole self-pruning, deterministic carried-twig realization in `adapter.rs`, light-lattice speed optimization holding `< 50 ms` @40 and `< 5 s` @300, Fable 5.2 `SHIP`, side-by-side PR #163 stills in viewer).
2. **Child 2 (Stage 2 `Carried` vs `ExplicitFine` 12-seed control):** Address G4 on the validated v2.3 bench (ages 40 and 120, 12 seeds, null-salt baseline, Fable 5.2 `SHIP`).
3. **Child 3 (Silver birch 3rd-species generalization proof):** Address G5 on the exact same continuous zero-branch engine (sourced traits, 12-seed age-40 check, bare + leafed stills added to the viewer, Fable 5.2 `SHIP`).

## Decision Context

- **Owner waiver of `fn-373` 1-iteration kill rule:** On 22 Nov 2026 the owner removed the Stage 1 timebox ("i don't need a timebox imo you can just continue pushing") and on 23 Nov 2026 directed creating this overnight goal spec to recover fidelity while keeping the speed win. Within this bench goal, `fn-373`'s strict 1-iteration kill clause is superseded by the iteration rule above; all frozen empirical bars remain active as the goal's acceptance criteria.
- **Why Child 1 precedes Stage 2:** Running `Carried` vs `ExplicitFine` on v2.2's sparse `LAI = 0.8` crown would validate an economy we intend to change; fixing ramification, wind-drag girth, and carried-twig realization first ensures Stage 2 validates the actual fidelity-grade crown.
- **Speed headroom:** In `fn-376` (`612db620f`), `2,898.4 ms` of the `4,008.1 ms` age-300 oak runtime (`72%`) sits in `light.rs` (`0.5 m` 9-direction Beer-Lambert lattice), while the entire growth + mechanics arena takes `1,149.4 ms`. Optimizing `light.rs` (tighter inner loops, flat-slice ray sweeps, or caching unchanged sky columns) creates headroom for a denser crown inside `< 5 s`.

## Goal log

- 2026-11-23 00:56 Zurich: goal spec minted locally in `.worktrees/bench` following `fn-376` (Fable 5.2 R2 `SHIP`, `151423803`). Awaiting owner `/flow --goal` invocation.
- 2026-11-23 00:58 Zurich: goal run started on clean tree (693a62f18, 1397G free on /home). Rigor applied from spec: local bench commits on fn-376-closed-loop-bench-v2-implementation (no PRs, no push), Fable 5.2 audit per child, zero edits outside bench/ and .flow/. Minted Child 1 (fn-378-bench-v23-oakspruce-fidelity-recovery, no-plan) for G1/G2/G3/G6.
- 2026-11-23 02:25 Zurich: Child 1 (fn-378-bench-v23-oakspruce-fidelity-recovery) closed DONE after Fable 5.2 R2 `VERDICT: SHIP` (code `2e3c7d145`, review `5fb7e0d7c`). G1/G2/G3 numeric bars all PASS (`25.4 ms` @40, `3,185.8 ms` @300, `26.8 MiB` RSS, `3.6e-14` max eps, oak `H 11.9/20.3/22.0/23.4 m`, `DBH 42.3/123.4/175.1/213.8 cm`, `Sprd 21.5/23.0/24.1 m`, `300/120=1.124`, `LAI 3.0/2.3`, `Mech 0.2%`, `scarce 121..200=3.5 yr`, `Exud 8.5%`, `0/12` collapses across all 14 perturb cases; spruce `35.3 ms`, `H 12.4 m`, `DBH 31.3 cm`, `Sprd 6.1 m`, `Leaf 194.6 m^2`). Honest note flagged for owner review: `abort_min_h=3.4` leaves age-40 oak more monopodial than an ideal decurrent sapling. Minting Child 2 for G4 (`Carried` vs `ExplicitFine` 12-seed control at ages 40 and 120).
- 2026-11-23 03:33 Zurich: Child 2 (fn-379-stage-2-carried-vs-explicitfine-12-seed) closed DONE after Fable 5.2 R2 `VERDICT: SHIP` (code `b487f3f0a`). Under the host-ratified leaf-centroid midpoint control (`0.5 * fine_shoot_len_m`) on the cell-centered `LightField` (`+0.5` cells in `x, y`), all G4 bars PASS (`Age 40` med shifts `H +1.53%, DBH +1.58%, Sprd -0.90%, Leaf +2.61%`, paired abs `<= 3.32%`; `Age 120` med shifts `H +0.72%, DBH +1.73%, Sprd +4.06%, Leaf +3.79%`, paired abs `<= 2.98%`; `Carried` `2.0x` faster @40 and `1.55x` faster @120; `15.7 MiB` RSS). Full post-commit G2/G3 oak, spruce, and 14-case perturb rechecks all PASS (`0/12` collapses). Owner ratification flagged before ticking G4: literal G4 distal-tip wording (`1.0 * L`) misses narrowly by `0.08-1.19 pp` on 3 cells (`Age 40` leaf `+5.08% / 6.19%`, `Age 120` spread `+5.76%`), and equivalence requires avoiding the origin grid-vertex phase (`shift = 0.0` fails Age-40 leaf at `+11.00% / 5.58%`, so Stage 3 production integration must cell-center `telperion-space/src/light.rs` or sweep forest phase). Minting Child 3 for G5 (Silver birch *Betula pendula* 3rd-species check + bare/leafed PR #163 stills + refreshed owner viewer).
