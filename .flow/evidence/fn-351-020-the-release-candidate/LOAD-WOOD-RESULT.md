# Wood laid for the load a limb carries: the throwaway build's result, 19 Nov 2026

Builder (Opus), to `LOAD-WOOD-DESIGN.md` with its section 8. Measurement and build only; no verdict on the look, which is the owner's. Branch `fn-351-load-wood` in `.worktrees/loadwood`, local, never pushed. Raw output under that worktree's `.flow/evidence/fn-351-020-the-release-candidate/raw/load-wood/` (gitignored).

## Stage 0: the candidate's limbs under their own weight, before the rule

Run 17:30 to 17:58 on the stage 0 binary (commit `0fa3bc3b5` built with `--features load-probe`, the oak with no `density` row: the candidate's tree). The probe weighs every year's wood pass at 1,000 kg/m³ and reads the last year's; it lays no wood. The oak at 40, seed 1001 kept its digest with the probe on: `8411091564324910132` on the reference checkout of `3f06c3be6`, on the build, and armed [measured]. The trees match `OLD-OAK-LIMBS.md` row for row (same heights, spreads, slenderness).

**Stress** is `M / (π r³ / 4)` with `M = g × hypot(horizontal first moment of all wood beyond the base, about the base)`, `r` from the stored whole section `T`, mass `density × T × length` of every open phytomer beyond, its own at half its length, and each closed subtree's load from the last pass it was open (retired wood none), all in growth space (the grower's rough layout that year). A limb is a branch run of `OLD-OAK-LIMBS.md` (5 cm basal or more, drawn); its stress is that of the run's first phytomer, joined by key. "Read" counts the runs whose base phytomer is in the pass (open, 4 cm or more of whole section); the rest are closed wood.

### Distribution over runs of 5 cm basal and more, MPa

| age | seed | runs | read | p10 | p50 | p90 | max | over 11.1 | over 57 | living ≥10 cm, p50 |
|---|---|---|---|---|---|---|---|---|---|---|
| 40 | 1001 | 22 | 22 | 1.58 | 2.94 | 7.22 | 7.33 | 0 | 0 | 2.13 |
| 40 | 1007 | 29 | 29 | 0.97 | 2.47 | 4.32 | 7.81 | 0 | 0 | 2.52 |
| 40 | 1012 | 21 | 21 | 1.17 | 2.72 | 6.42 | 7.51 | 0 | 0 | 2.20 |
| 120 | 1001 | 92 | 92 | 4.01 | 11.02 | 18.51 | 33.74 | 46 | 0 | 11.31 |
| 120 | 1007 | 257 | 252 | 5.09 | 14.29 | 30.52 | 121.15 | 156 | 3 | 16.45 |
| 120 | 1012 | 146 | 146 | 4.11 | 10.98 | 22.49 | 63.41 | 71 | 3 | 12.04 |
| 300 | 1001 | 128 | 125 | 6.96 | 19.76 | 38.98 | 65.60 | 102 | 3 | 23.42 |
| 300 | 1007 | 273 | 253 | 6.06 | 24.70 | 61.05 | 101.77 | 188 | 31 | 30.32 |
| 300 | 1012 | 355 | 350 | 3.71 | 17.05 | 51.91 | 150.36 | 216 | 25 | 21.63 |

### Every open phytomer in the last pass

| age | seed | open | over 1.01 × 11.1 MPa | over 11.1 | over 57 | worst / 11.1 | within its radius of the ground | laterals thicker than their bearer |
|---|---|---|---|---|---|---|---|---|
| 40 | 1001 | 232,682 | 3 | 4 | 0 | 1.04 | 181 | 0 |
| 40 | 1007 | 354,993 | 22 | 24 | 0 | 1.26 | 591 | 0 |
| 40 | 1012 | 298,259 | 0 | 0 | 0 | 0.91 | 269 | 0 |
| 120 | 1001 | 2,718,819 | 13,106 | 13,444 | 0 | 5.02 | 12 | 0 |
| 120 | 1007 | 5,674,768 | 47,415 | 48,309 | 914 | 12.70 | 17 | 0 |
| 120 | 1012 | 4,023,232 | 18,789 | 19,221 | 50 | 5.71 | 14 | 0 |
| 300 | 1001 | 1,746,706 | 39,824 | 40,387 | 235 | 6.86 | 21 | 0 |
| 300 | 1007 | 4,297,017 | 87,374 | 88,295 | 2,845 | 10.55 | 29 | 0 |
| 300 | 1012 | 7,340,780 | 72,024 | 72,788 | 1,840 | 13.55 | 27 | 0 |

"Within its radius of the ground" is a phytomer whose lower end stands less than its radius above the seed's base: the wood sag treats as resting on the ground, which this rule does not relieve (design 8.3); the count is of phytomers, mostly fine wood at the collar at 40.

### The ten longest limbs at 300, beside `OLD-OAK-LIMBS.md`'s columns

Taper is d50 / basal; mass beyond is in tonnes; reach of the mass centre is the horizontal distance of that mass's centre from the base; rise is the base phytomer's angle above horizontal in growth space.

Seed 1001

| run | order | basal cm | live path m | live reach m | incl. first 2 m ° | tortuosity | slenderness | taper | stress MPa | mass beyond t | centre reach m | base rise ° |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 168 | 1 | 69.27 | 53.89 | 15.93 | 64.41 | 1.04 | 78 | 0.85 | 8.17 | 6.21 | 4.38 | 64.4 |
| 120 | 1 | 104.14 | 53.53 | 4.11 | 67.31 | 1.09 | 51 | 0.70 | 4.95 | 17.98 | 3.11 | 65.5 |
| 259 | 1 | 23.72 | 50.61 | 1.10 | 51.57 | 1.71 | 213 | 0.51 | 16.06 | 0.73 | 2.94 | 54.2 |
| 5016 | 2 | 22.70 | 48.20 | 3.32 | 42.46 | 1.65 | 212 | 0.75 | 47.29 | 0.89 | 6.23 | 32.5 |
| 1063 | 2 | 26.62 | 47.28 | 12.51 | 36.93 | 2.03 | 178 | 0.63 | 35.54 | 1.07 | 6.28 | 35.3 |
| 333 | 1 | 19.54 | 46.58 | 3.77 | 64.14 | 1.60 | 238 | 0.56 | 18.01 | 0.49 | 2.73 | 57.1 |
| 362 | 1 | 24.12 | 45.20 | 7.30 | 51.64 | 1.94 | 187 | 0.55 | 23.42 | 0.77 | 4.29 | 53.0 |
| 113 | 1 | 101.39 | 44.66 | 20.94 | 59.77 | 1.23 | 44 | 0.68 | 12.98 | 20.16 | 6.71 | 65.6 |
| 3717 | 2 | 25.91 | 44.02 | 14.46 | 32.11 | 2.29 | 170 | 0.62 | 40.13 | 0.96 | 7.25 | 26.9 |
| 671 | 1 | 23.41 | 42.31 | 6.80 | 51.04 | 2.15 | 181 | 0.58 | 35.45 | 0.74 | 6.15 | 46.7 |

Seed 1007

| run | order | basal cm | live path m | live reach m | incl. first 2 m ° | tortuosity | slenderness | taper | stress MPa | mass beyond t | centre reach m | base rise ° |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 408 | 1 | 124.35 | 60.34 | 22.49 | 62.65 | 1.05 | 49 | 0.94 | 7.05 | 23.07 | 5.88 | 65.9 |
| 117 | 1 | 120.99 | 57.07 | 28.86 | 64.09 | 1.17 | 47 | 0.45 | 8.18 | 34.08 | 4.26 | 64.2 |
| 1985 | 2 | 66.92 | 55.94 | 20.94 | 50.61 | 1.22 | 84 | 0.56 | 8.58 | 4.14 | 6.21 | 42.4 |
| 274 | 1 | 92.57 | 55.13 | 23.32 | 63.95 | 1.10 | 60 | 0.85 | 5.92 | 17.51 | 2.68 | 64.2 |
| 5038 | 1 | 84.72 | 54.22 | 19.37 | 57.46 | 1.09 | 64 | 0.46 | 10.11 | 9.88 | 6.23 | 61.0 |
| 6799 | 2 | 59.63 | 50.54 | 18.65 | 71.65 | 1.17 | 85 | 0.71 | 7.73 | 3.64 | 4.51 | 74.9 |
| 110 | 1 | 82.16 | 50.00 | 8.42 | 54.67 | 1.09 | 61 | 0.56 | 3.66 | 6.67 | 3.05 | 64.9 |
| 1067 | 1 | 46.42 | 49.98 | 17.98 | 42.36 | 1.05 | 108 | 0.88 | 18.50 | 2.80 | 6.61 | 62.9 |
| 1384 | 2 | 83.66 | 49.95 | 20.66 | 61.41 | 1.25 | 60 | 0.58 | 11.79 | 16.74 | 4.13 | 38.4 |
| 1201 | 2 | 22.85 | 49.76 | 8.47 | 32.92 | 1.94 | 218 | 0.65 | 45.84 | 0.91 | 6.02 | 21.6 |

Seed 1012

| run | order | basal cm | live path m | live reach m | incl. first 2 m ° | tortuosity | slenderness | taper | stress MPa | mass beyond t | centre reach m | base rise ° |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 206 | 1 | 146.16 | 73.88 | 20.12 | 58.17 | 1.11 | 51 | 0.56 | 7.51 | 34.86 | 6.73 | 65.5 |
| 3166 | 2 | 98.36 | 69.79 | 18.60 | 43.42 | 1.04 | 71 | 0.67 | 6.33 | 10.29 | 5.86 | 32.2 |
| 9287 | 3 | 48.89 | 58.90 | 16.79 | 50.64 | 1.45 | 120 | 0.86 | 9.64 | 2.72 | 4.14 | 39.4 |
| 316 | 1 | 104.14 | 57.45 | 15.11 | 62.88 | 1.27 | 55 | 0.75 | 5.51 | 17.27 | 3.60 | 64.6 |
| 11314 | 4 | 17.33 | 57.30 | 16.28 | 57.82 | 1.10 | 331 | 0.88 | 42.64 | 0.42 | 5.29 | 70.5 |
| 112 | 1 | 126.40 | 54.50 | 24.33 | 59.13 | 1.56 | 43 | 0.81 | 17.51 | 38.85 | 9.11 | 64.4 |
| 875 | 2 | 24.61 | 53.12 | 17.89 | 63.63 | 1.94 | 216 | 0.77 | 52.93 | 1.30 | 6.07 | 76.3 |
| 673 | 2 | 24.20 | 50.71 | 6.82 | 31.92 | 2.05 | 210 | 0.69 | 26.98 | 0.92 | 4.16 | 21.3 |
| 6740 | 2 | 22.31 | 47.46 | 12.00 | 47.89 | 1.60 | 213 | 0.82 | 59.21 | 1.00 | 6.58 | 47.2 |
| 6384 | 2 | 19.56 | 46.11 | 11.75 | 23.15 | 1.88 | 236 | 0.81 | 35.34 | 0.70 | 3.79 | 4.8 |

Counted, no verdict: the thick order-1 limbs (70 to 146 cm) stand at 4 to 18 MPa; the thin long runs (17 to 27 cm) at 16 to 59 MPa. A run's long path does not put its mass far out: the mass centre of every limb above lies 2.7 to 9.1 m from its base horizontally.

### Growth-space places against the settled tree's, ten longest order-1 limbs at 300

Each limb's own axis only (from the run's first phytomer to that axis's tip; the run's continuations are on other axes): the largest distance between a phytomer's node in growth space and settled, the distance at the axis tip, and that tip's horizontal reach from the limb's base both ways. Largest offsets: 0.00 to 0.62 m (1001), 0.00 to 0.52 m (1007), 0.00 to 0.14 m (1012, five limbs found); the settled reach is within 0.36 m of the growth-space reach on every limb. Full tables in `raw/load-wood/stage0/summary.md`.

## What was built

Commit `df8bf290c` (code, preset row, tests, re-pins), on `60f295c81` and `0fa3bc3b5` (the gather and the probe) and the cherry-picked slender reader `7b2b1633a`, `5062b7f9e`; scripts `b6b41bd50`, `d8993dac0`. A reference worktree `.worktrees/loadwood-ref` at `3f06c3be6` (own `target/`, the `load_digest` test applied uncommitted) holds the candidate digests; it can be removed.

- `crates/telperion-space/src/girth.rs`, `lay_held`: in the one pass from the tips down, beside the leaf, each open axis gathers its children's loads (mass and first moment, f64, each about its own base, moved to the place it enters): a lateral at its node; a relay by `girth::attached` (`geometry::attach`), its share `t` at the node whose span it stands in and the rest at the node before or the base, as sag does; a continuation at the tip; an open axis with no phytomer passes its children's on. Each phytomer's moment is taken about its own base. `girth::lays` answers true for a `density` row.
- `girth/load.rs`: `STRESS = 11.1e6` (Tarsia et al. 2007, its source in the comment), `holding(M) = π (4M / (π σ))^(2/3)`, the ring of section 8.4 (`leaf_ring = max(0, need − kept)`, `S = kept + leaf_ring`, `load_ring = max(0, T_load − (T + leaf_ring))`), the section solved with its own mass at that section by fixed point to 0.1% (at most 32 steps), and the stored f32 section's mass and moment handed to the bearer (8.1).
- Closed wood: each axis's load at its base from the last pass it was open is kept per axis in the grower (`Grower::weights`), compacted with the axes (`compact.rs`); a closed axis gives it, unchanged, its subtree counted once; a retired subtree (`Fate::Root` or `Fate::Inside`) gives none (8.2). The load is given in full, not at its fade (8.3: the retirement's evaluation yields a subtree's living, not its fade, so the fade would need a pass of its own). A settle on a copy reads no load cache; nothing in the settle writes one.
- `Form::density`, kg/m³, neutral 0, a setting of every age (scale row `Linear [0, 50 000]`, validated). The oak's preset: `/space/ages/<k>/form/density = 1000.0` on the ten ages that carry the wood rows, with the Wood Handbook source in the value file's comment.
- The load probe, `girth/load/probe.rs` and `girth/reading.rs`, behind the `load-probe` feature (core: `load-probe`); `crates/telperion-core/src/pipeline/space/load_reader.rs` joins it to the slender probe's runs. Without the feature the reading is a unit struct with empty methods.
- Tests beside the code: `girth::load_tests` (a species without the row lays no load wood and keeps no load; a horizontal limb of twenty 0.5 m internodes ends within 1% of the stress at its base and over it nowhere, its sapwood the leaf's alone); `grow::cycle::paused::load_tests` (the oak with a row grown paused at 6, 13 and 23 and on to 24 is the tree grown at once, a settle moves no grower, and the rule changed the tree; on one core it is the tree on four). All pass.

## Deviations and readings taken

1. **The pause and cores tests weigh the engine's oak at 20,000 kg/m³, not 1,000.** At 1,000 no base of the 24-year oak passes the stress, so the tree equalled the unweighed one and the tests would have held nothing. Taken: a test-only density; stated in the test.
2. **A closed load is given until retirement, not "until it is a Stand".** A `Stand` exists only once compaction runs, and compaction runs when enough records gather; reading the Stand would make the tree depend on when compaction ran. Retirement (`Fate::Root`) is where its fade is none for good (8.2), so the load stops there.
3. **A bearer that closed before a child retired keeps the child's load inside its own stored load.** "Unchanged" (section 3) read literally. [unknown] how often; not counted.
4. **`space_presets::every_engine_preset_carries_the_engines_species` fails for the oak.** The test holds the preset's species equal to the engine's `oak()`; the preset has the row and the engine's oak does not. Giving the engine's oak the row moved `grow::cycle::tests::the_working_set_and_retirement_leave_the_tree_as_it_was` (see question 1), so it was reverted. Left failing; not loosened.
5. **`catalogue_identity` re-pinned, three digests:** family `5_246_033_049_035_412_640`, walk `926_446_882_003_168_140`, overrides `3_044_004_760_005_311_828`. They digest every family's text, so the new row's neutral 0 moves them for every preset, as fn-351's sapwood rows did; the oak's 1,000 moves them too. No preset's tree moved (below). `src/browser/parameters.generated.ts` regenerated for the row.
6. The 40 and 120 sheets use a frame per age (40: ±8 m, 14 m high; 120: ±20 m, 30 m high); the 300 sheets use `oak-spread/sheet-300.jpg`'s (±32 m, 40 m high), the same hero pose, size and sun.

## The bars

| Bar | Number | Held |
|---|---|---|
| The rule holds: open phytomers over 11.1 MPa by more than 1% after the last pass, oak at 300, seed 1007 | 0 of 4,297,017 (worst 1.000 × 11.1 MPa, on the stored f32 sections) | yes; also 0 on every one of the fifteen build trees |
| Dormant: every other preset's digest | at 40, seed 1001: ordinary, spruce, beech, birch, palm, Telperion, Laurelin equal to `3f06c3be6`'s; `every_preset_grows_the_tree_it_grew_at_sixteen` passes unchanged (the oak too, at 16) | yes |
| Dormant: the oak without the row | 40, seed 1001: `8411091564324910132`, `3f06c3be6`'s; with the row `16500909355217111561` | yes |
| Slenderness at 300, median of limbs ≥10 cm, at or under 100 on each seed | 119 (1001), 112 (1007), 113 (1012); candidate 178, 176, 142 | **no**; under 130 on every seed, so no stop |

## Slenderness and the fit, candidate against build

Median of longest path to a living tip over basal diameter, living runs; the fit is log10 length on log10 basal for runs of 10 cm and more.

| age | seed | order 1 ≥5 cm: candidate / build | all ≥10 cm: candidate / build (n) | p90 ≥10 cm: candidate / build | exponent: candidate / build | R²: candidate / build |
|---|---|---|---|---|---|---|
| 40 | 1001 | 53 / 53 | 42 / 42 (3 / 3) | 47 / 47 | 1.91 / 1.91 | 0.68 / 0.68 |
| 40 | 1007 | 44 / 44 | 39 / 39 (5 / 5) | 44 / 44 | 0.45 / 0.45 | 0.85 / 0.85 |
| 40 | 1012 | 73 / 73 | 37 / 37 (2 / 2) | 42 / 42 | [none] | [none] |
| 80 | 1001 | 65 / 65 | 73 / 73 (22 / 22) | 86 / 86 | 0.50 / 0.50 | 0.55 / 0.56 |
| 80 | 1007 | 69 / 69 | 79 / 79 (40 / 42) | 108 / 97 | 0.41 / 0.46 | 0.34 / 0.43 |
| 80 | 1012 | 68 / 68 | 74 / 72 (24 / 24) | 88 / 88 | 0.55 / 0.56 | 0.55 / 0.56 |
| 120 | 1001 | 97 / 89 | 101 / 93 (43 / 47) | 112 / 109 | 0.54 / 0.59 | 0.53 / 0.65 |
| 120 | 1007 | 113 / 88 | 115 / 99 (91 / 125) | 143 / 134 | 0.46 / 0.51 | 0.45 / 0.57 |
| 120 | 1012 | 104 / 101 | 103 / 97 (53 / 68) | 121 / 113 | 0.54 / 0.56 | 0.53 / 0.62 |
| 200 | 1001 | 157 / 129 | 149 / 118 (73 / 108) | 178 / 151 | 0.37 / 0.50 | 0.38 / 0.62 |
| 200 | 1007 | 153 / 112 | 167 / 113 (162 / 254) | 207 / 140 | 0.37 / 0.57 | 0.27 / 0.60 |
| 200 | 1012 | 125 / 108 | 139 / 103 (127 / 189) | 182 / 131 | 0.38 / 0.54 | 0.21 / 0.48 |
| 300 | 1001 | 181 / 115 | 178 / 119 (63 / 74) | 213 / 161 | 0.42 / 0.64 | 0.25 / 0.60 |
| 300 | 1007 | 74 / 58 | 176 / 112 (124 / 171) | 240 / 148 | 0.39 / 0.59 | 0.23 / 0.57 |
| 300 | 1012 | 51 / 43 | 142 / 113 (103 / 180) | 219 / 161 | 0.48 / 0.63 | 0.18 / 0.49 |

More runs pass 10 cm on the build (thicker wood), so the sets differ in membership.

## The ten longest limbs at 300, the build

Seed 1001

| run | order | basal cm | live path m | live reach m | tortuosity | slenderness | taper | stress MPa | mass beyond t | centre reach m |
|---|---|---|---|---|---|---|---|---|---|---|
| 168 | 1 | 77.85 | 53.88 | 14.05 | 1.04 | 69 | 0.82 | 8.39 | 8.68 | 4.57 |
| 120 | 1 | 104.14 | 53.53 | 4.87 | 1.09 | 51 | 0.78 | 8.58 | 27.24 | 3.56 |
| 257 | 1 | 28.11 | 50.61 | 0.95 | 1.69 | 180 | 0.44 | 11.07 | 0.86 | 2.87 |
| 4929 | 2 | 41.41 | 48.20 | 4.61 | 1.65 | 116 | 0.41 | 11.10 | 1.60 | 4.93 |
| 1056 | 2 | 42.43 | 47.27 | 11.99 | 2.01 | 111 | 0.39 | 11.10 | 1.62 | 5.25 |
| 331 | 1 | 24.36 | 46.57 | 3.37 | 1.59 | 191 | 0.49 | 11.10 | 0.62 | 2.58 |
| 360 | 1 | 33.60 | 45.19 | 6.55 | 1.91 | 135 | 0.39 | 10.87 | 1.07 | 3.85 |
| 113 | 1 | 112.78 | 44.66 | 20.82 | 1.23 | 40 | 0.64 | 11.10 | 24.68 | 6.46 |
| 3644 | 2 | 45.27 | 44.01 | 12.63 | 2.39 | 97 | 0.39 | 11.10 | 1.86 | 5.54 |
| 665 | 1 | 36.84 | 42.31 | 6.57 | 2.11 | 115 | 0.37 | 11.10 | 1.14 | 4.89 |

Seed 1007

| run | order | basal cm | live path m | live reach m | tortuosity | slenderness | taper | stress MPa | mass beyond t | centre reach m |
|---|---|---|---|---|---|---|---|---|---|---|
| 408 | 1 | 152.74 | 60.33 | 20.88 | 1.05 | 40 | 0.88 | 7.87 | 44.18 | 6.35 |
| 117 | 1 | 129.26 | 57.05 | 27.36 | 1.17 | 44 | 0.54 | 10.77 | 56.02 | 4.16 |
| 1956 | 2 | 109.47 | 55.93 | 19.31 | 1.22 | 51 | 0.61 | 4.81 | 10.87 | 5.81 |
| 274 | 1 | 95.72 | 55.12 | 30.22 | 1.10 | 58 | 1.09 | 9.87 | 30.24 | 2.86 |
| 4900 | 1 | 110.24 | 54.22 | 20.66 | 1.09 | 49 | 0.55 | 9.45 | 20.56 | 6.16 |
| 6595 | 2 | 67.84 | 50.54 | 19.84 | 1.17 | 74 | 0.91 | 11.08 | 7.33 | 4.72 |
| 110 | 1 | 112.37 | 49.97 | 8.40 | 1.08 | 44 | 0.57 | 2.69 | 12.42 | 3.08 |
| 1060 | 1 | 69.50 | 49.97 | 7.37 | 1.05 | 72 | 0.86 | 11.10 | 6.15 | 6.06 |
| 1368 | 2 | 106.83 | 49.92 | 19.64 | 1.25 | 47 | 0.62 | 11.10 | 30.07 | 4.50 |
| 1190 | 2 | 42.81 | 49.73 | 8.44 | 1.84 | 116 | 0.35 | 11.10 | 1.92 | 4.53 |

Seed 1012

| run | order | basal cm | live path m | live reach m | tortuosity | slenderness | taper | stress MPa | mass beyond t | centre reach m |
|---|---|---|---|---|---|---|---|---|---|---|
| 206 | 1 | 171.49 | 73.88 | 13.79 | 1.11 | 43 | 0.54 | 8.37 | 57.22 | 7.38 |
| 3127 | 2 | 131.40 | 69.78 | 11.60 | 1.04 | 53 | 0.62 | 5.97 | 20.55 | 6.59 |
| 9142 | 3 | 73.93 | 58.89 | 7.06 | 1.43 | 80 | 0.78 | 10.16 | 8.82 | 4.66 |
| 316 | 1 | 106.39 | 57.42 | 23.10 | 1.27 | 54 | 0.97 | 8.46 | 29.32 | 3.48 |
| 11151 | 4 | 56.42 | 57.30 | 6.40 | 1.06 | 102 | 0.78 | 11.10 | 3.74 | 5.34 |
| 112 | 1 | 171.17 | 54.50 | 23.76 | 1.55 | 32 | 0.60 | 10.94 | 60.49 | 9.08 |
| 867 | 2 | 52.45 | 53.05 | 20.72 | 1.93 | 101 | 0.60 | 11.10 | 3.15 | 5.08 |
| 665 | 2 | 37.74 | 50.68 | 6.83 | 2.00 | 134 | 0.54 | 10.90 | 1.42 | 4.12 |
| 6637 | 2 | 47.09 | 47.44 | 19.82 | 1.59 | 101 | 0.54 | 10.92 | 2.21 | 5.16 |
| 6284 | 2 | 34.22 | 46.09 | 11.57 | 1.83 | 135 | 0.58 | 11.03 | 1.17 | 3.77 |

Run ids differ from the candidate's where the conversion numbers runs differently (thicker wood clears the 0.2 mm draw threshold differently); the limbs are matched by rank, not id. The thin long runs of the candidate's lists (17 to 27 cm, slenderness 170 to 331) are 24 to 70 cm in the build's, slenderness 72 to 191; their paths are unchanged.

## Reported without a bar

**The tree, candidate / build.** Height, spread and across are of the settled wood nodes; DBH of the trunk run at 1.3 m; leaf is the year's leaf as the slender grower counts it; wood is Σ π r² × length over the settled phytomers (drawn, faded).

| age | seed | height m | spread m | across m | DBH cm | leaf m² | wood m³ | tortuosity median ≥10 cm |
|---|---|---|---|---|---|---|---|---|
| 40 | 1001 | 10.65 / 10.65 | 8.48 / 8.48 | 6.62 / 6.62 | 30.84 / 30.84 | 113.55 / 113.55 | 0.637 / 0.637 | 1.026 / 1.026 |
| 40 | 1007 | 10.39 / 10.39 | 9.19 / 9.19 | 8.46 / 8.46 | 39.57 / 39.57 | 180.98 / 180.98 | 1.066 / 1.066 | 1.033 / 1.033 |
| 40 | 1012 | 10.47 / 10.47 | 9.01 / 9.01 | 7.97 / 7.97 | 33.52 / 33.52 | 125.77 / 125.77 | 0.720 / 0.720 | 1.074 / 1.074 |
| 80 | 1001 | 18.02 / 18.02 | 21.40 / 21.04 | 14.78 / 15.06 | 74.49 / 74.49 | 513.77 / 513.77 | 5.902 / 5.927 | 1.046 / 1.046 |
| 80 | 1007 | 18.83 / 18.83 | 26.10 / 26.41 | 23.56 / 25.80 | 103.41 / 103.41 | 1062.69 / 1062.69 | 12.887 / 13.175 | 1.062 / 1.060 |
| 80 | 1012 | 17.97 / 17.97 | 23.12 / 23.14 | 16.92 / 16.76 | 82.43 / 82.43 | 631.77 / 631.77 | 7.629 / 7.651 | 1.059 / 1.059 |
| 120 | 1001 | 27.40 / 27.40 | 27.80 / 29.39 | 23.46 / 22.47 | 106.37 / 106.37 | 967.79 / 967.79 | 16.235 / 16.663 | 1.173 / 1.121 |
| 120 | 1007 | 28.38 / 28.38 | 36.59 / 38.47 | 34.93 / 34.62 | 150.13 / 150.13 | 1974.49 / 1974.49 | 36.480 / 41.710 | 1.125 / 1.100 |
| 120 | 1012 | 25.91 / 25.95 | 33.71 / 33.83 | 28.43 / 26.25 | 124.00 / 124.00 | 1388.62 / 1388.62 | 23.797 / 24.794 | 1.148 / 1.123 |
| 200 | 1001 | 36.48 / 37.00 | 43.05 / 42.18 | 39.18 / 38.08 | 153.01 / 153.01 | 1041.42 / 1041.42 | 45.468 / 53.100 | 1.399 / 1.323 |
| 200 | 1007 | 36.52 / 37.54 | 56.68 / 56.72 | 47.46 / 51.04 | 218.48 / 218.48 | 2198.09 / 2198.09 | 99.122 / 147.424 | 1.363 / 1.279 |
| 200 | 1012 | 38.98 / 39.28 | 55.02 / 52.76 | 47.74 / 45.72 | 192.31 / 192.31 | 1887.24 / 1887.24 | 78.511 / 103.797 | 1.311 / 1.204 |
| 300 | 1001 | 35.80 / 35.91 | 43.36 / 42.90 | 35.42 / 33.03 | 181.34 / 181.34 | 589.87 / 589.87 | 56.931 / 72.461 | 1.702 / 1.658 |
| 300 | 1007 | 38.27 / 39.27 | 54.59 / 57.39 | 50.65 / 48.52 | 257.06 / 257.06 | 1111.12 / 1111.12 | 122.416 / 196.009 | 1.523 / 1.285 |
| 300 | 1012 | 37.76 / 38.64 | 59.33 / 57.27 | 44.41 / 47.88 | 238.62 / 238.62 | 1370.80 / 1370.80 | 110.498 / 162.983 | 1.311 / 1.084 |

The trunk at 1.3 m and the year's leaf are the candidate's to the reported digit at every age: growth reads nothing new, and the trunk's ring stays the leaf's there. The wood rises 0 to 60% (300, seed 1007: 122 to 196 m³).

**Every open phytomer in the last pass, the build.**

| age | seed | open | over 1.01 × 11.1 | load-set rings | largest one-year ring / section, wood ≥4 cm | largest load-set ring / section | within its radius of the ground | laterals thicker than their bearer (≥5 cm) |
|---|---|---|---|---|---|---|---|---|
| 40 | 1001 | 232,682 | 0 | 4 | 0.332 | 0.022 | 181 | 0 (0) |
| 40 | 1007 | 354,993 | 0 | 24 | 0.516 | 0.084 | 591 | 0 (0) |
| 40 | 1012 | 298,259 | 0 | 0 | 0.295 | 0.000 | 269 | 0 (0) |
| 80 | 1001 | 1,328,816 | 0 | 1,149 | 0.367 | 0.262 | 9 | 2 (0) |
| 80 | 1007 | 2,814,754 | 0 | 6,599 | 0.441 | 0.995 | 12 | 12 (3) |
| 80 | 1012 | 1,720,359 | 0 | 1,525 | 0.370 | 0.474 | 13 | 4 (0) |
| 120 | 1001 | 2,718,819 | 0 | 9,836 | 0.384 | 0.307 | 12 | 34 (3) |
| 120 | 1007 | 5,674,768 | 0 | 35,310 | 0.345 | 1.528 | 17 | 69 (16) |
| 120 | 1012 | 4,023,232 | 0 | 14,583 | 0.378 | 0.536 | 14 | 33 (10) |
| 200 | 1001 | 2,864,704 | 0 | 32,946 | 0.233 | 7.445 | 18 | 76 (17) |
| 200 | 1007 | 6,201,925 | 0 | 80,334 | 0.306 | 0.953 | 25 | 97 (17) |
| 200 | 1012 | 6,609,716 | 0 | 46,494 | 0.428 | 0.481 | 22 | 77 (11) |
| 300 | 1001 | 1,746,706 | 0 | 27,682 | 0.203 | 0.532 | 21 | 22 (4) |
| 300 | 1007 | 4,297,017 | 0 | 57,064 | 0.291 | 0.507 | 29 | 80 (25) |
| 300 | 1012 | 7,340,780 | 0 | 47,907 | 0.353 | 0.730 | 27 | 105 (61) |

The largest ring of every phytomer grown before the year, over the section before it, is 899 to 38,201 on both builds (a phytomer's first ring on its primary section); the column above keeps to wood of 4 cm or more. A load-set ring's largest share is up to 7.4 times its section in a year (200, seed 1001), on wood of any size. The candidate has no lateral thicker than its bearer at any age; the build has up to 105 (61 of 5 cm or more) at 300.

**Twelve seeds at 40 (1001 to 1012), medians.**

| | height m | spread m | across m | DBH cm | leaf m² | wood m³ | load-set rings | over 1.01 × 11.1 |
|---|---|---|---|---|---|---|---|---|
| candidate | 10.592 | 9.598 | 8.178 | 38.720 | 182.200 | 1.074 | 0 | 19 |
| build | 10.592 | 9.598 | 8.178 | 38.720 | 182.200 | 1.074 | 21 | 0 |

**Seconds**, oak at 40, seed 1001, `telperion-heavy 8 --threads 1`, `Paused::grow_to` then `settle`, five alternating pairs (`raw/load-wood/seconds.txt`):

| | grow, five runs | grow median | settle median |
|---|---|---|---|
| rule off (every `density` at 0) | 2.146, 2.049, 1.962, 1.794, 1.347 | 1.962 s | 0.477 s |
| rule on | 2.420, 2.360, 2.135, 2.246, 1.790 | 2.246 s | 0.488 s |

The runs fall by a third over the five pairs on both sides; the machine was not idle. [unknown] for 300.

**Ground.** Wood whose lower end stands within its radius of the ground: 9 to 29 phytomers on every tree from 80 on (most at 40 are the collar's fine wood). The rule does not relieve them as sag does (8.3); [unknown] which limbs they belong to.

## Sheets for the owner

In `load-wood/` beside this file, JPEG quality 85, the candidate (`.worktrees/cand/target/ci/spread-probe`, `3f06c3be6`) above and the build (`load-wood-stills`, the same probe on `df8bf290c`) below, each cell captioned with seed, age, the drawn mesh's height, trunk at 1.3 m and crown spread:

- `sheet-300-whole.jpg`, `sheet-300-bare.jpg`: the oak at 300, seeds 1001, 1007, 1012, on `oak-spread/sheet-300.jpg`'s frame, pose, size and sun. Seed 1012's mesh runs past that frame on both builds (`inside_frame` false; x reaches 33.2 and 32.4 m against 32), as it did on the original sheet.
- `sheet-40-120.jpg`: seed 1001 at 40 and 120, in leaf and bare.

Each was opened once to check it is neither blank nor cropped. Rendered 19:26 to 20:25 through `telperion-heavy 12 --gpu 2 --threads 4`; scripts `load-wood/stills/{job.sh,sheet.sh,caption.py}` in the build worktree; raw stills in its `raw/load-wood/stills/`.

## Questions for the host

1. **Retirement now changes the tree, not only its girth.** With a `density` row on the engine's oak (age 40, seed 7, in light), `the_working_set_and_retirement_leave_the_tree_as_it_was` failed: "48028 retired, girth apart None", sections differ beyond the frozen girth it allows. The reference retires nothing, so its shed wood still weighs; the growing tree's retired wood weighs none (8.2). The same holds between `Retiring::AtAge` and `Retiring::Never`. Is that accepted, or should a load leave at the shed's own fade in both? The test was left as it is: the engine's oak carries no row.
2. **`space_presets` and the engine's oak.** Should the engine's `oak()` carry the row (moving question 1's test) or the test admit a preset row the engine lacks? Neither was done.
3. **The bar of 100 is missed at 300 (112 to 119),** with the rule met at every open phytomer. Stage 0's thin long runs carried 16 to 59 MPa; they now sit at 11.1 MPa at their base and are two to three times thicker; their paths are the candidate's (section 4: the rule does not shorten or straighten).
4. **Laterals thicker than their bearer** appear (up to 61 of 5 cm or more at 300), from vector cancellation on the bearer (review item 5). Not acted on.
5. **A load-set ring can be several times its section in one year** (7.4 at most): the rule has no rate (review item 10).

## Commands

```
cd /home/daniel/Projects/telperion/.worktrees
git worktree add -q loadwood-ref 3f06c3be6     # the reference digests, with load_digest applied uncommitted
cd loadwood
TELPERION_HEAVY_RESERVE=8 telperion-heavy 12 --threads 8 -- cargo test --profile ci -p telperion-core --lib --features load-probe --no-run
E=.flow/evidence/fn-351-020-the-release-candidate
bash $E/load-wood/run.sh $PWD/$E/raw/load-wood/bin/stage0 stage0 "40 120 300"          # stage 0 (binary of 0fa3bc3b5)
bash $E/load-wood/run.sh $PWD/$E/raw/load-wood/bin/build build "300 40 80 120 200"     # the build (df8bf290c)
bash $E/load-wood/run.sh <bin> <label> 40 "1001 ... 1012"                              # twelve seeds, both
python3 -I $E/load-wood/summarise.py <stage0|build|candidate> "<ages>"; python3 -I $E/load-wood/twelve.py
LOAD_ID=<preset> LOAD_AGE=40 LOAD_SEED=1001 telperion-heavy 8 --threads 8 -- <bin> load_digest --ignored --nocapture
LOAD_ID=oregon-white-oak LOAD_AGE=40 LOAD_SEED=1001 telperion-heavy 8 --threads 1 -- <bin> load_seconds --ignored --nocapture
cargo test --profile ci -p telperion-space --lib -- girth:: load_tests species::
cargo test --profile ci -p telperion-core --test catalogue_identity --test space_presets --test parameter_reference --test preset_values
cargo test --profile ci -p telperion-core --lib -- every_preset_grows_the_tree_it_grew_at_sixteen
```

Narrow tests run: space lib in full once (two failures fixed: `form.density`'s scale and validation; `the_working_set_and_retirement…` failed only while the engine's oak carried the row; the full space lib was not rerun after the revert, only `girth::`, `species::` and the load tests), the load tests, `catalogue_identity` (re-pinned), `space_presets` (oak fails, item 4), `parameter_reference` (regenerated), `preset_values`, the pinned digests at 16. The whole gate was not run.
