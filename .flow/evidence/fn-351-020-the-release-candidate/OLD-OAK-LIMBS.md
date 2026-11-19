# The old Oregon white oak's limbs: length, girth and slenderness, 19 Nov 2026

Measurement only. Nothing here is a verdict or a comparison with real oaks; that is the host's. No preset, rule or product code was changed.

## Why

The owner, on the release candidate's oak at 300 years: its branches are "too thin for how long they are. Like spaghetti." Nobody had measured how long and how thick its limbs are. This page counts that, for fifteen trees.

## Method as run

- **Code.** Branch `fn-351-slender-probe`, cut from `fn-351-candidate` at `3f06c3be6`, in its own worktree `/home/daniel/Projects/telperion/.worktrees/slender` with its own `target/`. The reader is committed there, local only and not pushed: `b532581cd` adds the reader and `10d7bf92e` the summary script. `.worktrees/cand` was not touched.
- **Reader.** `crates/telperion-core/src/pipeline/space/slender_probe.rs` and `slender_grower.rs`, both `#[cfg(test)]` children of `pipeline::space`. The one line added to `space.rs` is the two `#[cfg(test)] mod` declarations. The test is `#[ignore]`d and runs only by hand. It repeats `space::grow` step by step: `asked`, `pa_rows`, `Establishing::of`, `telperion_space::grow`, `Establishing::apply`, then the conversion `unfolded(.., Unfolding::WHOLE)` and `scaled`. Unlike `grow`, it keeps the settled structure and each axis's drawn nodes. So the tree measured is the pipeline's grown and converted tree: nodes with positions and radii, wood under 0.2 mm not drawn, internodes under 1 mm merged. That is the wood the expansion draws. Neither the expansion nor the mesh ran, so the mesh's root flare is not in any number. The supernatural scale is 1 in every tree.
- **Runs and order.** A branch run is the nodes sharing one `Node::branch` (a lateral starts one; continuations and relays carry it on; the stopped head of a relayed module becomes its own run, as the conversion's `aside` makes it). The trunk is run 1. A run's order is its bearer run's order plus one. The bearer is the run of the node its first node grows from. Runs growing from the root are order 0, and the trunk is the only one in these trees.
- **Living.** The engine's apex state is the test. A *living tip* is the last drawn node of each axis whose `apex_end` is none. Where none of such an axis's wood is drawn, it is the node the axis stands on: its bearer's node for a lateral, its parent's last drawn node otherwise. The tree JSON counts these axes as `living_axes_undrawn`. A run "has a living tip beyond it" when a living tip lies in the node subtree of its first node. Wood already shed is not in the tree.
- **Per run** (rows for every run except the trunk whose basal diameter is 5 cm or more, living or not):
  - basal = 2 x `start_radius` of the run's own first node;
  - path_m = path length from the attachment point (the bearer's node) along the run's own nodes to its own tip, the run node farthest along that path;
  - live_path_m = path length from the attachment point to the farthest living tip in its subtree, through sub-runs; NaN when it has none;
  - live_reach_m = horizontal distance from the attachment point to that tip;
  - base_height_m = attachment point above the root node;
  - incl_first2m_deg = length-weighted mean angle above horizontal over the first 2 m of its own path (the whole path if shorter);
  - d25, d50, d75 = diameter at 25, 50 and 75% of path_m along its own path, linear on each edge from `start_radius` (proximal) to `radius` (distal), as DIAMETER-SCALING.md sampled;
  - tortuosity = path_m / straight distance from attachment point to own tip.
- **Tree.** height = highest node above the root node. Spread = largest width of all node positions over 360 horizontal directions at 0.5 degree steps, and the width at right angles to it (wood only, no leaves). DBH = trunk run diameter where its own path crosses 1.3 m above the root (no flare). Lowest living limb = lowest attachment of an order-1 run with a living tip, given for any size and for runs of 5 cm or more.
- **Summaries** (`slender/summarise.py`, Python, counts and arithmetic only):
  - slenderness = live_path_m / basal (both in metres), over the living runs only;
  - fit = ordinary least squares of log10(live_path_m) on log10(basal m), living runs only; the intercept is in log10 metres;
  - taper = median of d50 / basal over all rows in the set;
  - tortuosity is the median and 90th percentile over all rows in the set.
  - The "order 1" set is order-1 runs of 5 cm basal or more (runs thinner than 5 cm are not in the TSV).
- **Grower, item 6.** From the settled structure, for the ten order-1 runs with the longest live_path (all sizes), at every age and seed; the table below shows 300 on seed 1007. The axis of a run is found by its first node's identity, which is its phytomer's lineage key.
  - Leaf beyond the base = sum over the run's axis from that phytomer on, plus every axis descending from there (laterals and relays standing at or above it, continuations), of `leaf_area(PA) x scale x clamp(leaf_years - (age - cycle), 0, 1)`. This is OLD-OAK-WOOD.md's leaf: with `leafYears` 1 it is last year's leaf. "living" counts it only on axes whose subtree holds a living apex. "all" counts every axis, so it includes axes whose apex ended in the last cycle. The grower's `closed` flag, which OLD-OAK-WOOD.md also used, is not readable without a hook, so the two columns bracket that rule.
  - Section and sapwood at the base are the base phytomer's `girth.rs` fields (`section`, `sapwood`, m2). They are crate-private and are read through the derived `Debug`, as `repeat_tests.rs` reads the structure. No product hook was needed.
  - Check: on every one of the ten limbs, the base phytomer's pipe `radius` x 2 equals the drawn basal diameter, and `section` equals pi r^2.
- **Machine.** Each tree was its own process through `TELPERION_HEAVY_RESERVE=8 telperion-heavy <GB> --threads 8`, one at a time. Requests: 8 GB at 40 and 80 years, 10 GB at 120, 16 GB at 200 and 300 (DIAMETER-SCALING.md asked 10 to 16 GB and reran at 24). Every tree passed at its first request. No GPU, no browser.

## Commands

```
cd /home/daniel/Projects/telperion
git worktree add .worktrees/slender -b fn-351-slender-probe fn-351-candidate
cd .worktrees/slender
TELPERION_HEAVY_RESERVE=8 telperion-heavy 12 --threads 8 -- cargo test --profile ci -p telperion-core --lib --no-run
bash .flow/evidence/fn-351-020-the-release-candidate/slender/run.sh $PWD/target/ci/deps/telperion_core-71f9d19efd7c6d3e
python3 -I .flow/evidence/fn-351-020-the-release-candidate/slender/summarise.py
```

One tree by hand: `SLENDER_AGE=300 SLENDER_SEED=1007 SLENDER_OUT=<dir> <test binary> slender_probe --ignored --nocapture`.

## Run record (19 Nov 2026, Zurich; wall and peak resident memory by `peak.py`)

| age | seed 1001 | seed 1007 | seed 1012 |
|---|---|---|---|
| 40 | 1.2 s, 217 MiB | 2.4 s, 333 MiB | 1.8 s, 276 MiB |
| 80 | 10.9 s, 1,243 MiB | 71.0 s, 2,521 MiB | 32.0 s, 1,562 MiB |
| 120 | 32.2 s, 2,544 MiB | 144.4 s, 5,216 MiB | 42.7 s, 3,692 MiB |
| 200 | 138.9 s, 2,976 MiB | 458.3 s, 6,164 MiB | 235.6 s, 6,255 MiB |
| 300 | 258.4 s, 2,227 MiB | 504.7 s, 4,824 MiB | 689.9 s, 6,806 MiB |

Runs 10:44:30 to 11:28:19. All fifteen exited 0. The queue log is `raw/slender/logs/runs.txt`.

## Files

Raw outputs (gitignored), in this checkout's `raw/slender/` and in the probe worktree's:
- `runs-<age>-<seed>.tsv`: every run of 5 cm or more, all columns;
- `tree-<age>-<seed>.json`: the tree facts;
- `grower-<age>-<seed>.tsv`: item 6 for every tree;
- `summary.md`: the tables below, as the script printed them;
- `logs/`: the queue log and each run's own log.

## Slenderness at a glance (median of longest path to a living tip / basal diameter)

| age | order 1, >=5 cm: 1001 / 1007 / 1012 | all runs >=10 cm: 1001 / 1007 / 1012 | trunk height / DBH: 1001 / 1007 / 1012 |
|---|---|---|---|
| 40 | 53 / 44 / 73 | 42 / 39 / 37 | 34.5 / 26.2 / 31.2 |
| 80 | 65 / 69 / 68 | 73 / 79 / 74 | 24.2 / 18.2 / 21.8 |
| 120 | 97 / 113 / 104 | 101 / 115 / 103 | 25.8 / 18.9 / 20.9 |
| 200 | 157 / 153 / 125 | 149 / 167 / 139 | 23.8 / 16.7 / 20.3 |
| 300 | 181 / 74 / 51 | 178 / 176 / 142 | 19.7 / 14.9 / 15.8 |

At 300 the order-1 set is small (7, 15 and 5 runs of 5 cm or more), so its medians rest on few limbs. The 10 cm set holds 63, 124 and 103 living runs.

## Counted facts worth a second look (no verdicts)

- **The trunk run ends low at 300.** The trunk run's own path is 7.70 m (1001) and 7.40 m (1012) at 300, against 33.7 and 29.0 m at 200; on 1007 it is 22.2 m. The tree's height is carried on by other runs (a relay's or a lateral's). So "trunk path / DBH" (4.2 and 3.1) is not the trunk's slenderness at 300; height / DBH is given beside it.
- **The lowest living limb of 5 cm or more is the same attachment at every age from 120 to 300:** 4.72 m (1001), 4.55 m (1007), 4.68 m (1012). These are the same run ids in several trees (120 and 168 on 1001, 206 and 316 on 1012).
- **Long, thin, wandering runs at 200 and 300.** The ten longest limbs at 300 span two ends:
  - large order-1 runs, 70 to 146 cm basal, slenderness 43 to 78;
  - runs of 17 to 27 cm basal reaching 42 to 57 m to a living tip, slenderness 170 to 331, tortuosity 1.6 to 2.3.
  Seed 1007 also has runs between them: 46 to 67 cm basal, slenderness 84 to 108. The thin end is what lifts the 90th percentiles to 213 to 253.
- **The fit's exponent** of length on basal diameter falls with age in the 10 cm set: 0.41 to 0.55 at 80 to 120, 0.37 to 0.38 at 200, 0.39 to 0.48 at 300. R2 falls with it, 0.53 to 0.55 at 120 to 0.18 to 0.25 at 300.
- **Sapwood at the base of the ten longest order-1 limbs at 300 (seed 1007)** is 1.0 to 11.4% of their section. The two thickest (124 and 121 cm) are at 2.5% and 10.6%, and carry 82 and 347 m2 of last year's living leaf beyond them.

## Not measured

- Every tree was measured; none needed more than its first request (largest peak 6.8 GiB).
- The drawn mesh (root flare, the expansion's twig layer, leaves) was not read; spread is of wood nodes only.
- Wood under 0.2 mm is not in the converted tree. Living apexes on such wood are placed at their bearer's node (`living_axes_undrawn` in each tree JSON).
- The grower's `closed` flag was not read (see item 6 above); leaf beyond a base is given both ways.
- Runs under 5 cm basal are not in the TSVs; they enter only the "lowest living order-1 (any)" height and the grower ranking.

### Tree

| age | seed | nodes | height m | spread m | across m | DBH cm | height/DBH | trunk path m | trunk path/DBH | lowest living order-1 m (any) | (>=5 cm) | runs >=5 cm | grow s |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 40 | 1001 | 310,293 | 10.65 | 8.48 | 6.62 | 30.84 | 34.5 | 11.12 | 36.0 | 0.32 | 0.32 | 22 | 0.7 |
| 40 | 1007 | 450,273 | 10.39 | 9.19 | 8.46 | 39.57 | 26.2 | 10.88 | 27.5 | 0.32 | 1.35 | 29 | 1.1 |
| 40 | 1012 | 361,871 | 10.47 | 9.01 | 7.97 | 33.52 | 31.2 | 11.10 | 33.1 | 0.36 | 0.36 | 21 | 1.1 |
| 80 | 1001 | 1,685,930 | 18.02 | 21.40 | 14.78 | 74.49 | 24.2 | 19.88 | 26.7 | 1.03 | 4.72 | 45 | 6.4 |
| 80 | 1007 | 3,257,309 | 18.83 | 26.10 | 23.56 | 103.41 | 18.2 | 18.89 | 18.3 | 2.66 | 2.66 | 129 | 42.9 |
| 80 | 1012 | 2,065,922 | 17.97 | 23.12 | 16.92 | 82.43 | 21.8 | 19.37 | 23.5 | 1.12 | 1.12 | 76 | 21.4 |
| 120 | 1001 | 3,433,003 | 27.40 | 27.80 | 23.46 | 106.37 | 25.8 | 28.33 | 26.6 | 4.72 | 4.72 | 92 | 24.7 |
| 120 | 1007 | 6,604,855 | 28.38 | 36.59 | 34.93 | 150.13 | 18.9 | 26.05 | 17.4 | 4.10 | 4.55 | 257 | 130.6 |
| 120 | 1012 | 4,734,654 | 25.91 | 33.71 | 28.43 | 124.00 | 20.9 | 27.08 | 21.8 | 4.68 | 4.68 | 146 | 31.5 |
| 200 | 1001 | 3,795,820 | 36.48 | 43.05 | 39.18 | 153.01 | 23.8 | 33.66 | 22.0 | 4.72 | 4.72 | 200 | 131.0 |
| 200 | 1007 | 7,505,786 | 36.52 | 56.68 | 47.46 | 218.48 | 16.7 | 25.24 | 11.6 | 4.55 | 4.55 | 434 | 415.8 |
| 200 | 1012 | 7,394,588 | 38.98 | 55.02 | 47.74 | 192.31 | 20.3 | 29.00 | 15.1 | 4.68 | 4.68 | 312 | 216.4 |
| 300 | 1001 | 2,295,061 | 35.80 | 43.36 | 35.42 | 181.34 | 19.7 | 7.70 | 4.2 | 4.72 | 4.72 | 128 | 252.8 |
| 300 | 1007 | 4,864,856 | 38.27 | 54.59 | 50.65 | 257.06 | 14.9 | 22.21 | 8.6 | 4.55 | 4.55 | 273 | 468.4 |
| 300 | 1012 | 7,289,425 | 37.76 | 59.33 | 44.41 | 238.62 | 15.8 | 7.40 | 3.1 | 4.68 | 4.68 | 355 | 650.4 |

### Summary: order-1 runs, basal >= 5 cm

| age | seed | runs | living | slenderness median | p10 | p90 | exponent | intercept (log10 m) | R2 | fit n | taper d50/basal median | tortuosity median | p90 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 40 | 1001 | 14 | 14 | 53 | 43 | 92 | 0.22 | 0.89 | 0.08 | 14 | 0.61 | 1.014 | 1.064 |
| 40 | 1007 | 12 | 12 | 44 | 34 | 87 | 0.36 | 1.03 | 0.22 | 12 | 0.59 | 1.031 | 1.043 |
| 40 | 1012 | 11 | 11 | 73 | 43 | 97 | 0.16 | 0.89 | 0.11 | 11 | 0.53 | 1.006 | 1.078 |
| 80 | 1001 | 15 | 15 | 65 | 42 | 82 | 0.71 | 1.54 | 0.71 | 15 | 0.64 | 1.055 | 1.099 |
| 80 | 1007 | 16 | 16 | 69 | 41 | 104 | 0.61 | 1.50 | 0.84 | 16 | 0.49 | 1.058 | 1.155 |
| 80 | 1012 | 18 | 18 | 68 | 38 | 95 | 0.62 | 1.46 | 0.71 | 18 | 0.63 | 1.047 | 1.175 |
| 120 | 1001 | 19 | 19 | 97 | 51 | 107 | 0.54 | 1.58 | 0.71 | 19 | 0.64 | 1.100 | 1.311 |
| 120 | 1007 | 19 | 19 | 113 | 42 | 136 | 0.59 | 1.61 | 0.79 | 19 | 0.59 | 1.103 | 1.281 |
| 120 | 1012 | 29 | 29 | 104 | 46 | 122 | 0.58 | 1.58 | 0.72 | 29 | 0.68 | 1.086 | 1.211 |
| 200 | 1001 | 24 | 24 | 157 | 65 | 210 | 0.41 | 1.68 | 0.73 | 24 | 0.65 | 1.258 | 1.800 |
| 200 | 1007 | 22 | 22 | 153 | 45 | 207 | 0.45 | 1.67 | 0.69 | 22 | 0.64 | 1.171 | 1.681 |
| 200 | 1012 | 16 | 15 | 125 | 41 | 185 | 0.51 | 1.65 | 0.51 | 15 | 0.64 | 1.297 | 1.780 |
| 300 | 1001 | 7 | 7 | 181 | 48 | 223 | 0.06 | 1.70 | 0.20 | 7 | 0.58 | 1.601 | 2.023 |
| 300 | 1007 | 15 | 15 | 74 | 48 | 253 | 0.52 | 1.76 | 0.56 | 15 | 0.66 | 1.108 | 2.328 |
| 300 | 1012 | 5 | 5 | 51 | 36 | 64 | 0.87 | 1.66 | 0.94 | 5 | 0.75 | 1.273 | 2.082 |

### Summary: all runs, basal >= 10 cm

| age | seed | runs | living | slenderness median | p10 | p90 | exponent | intercept (log10 m) | R2 | fit n | taper d50/basal median | tortuosity median | p90 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 40 | 1001 | 3 | 3 | 42 | 40 | 47 | 1.91 | 2.48 | 0.68 | 3 | 0.51 | 1.026 | 1.059 |
| 40 | 1007 | 5 | 5 | 39 | 36 | 44 | 0.45 | 1.13 | 0.85 | 5 | 0.59 | 1.033 | 1.129 |
| 40 | 1012 | 2 | 2 | 37 | 33 | 42 | [none] | [none] | [none] | 2 | 0.46 | 1.074 | 1.077 |
| 80 | 1001 | 22 | 22 | 73 | 48 | 86 | 0.50 | 1.43 | 0.55 | 22 | 0.67 | 1.046 | 1.093 |
| 80 | 1007 | 40 | 40 | 79 | 42 | 108 | 0.41 | 1.40 | 0.34 | 40 | 0.59 | 1.062 | 1.158 |
| 80 | 1012 | 24 | 24 | 74 | 41 | 88 | 0.55 | 1.47 | 0.55 | 24 | 0.65 | 1.059 | 1.170 |
| 120 | 1001 | 43 | 43 | 101 | 60 | 112 | 0.54 | 1.60 | 0.53 | 43 | 0.64 | 1.173 | 1.400 |
| 120 | 1007 | 91 | 91 | 115 | 54 | 143 | 0.46 | 1.58 | 0.45 | 91 | 0.63 | 1.125 | 1.417 |
| 120 | 1012 | 53 | 53 | 103 | 55 | 121 | 0.54 | 1.60 | 0.53 | 53 | 0.62 | 1.148 | 1.390 |
| 200 | 1001 | 74 | 73 | 149 | 74 | 178 | 0.37 | 1.64 | 0.38 | 73 | 0.66 | 1.399 | 1.685 |
| 200 | 1007 | 169 | 162 | 167 | 66 | 207 | 0.37 | 1.65 | 0.27 | 162 | 0.70 | 1.363 | 1.802 |
| 200 | 1012 | 129 | 127 | 139 | 55 | 182 | 0.38 | 1.59 | 0.21 | 127 | 0.68 | 1.311 | 1.749 |
| 300 | 1001 | 63 | 63 | 178 | 63 | 213 | 0.42 | 1.75 | 0.25 | 63 | 0.71 | 1.702 | 2.250 |
| 300 | 1007 | 131 | 124 | 176 | 60 | 240 | 0.39 | 1.71 | 0.23 | 124 | 0.76 | 1.523 | 2.356 |
| 300 | 1012 | 104 | 103 | 142 | 42 | 219 | 0.48 | 1.70 | 0.18 | 103 | 0.73 | 1.311 | 2.378 |

### Dead wood among the runs of basal >= 5 cm

| age | seed | runs | with no living tip | share of runs | path m of all | path m of dead | share of path |
|---|---|---|---|---|---|---|---|
| 40 | 1001 | 22 | 0 | 0.0% | 68.3 | 0.0 | 0.0% |
| 40 | 1007 | 29 | 0 | 0.0% | 105.1 | 0.0 | 0.0% |
| 40 | 1012 | 21 | 0 | 0.0% | 73.9 | 0.0 | 0.0% |
| 80 | 1001 | 45 | 0 | 0.0% | 338.0 | 0.0 | 0.0% |
| 80 | 1007 | 129 | 0 | 0.0% | 934.0 | 0.0 | 0.0% |
| 80 | 1012 | 76 | 0 | 0.0% | 473.2 | 0.0 | 0.0% |
| 120 | 1001 | 92 | 0 | 0.0% | 950.8 | 0.0 | 0.0% |
| 120 | 1007 | 257 | 6 | 2.3% | 2598.2 | 23.0 | 0.9% |
| 120 | 1012 | 146 | 0 | 0.0% | 1402.9 | 0.0 | 0.0% |
| 200 | 1001 | 200 | 10 | 5.0% | 2530.2 | 60.6 | 2.4% |
| 200 | 1007 | 434 | 16 | 3.7% | 5873.8 | 224.6 | 3.8% |
| 200 | 1012 | 312 | 14 | 4.5% | 4068.0 | 138.5 | 3.4% |
| 300 | 1001 | 128 | 4 | 3.1% | 2130.0 | 30.5 | 1.4% |
| 300 | 1007 | 273 | 23 | 8.4% | 3963.3 | 233.3 | 5.9% |
| 300 | 1012 | 355 | 14 | 3.9% | 3520.3 | 70.2 | 2.0% |

### Ten longest limbs (longest path to a living tip), age 40, seed 1001

| run | order | basal_cm | base_height_m | path_m | live_path_m | live_reach_m | incl_first2m_deg | d25_cm | d50_cm | d75_cm | tortuosity | slenderness |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2648 | 1 | 12.18 | 4.72 | 5.93 | 5.93 | 2.50 | 64.25 | 9.61 | 6.72 | 2.84 | 1.03 | 49 |
| 662 | 1 | 6.06 | 1.03 | 2.94 | 5.79 | 4.64 | 44.83 | 5.95 | 4.20 | 1.89 | 1.00 | 95 |
| 612 | 1 | 6.15 | 0.32 | 2.74 | 5.60 | 3.48 | 43.12 | 5.74 | 1.71 | 0.97 | 1.01 | 91 |
| 282 | 1 | 5.76 | 0.99 | 3.19 | 5.33 | 3.62 | 43.48 | 5.69 | 4.80 | 4.42 | 1.01 | 93 |
| 198 | 1 | 6.31 | 1.35 | 1.10 | 5.25 | 2.06 | 46.73 | 6.00 | 5.95 | 2.98 | 1.00 | 83 |
| 2600 | 1 | 12.51 | 4.72 | 4.89 | 5.21 | 2.83 | 67.20 | 9.89 | 6.43 | 2.51 | 1.07 | 42 |
| 2301 | 2 | 5.45 | 1.02 | 0.94 | 4.62 | 2.82 | 28.97 | 5.45 | 1.18 | 1.12 | 1.00 | 85 |
| 1130 | 2 | 5.68 | 1.94 | 1.42 | 4.45 | 1.54 | 15.21 | 5.65 | 2.92 | 2.85 | 1.00 | 78 |
| 4949 | 3 | 5.29 | 1.16 | 1.76 | 4.36 | 2.71 | -7.12 | 5.26 | 4.09 | 2.55 | 1.00 | 82 |
| 2593 | 1 | 10.95 | 5.03 | 4.29 | 4.29 | 2.38 | 59.83 | 9.68 | 5.22 | 2.91 | 1.02 | 39 |

### Ten longest limbs (longest path to a living tip), age 40, seed 1007

| run | order | basal_cm | base_height_m | path_m | live_path_m | live_reach_m | incl_first2m_deg | d25_cm | d50_cm | d75_cm | tortuosity | slenderness |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 719 | 1 | 6.09 | 1.35 | 2.38 | 6.26 | 3.89 | 45.94 | 5.79 | 5.74 | 3.13 | 1.02 | 103 |
| 1328 | 1 | 16.17 | 4.55 | 5.95 | 6.05 | 3.87 | 62.50 | 12.49 | 10.12 | 3.48 | 1.04 | 37 |
| 1003 | 1 | 15.10 | 4.55 | 5.96 | 5.96 | 3.51 | 54.46 | 10.65 | 8.97 | 3.73 | 1.03 | 39 |
| 1010 | 1 | 16.24 | 4.55 | 5.77 | 5.77 | 3.74 | 63.83 | 9.73 | 5.23 | 3.51 | 1.19 | 36 |
| 6083 | 1 | 9.28 | 5.96 | 4.92 | 5.16 | 3.70 | 42.05 | 9.05 | 7.83 | 3.25 | 1.04 | 56 |
| 3857 | 2 | 6.78 | 5.15 | 4.76 | 5.09 | 2.03 | 62.67 | 6.48 | 5.28 | 3.32 | 1.04 | 75 |
| 1194 | 1 | 12.66 | 4.86 | 5.03 | 5.08 | 1.73 | 63.60 | 8.04 | 4.72 | 3.55 | 1.01 | 40 |
| 3721 | 2 | 8.21 | 4.96 | 5.00 | 5.02 | 2.17 | 71.87 | 7.62 | 5.43 | 3.38 | 1.03 | 61 |
| 1239 | 1 | 10.59 | 4.86 | 4.98 | 5.00 | 1.81 | 65.92 | 8.52 | 6.21 | 2.74 | 1.03 | 47 |
| 349 | 1 | 6.05 | 4.19 | 3.12 | 4.96 | 3.97 | 46.02 | 4.63 | 4.40 | 0.97 | 1.01 | 82 |

### Ten longest limbs (longest path to a living tip), age 40, seed 1012

| run | order | basal_cm | base_height_m | path_m | live_path_m | live_reach_m | incl_first2m_deg | d25_cm | d50_cm | d75_cm | tortuosity | slenderness |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 962 | 1 | 6.98 | 1.75 | 3.71 | 7.02 | 4.36 | 44.55 | 6.88 | 4.90 | 2.31 | 1.01 | 101 |
| 3534 | 1 | 14.21 | 4.68 | 5.96 | 6.19 | 3.99 | 57.86 | 13.37 | 7.51 | 4.04 | 1.07 | 44 |
| 3644 | 1 | 18.57 | 4.68 | 5.61 | 5.82 | 2.35 | 62.54 | 8.29 | 7.36 | 3.16 | 1.08 | 31 |
| 650 | 1 | 5.97 | 1.44 | 1.87 | 5.79 | 4.49 | 44.52 | 5.94 | 5.89 | 4.20 | 1.00 | 97 |
| 398 | 1 | 5.83 | 0.36 | 3.17 | 5.46 | 4.30 | 43.79 | 4.73 | 1.87 | 1.47 | 1.01 | 94 |
| 603 | 1 | 6.90 | 1.12 | 2.25 | 5.22 | 4.39 | 43.07 | 6.08 | 4.27 | 2.11 | 1.00 | 76 |
| 24687 | 2 | 7.68 | 5.62 | 4.77 | 4.77 | 1.99 | 72.41 | 6.70 | 5.40 | 2.45 | 1.04 | 62 |
| 3440 | 1 | 9.21 | 4.68 | 4.69 | 4.69 | 2.15 | 58.16 | 4.73 | 3.68 | 1.89 | 1.13 | 51 |
| 8873 | 2 | 6.64 | 5.25 | 4.63 | 4.63 | 2.79 | 65.66 | 5.38 | 3.59 | 1.80 | 1.03 | 70 |
| 8820 | 2 | 9.17 | 5.25 | 4.62 | 4.62 | 3.85 | 36.36 | 8.13 | 5.55 | 3.06 | 1.01 | 50 |

### Ten longest limbs (longest path to a living tip), age 80, seed 1001

| run | order | basal_cm | base_height_m | path_m | live_path_m | live_reach_m | incl_first2m_deg | d25_cm | d50_cm | d75_cm | tortuosity | slenderness |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 264 | 1 | 33.64 | 4.72 | 15.53 | 15.67 | 6.15 | 64.30 | 20.61 | 19.45 | 6.74 | 1.08 | 47 |
| 216 | 1 | 37.05 | 4.72 | 10.91 | 14.46 | 9.66 | 67.26 | 23.82 | 12.47 | 6.93 | 1.08 | 39 |
| 1076 | 2 | 18.19 | 5.83 | 13.07 | 13.27 | 9.27 | 45.76 | 14.27 | 11.56 | 7.98 | 1.02 | 73 |
| 2086 | 2 | 18.15 | 5.43 | 12.66 | 12.81 | 8.87 | 37.39 | 16.68 | 14.05 | 7.53 | 1.13 | 71 |
| 930 | 2 | 14.44 | 6.23 | 12.49 | 12.49 | 5.43 | 54.27 | 12.01 | 8.90 | 5.20 | 1.09 | 87 |
| 2207 | 2 | 14.45 | 7.39 | 9.16 | 12.48 | 8.30 | 49.01 | 11.62 | 8.42 | 4.19 | 1.05 | 86 |
| 432 | 1 | 15.90 | 6.03 | 12.15 | 12.15 | 6.02 | 51.71 | 13.63 | 9.94 | 5.68 | 1.07 | 76 |
| 1416 | 1 | 12.73 | 7.28 | 10.19 | 11.91 | 6.66 | 53.01 | 11.40 | 8.35 | 4.00 | 1.04 | 94 |
| 535 | 1 | 15.69 | 7.08 | 11.71 | 11.71 | 6.75 | 51.57 | 13.83 | 11.43 | 7.01 | 1.06 | 75 |
| 26589 | 2 | 15.49 | 7.09 | 11.21 | 11.59 | 1.47 | 47.05 | 13.05 | 10.72 | 6.16 | 1.03 | 75 |

### Ten longest limbs (longest path to a living tip), age 80, seed 1007

| run | order | basal_cm | base_height_m | path_m | live_path_m | live_reach_m | incl_first2m_deg | d25_cm | d50_cm | d75_cm | tortuosity | slenderness |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 491 | 1 | 53.50 | 4.55 | 15.71 | 20.05 | 13.87 | 62.55 | 43.62 | 12.03 | 7.22 | 1.04 | 37 |
| 200 | 1 | 41.50 | 4.55 | 13.60 | 19.29 | 10.43 | 64.00 | 20.84 | 13.61 | 3.41 | 1.11 | 46 |
| 888 | 2 | 21.76 | 4.96 | 15.33 | 18.83 | 10.25 | 71.93 | 19.39 | 17.20 | 6.86 | 1.06 | 87 |
| 193 | 1 | 42.53 | 4.55 | 14.92 | 18.20 | 10.21 | 54.55 | 33.44 | 13.55 | 3.27 | 1.07 | 43 |
| 1689 | 2 | 18.10 | 6.66 | 13.36 | 17.59 | 5.43 | 34.02 | 15.48 | 10.76 | 5.70 | 1.03 | 97 |
| 1805 | 1 | 26.26 | 5.96 | 13.85 | 15.85 | 3.70 | 42.21 | 21.81 | 10.53 | 5.71 | 1.06 | 60 |
| 5788 | 2 | 30.06 | 7.74 | 12.16 | 15.65 | 11.54 | 50.28 | 22.16 | 14.36 | 7.03 | 1.18 | 52 |
| 357 | 1 | 27.65 | 4.86 | 11.30 | 15.47 | 6.81 | 63.77 | 19.07 | 8.44 | 4.68 | 1.16 | 56 |
| 5691 | 2 | 11.34 | 7.13 | 12.56 | 15.26 | 12.71 | 35.91 | 9.86 | 8.66 | 4.92 | 1.09 | 135 |
| 822 | 2 | 19.26 | 5.77 | 13.35 | 15.10 | 9.59 | 58.10 | 17.78 | 13.16 | 5.94 | 1.03 | 78 |

### Ten longest limbs (longest path to a living tip), age 80, seed 1012

| run | order | basal_cm | base_height_m | path_m | live_path_m | live_reach_m | incl_first2m_deg | d25_cm | d50_cm | d75_cm | tortuosity | slenderness |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 634 | 1 | 48.48 | 4.68 | 15.53 | 18.42 | 11.14 | 58.07 | 38.88 | 18.12 | 7.09 | 1.14 | 38 |
| 744 | 1 | 47.40 | 4.68 | 13.32 | 16.74 | 10.07 | 62.70 | 22.21 | 10.65 | 7.80 | 1.29 | 35 |
| 4317 | 2 | 22.12 | 5.62 | 13.55 | 15.69 | 9.82 | 73.59 | 20.45 | 17.36 | 8.78 | 1.08 | 71 |
| 1876 | 2 | 19.47 | 5.25 | 13.27 | 14.64 | 11.22 | 36.07 | 16.60 | 11.59 | 6.30 | 1.04 | 75 |
| 1370 | 2 | 16.69 | 6.43 | 13.13 | 13.69 | 5.38 | 63.85 | 14.76 | 13.55 | 7.08 | 1.03 | 82 |
| 21105 | 2 | 28.93 | 8.44 | 11.62 | 13.64 | 9.73 | 44.99 | 25.15 | 18.74 | 4.24 | 1.02 | 47 |
| 1594 | 2 | 14.52 | 6.43 | 11.20 | 12.80 | 6.91 | 32.06 | 11.96 | 10.23 | 4.14 | 1.07 | 88 |
| 4177 | 2 | 17.33 | 5.81 | 12.56 | 12.56 | 3.04 | 59.50 | 14.83 | 11.35 | 7.14 | 1.17 | 72 |
| 4328 | 2 | 14.84 | 5.81 | 12.32 | 12.32 | 0.85 | 51.68 | 13.15 | 11.37 | 5.64 | 1.15 | 83 |
| 26957 | 2 | 14.76 | 7.21 | 11.48 | 11.48 | 5.65 | 64.07 | 13.72 | 11.22 | 7.60 | 1.05 | 78 |

### Ten longest limbs (longest path to a living tip), age 120, seed 1001

| run | order | basal_cm | base_height_m | path_m | live_path_m | live_reach_m | incl_first2m_deg | d25_cm | d50_cm | d75_cm | tortuosity | slenderness |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 168 | 1 | 50.87 | 4.72 | 24.65 | 26.75 | 10.73 | 64.30 | 40.98 | 32.61 | 5.25 | 1.10 | 53 |
| 120 | 1 | 52.97 | 4.72 | 16.61 | 24.83 | 13.79 | 67.29 | 36.36 | 20.25 | 3.46 | 1.09 | 47 |
| 779 | 2 | 22.46 | 5.83 | 22.19 | 23.63 | 13.35 | 45.46 | 18.35 | 14.47 | 8.02 | 1.28 | 105 |
| 1494 | 2 | 19.86 | 5.43 | 17.65 | 22.61 | 7.25 | 37.59 | 17.75 | 12.75 | 5.10 | 1.36 | 114 |
| 693 | 2 | 19.23 | 6.23 | 21.65 | 21.65 | 11.12 | 54.14 | 16.03 | 13.64 | 8.55 | 1.21 | 113 |
| 7735 | 2 | 18.96 | 6.92 | 20.27 | 21.13 | 14.53 | 49.82 | 15.97 | 12.56 | 7.59 | 1.18 | 111 |
| 113 | 1 | 45.70 | 5.03 | 15.03 | 18.91 | 10.70 | 59.90 | 29.87 | 17.69 | 6.82 | 1.10 | 41 |
| 1100 | 1 | 17.41 | 7.68 | 17.20 | 18.51 | 12.06 | 51.03 | 14.79 | 12.20 | 6.43 | 1.31 | 106 |
| 278 | 1 | 18.44 | 6.03 | 18.48 | 18.48 | 4.10 | 51.68 | 15.33 | 10.47 | 6.93 | 1.28 | 100 |
| 381 | 1 | 18.50 | 7.08 | 17.48 | 17.48 | 6.84 | 51.55 | 15.83 | 12.98 | 4.95 | 1.27 | 94 |

### Ten longest limbs (longest path to a living tip), age 120, seed 1007

| run | order | basal_cm | base_height_m | path_m | live_path_m | live_reach_m | incl_first2m_deg | d25_cm | d50_cm | d75_cm | tortuosity | slenderness |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 456 | 1 | 86.39 | 4.55 | 24.70 | 36.11 | 5.31 | 62.58 | 29.57 | 15.45 | 7.04 | 1.09 | 42 |
| 3900 | 2 | 12.77 | 7.13 | 22.38 | 32.82 | 4.41 | 35.30 | 10.93 | 7.26 | 4.52 | 1.21 | 257 |
| 165 | 1 | 55.68 | 4.55 | 20.94 | 31.83 | 16.62 | 63.99 | 36.37 | 16.59 | 6.75 | 1.19 | 57 |
| 773 | 2 | 25.12 | 4.96 | 24.14 | 31.37 | 16.48 | 71.81 | 21.99 | 14.78 | 5.94 | 1.45 | 125 |
| 1481 | 1 | 34.82 | 5.96 | 16.58 | 27.69 | 12.38 | 42.34 | 22.98 | 17.15 | 8.40 | 1.06 | 80 |
| 322 | 1 | 36.99 | 4.86 | 8.85 | 27.23 | 9.10 | 63.80 | 27.36 | 18.63 | 17.11 | 1.10 | 74 |
| 158 | 1 | 57.57 | 4.55 | 20.38 | 27.00 | 18.84 | 54.53 | 40.94 | 22.00 | 7.00 | 1.09 | 47 |
| 13325 | 2 | 56.91 | 8.47 | 10.98 | 26.82 | 13.36 | 45.09 | 11.03 | 6.94 | 3.35 | 1.09 | 47 |
| 21525 | 3 | 5.01 | 10.63 | 2.65 | 26.27 | 1.83 | -20.27 | 4.98 | 2.00 | 1.95 | 1.00 | 524 |
| 3994 | 2 | 45.14 | 7.75 | 19.57 | 25.92 | 9.54 | 50.29 | 30.25 | 15.89 | 6.29 | 1.25 | 57 |

### Ten longest limbs (longest path to a living tip), age 120, seed 1012

| run | order | basal_cm | base_height_m | path_m | live_path_m | live_reach_m | incl_first2m_deg | d25_cm | d50_cm | d75_cm | tortuosity | slenderness |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 206 | 1 | 81.81 | 4.68 | 23.65 | 30.26 | 13.24 | 58.07 | 38.92 | 25.01 | 7.41 | 1.11 | 37 |
| 316 | 1 | 63.09 | 4.68 | 21.05 | 26.98 | 14.37 | 62.77 | 37.76 | 21.97 | 11.50 | 1.21 | 43 |
| 2470 | 2 | 25.12 | 5.62 | 23.16 | 25.92 | 13.94 | 73.60 | 21.50 | 15.20 | 9.61 | 1.23 | 103 |
| 7135 | 2 | 58.60 | 8.30 | 19.17 | 25.73 | 12.01 | 42.96 | 48.73 | 24.30 | 7.31 | 1.10 | 44 |
| 1090 | 2 | 23.79 | 5.25 | 22.39 | 25.08 | 7.29 | 35.91 | 20.19 | 14.74 | 8.72 | 1.49 | 105 |
| 708 | 2 | 20.43 | 6.43 | 22.87 | 24.52 | 11.20 | 63.81 | 18.43 | 13.19 | 5.98 | 1.20 | 120 |
| 1782 | 2 | 21.15 | 7.62 | 21.05 | 22.76 | 2.67 | 70.35 | 17.80 | 15.30 | 11.54 | 1.20 | 108 |
| 8746 | 2 | 20.01 | 7.04 | 19.51 | 22.17 | 10.38 | 64.93 | 18.07 | 14.98 | 7.73 | 1.33 | 111 |
| 22155 | 3 | 19.70 | 11.11 | 17.41 | 22.00 | 10.82 | 70.55 | 17.76 | 13.55 | 7.04 | 1.20 | 112 |
| 2481 | 2 | 17.37 | 5.81 | 19.73 | 21.86 | 10.89 | 51.78 | 14.99 | 10.60 | 7.68 | 1.22 | 126 |

### Ten longest limbs (longest path to a living tip), age 200, seed 1001

| run | order | basal_cm | base_height_m | path_m | live_path_m | live_reach_m | incl_first2m_deg | d25_cm | d50_cm | d75_cm | tortuosity | slenderness |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 120 | 1 | 86.56 | 4.72 | 16.20 | 41.19 | 11.59 | 67.29 | 72.83 | 58.18 | 10.96 | 1.09 | 48 |
| 168 | 1 | 66.94 | 4.72 | 27.93 | 40.91 | 12.25 | 64.33 | 57.07 | 46.11 | 16.67 | 1.10 | 61 |
| 597 | 2 | 23.95 | 6.23 | 39.56 | 39.56 | 11.13 | 53.83 | 20.11 | 15.53 | 9.41 | 1.48 | 165 |
| 653 | 2 | 24.78 | 5.83 | 37.67 | 37.67 | 13.04 | 45.41 | 19.24 | 12.80 | 7.30 | 1.45 | 152 |
| 3329 | 2 | 23.02 | 6.92 | 36.98 | 36.98 | 7.36 | 49.71 | 18.58 | 13.03 | 9.07 | 1.33 | 161 |
| 269 | 1 | 21.71 | 6.03 | 32.19 | 32.19 | 2.69 | 51.67 | 16.78 | 11.83 | 7.86 | 1.74 | 148 |
| 8336 | 2 | 19.17 | 9.62 | 32.03 | 32.03 | 10.19 | 61.19 | 16.13 | 11.46 | 6.47 | 1.45 | 167 |
| 113 | 1 | 68.69 | 5.03 | 23.57 | 31.86 | 15.95 | 59.81 | 54.18 | 32.77 | 9.85 | 1.24 | 46 |
| 4862 | 1 | 18.56 | 11.61 | 31.39 | 31.39 | 10.55 | 47.61 | 15.79 | 10.81 | 6.50 | 1.46 | 169 |
| 8720 | 2 | 19.13 | 9.62 | 31.09 | 31.09 | 12.30 | 42.48 | 16.19 | 12.25 | 9.49 | 1.59 | 163 |

### Ten longest limbs (longest path to a living tip), age 200, seed 1007

| run | order | basal_cm | base_height_m | path_m | live_path_m | live_reach_m | incl_first2m_deg | d25_cm | d50_cm | d75_cm | tortuosity | slenderness |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 408 | 1 | 116.61 | 4.55 | 33.88 | 49.53 | 24.04 | 62.60 | 36.59 | 27.11 | 22.14 | 1.16 | 42 |
| 110 | 1 | 78.11 | 4.55 | 20.38 | 47.56 | 31.67 | 54.52 | 62.64 | 44.12 | 11.90 | 1.08 | 61 |
| 7405 | 2 | 78.56 | 8.47 | 10.16 | 44.03 | 22.78 | 45.18 | 25.23 | 22.30 | 11.95 | 1.09 | 56 |
| 2739 | 2 | 61.87 | 7.75 | 27.16 | 43.29 | 23.63 | 50.28 | 48.32 | 25.47 | 14.24 | 1.20 | 70 |
| 7763 | 1 | 81.38 | 7.85 | 36.17 | 42.74 | 18.73 | 57.34 | 38.40 | 26.88 | 13.79 | 1.17 | 53 |
| 10399 | 3 | 70.62 | 9.91 | 13.69 | 41.98 | 21.35 | 59.11 | 68.28 | 36.79 | 35.97 | 1.03 | 59 |
| 1235 | 1 | 42.44 | 5.96 | 16.57 | 41.66 | 11.80 | 42.32 | 31.75 | 24.48 | 12.02 | 1.06 | 98 |
| 12083 | 2 | 21.34 | 10.06 | 37.45 | 40.19 | 28.41 | 41.22 | 19.18 | 15.61 | 8.99 | 1.47 | 188 |
| 8230 | 2 | 22.06 | 7.67 | 35.00 | 39.16 | 13.11 | 46.09 | 19.19 | 13.78 | 9.96 | 1.68 | 178 |
| 11026 | 2 | 59.61 | 11.03 | 25.92 | 39.06 | 17.59 | 71.78 | 42.44 | 40.47 | 17.99 | 1.13 | 66 |

### Ten longest limbs (longest path to a living tip), age 200, seed 1012

| run | order | basal_cm | base_height_m | path_m | live_path_m | live_reach_m | incl_first2m_deg | d25_cm | d50_cm | d75_cm | tortuosity | slenderness |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 206 | 1 | 126.80 | 4.68 | 38.86 | 49.80 | 4.23 | 58.11 | 57.68 | 24.53 | 10.12 | 1.11 | 39 |
| 4755 | 2 | 94.04 | 8.44 | 14.77 | 45.03 | 3.45 | 45.16 | 89.12 | 59.26 | 36.44 | 1.03 | 48 |
| 316 | 1 | 97.80 | 4.68 | 20.49 | 43.98 | 10.82 | 62.94 | 81.15 | 69.06 | 58.75 | 1.21 | 45 |
| 1481 | 2 | 24.69 | 7.62 | 40.57 | 40.57 | 3.35 | 70.37 | 20.14 | 14.07 | 8.44 | 1.46 | 164 |
| 924 | 2 | 28.43 | 5.25 | 37.78 | 38.65 | 13.34 | 35.79 | 22.09 | 17.57 | 9.87 | 1.92 | 136 |
| 10183 | 3 | 55.85 | 13.19 | 11.71 | 38.51 | 6.61 | 30.71 | 53.37 | 42.31 | 31.28 | 1.09 | 69 |
| 8241 | 3 | 21.13 | 13.05 | 34.61 | 34.73 | 11.19 | 38.75 | 17.87 | 13.44 | 9.23 | 1.57 | 164 |
| 112 | 1 | 77.24 | 4.68 | 26.72 | 33.45 | 17.79 | 58.42 | 66.79 | 49.12 | 9.90 | 1.54 | 43 |
| 7439 | 2 | 20.46 | 9.47 | 29.06 | 33.04 | 5.64 | 31.52 | 17.16 | 12.89 | 9.53 | 1.50 | 162 |
| 8206 | 3 | 20.30 | 11.56 | 32.61 | 32.95 | 18.81 | 33.24 | 17.17 | 12.38 | 9.89 | 1.80 | 162 |

### Ten longest limbs (longest path to a living tip), age 300, seed 1001

| run | order | basal_cm | base_height_m | path_m | live_path_m | live_reach_m | incl_first2m_deg | d25_cm | d50_cm | d75_cm | tortuosity | slenderness |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 168 | 1 | 69.27 | 4.72 | 9.87 | 53.89 | 15.93 | 64.41 | 64.19 | 58.58 | 58.40 | 1.04 | 78 |
| 120 | 1 | 104.14 | 4.72 | 16.19 | 53.53 | 4.11 | 67.31 | 90.83 | 73.36 | 17.41 | 1.09 | 51 |
| 259 | 1 | 23.72 | 6.03 | 50.61 | 50.61 | 1.10 | 51.57 | 16.60 | 12.06 | 7.11 | 1.71 | 213 |
| 5016 | 2 | 22.70 | 9.62 | 31.84 | 48.20 | 3.32 | 42.46 | 20.28 | 17.06 | 15.25 | 1.65 | 212 |
| 1063 | 2 | 26.62 | 5.43 | 47.28 | 47.28 | 12.51 | 36.93 | 19.37 | 16.71 | 10.14 | 2.03 | 178 |
| 333 | 1 | 19.54 | 6.33 | 46.58 | 46.58 | 3.77 | 64.14 | 14.52 | 10.86 | 6.50 | 1.60 | 238 |
| 362 | 1 | 24.12 | 7.08 | 45.20 | 45.20 | 7.30 | 51.64 | 17.20 | 13.26 | 8.02 | 1.94 | 187 |
| 113 | 1 | 101.39 | 5.03 | 24.08 | 44.66 | 20.94 | 59.77 | 89.20 | 69.21 | 20.34 | 1.23 | 44 |
| 3717 | 2 | 25.91 | 13.34 | 44.02 | 44.02 | 14.46 | 32.11 | 20.43 | 16.09 | 10.14 | 2.29 | 170 |
| 671 | 1 | 23.41 | 7.69 | 42.31 | 42.31 | 6.80 | 51.04 | 17.89 | 13.64 | 8.82 | 2.15 | 181 |

### Ten longest limbs (longest path to a living tip), age 300, seed 1007

| run | order | basal_cm | base_height_m | path_m | live_path_m | live_reach_m | incl_first2m_deg | d25_cm | d50_cm | d75_cm | tortuosity | slenderness |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 408 | 1 | 124.35 | 4.55 | 8.39 | 60.34 | 22.49 | 62.65 | 122.43 | 116.73 | 44.44 | 1.05 | 49 |
| 117 | 1 | 120.99 | 4.55 | 23.05 | 57.07 | 28.86 | 64.09 | 109.51 | 54.17 | 42.42 | 1.17 | 47 |
| 1985 | 2 | 66.92 | 7.75 | 23.49 | 55.94 | 20.94 | 50.61 | 57.44 | 37.57 | 31.74 | 1.22 | 84 |
| 274 | 1 | 92.57 | 4.86 | 8.85 | 55.13 | 23.32 | 63.95 | 84.11 | 78.74 | 78.04 | 1.10 | 60 |
| 5038 | 1 | 84.72 | 7.85 | 22.93 | 54.22 | 19.37 | 57.46 | 54.26 | 39.27 | 29.81 | 1.09 | 64 |
| 6799 | 2 | 59.63 | 11.03 | 16.38 | 50.54 | 18.65 | 71.65 | 50.62 | 42.39 | 41.43 | 1.17 | 85 |
| 110 | 1 | 82.16 | 4.55 | 20.38 | 50.00 | 8.42 | 54.67 | 65.11 | 45.75 | 16.90 | 1.09 | 61 |
| 1067 | 1 | 46.42 | 5.96 | 6.95 | 49.98 | 17.98 | 42.36 | 46.29 | 40.98 | 31.09 | 1.05 | 108 |
| 1384 | 2 | 83.66 | 7.96 | 24.90 | 49.95 | 20.66 | 61.41 | 76.02 | 48.85 | 17.64 | 1.25 | 60 |
| 1201 | 2 | 22.85 | 4.76 | 49.76 | 49.76 | 8.47 | 32.92 | 18.61 | 14.79 | 9.34 | 1.94 | 218 |

### Ten longest limbs (longest path to a living tip), age 300, seed 1012

| run | order | basal_cm | base_height_m | path_m | live_path_m | live_reach_m | incl_first2m_deg | d25_cm | d50_cm | d75_cm | tortuosity | slenderness |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 206 | 1 | 146.16 | 4.68 | 20.22 | 73.88 | 20.12 | 58.17 | 93.81 | 81.99 | 51.77 | 1.11 | 51 |
| 3166 | 2 | 98.36 | 7.96 | 15.45 | 69.79 | 18.60 | 43.42 | 96.09 | 66.24 | 41.99 | 1.04 | 71 |
| 9287 | 3 | 48.89 | 15.27 | 13.33 | 58.90 | 16.79 | 50.64 | 43.05 | 42.21 | 19.35 | 1.45 | 120 |
| 316 | 1 | 104.14 | 4.68 | 15.44 | 57.45 | 15.11 | 62.88 | 87.57 | 77.61 | 69.19 | 1.27 | 55 |
| 11314 | 4 | 17.33 | 16.47 | 16.41 | 57.30 | 16.28 | 57.82 | 16.60 | 15.26 | 13.36 | 1.10 | 331 |
| 112 | 1 | 126.40 | 4.68 | 28.52 | 54.50 | 24.33 | 59.13 | 117.31 | 102.61 | 41.01 | 1.56 | 43 |
| 875 | 2 | 24.61 | 5.25 | 48.74 | 53.12 | 17.89 | 63.63 | 21.09 | 18.85 | 12.34 | 1.94 | 216 |
| 673 | 2 | 24.20 | 6.43 | 41.54 | 50.71 | 6.82 | 31.92 | 19.59 | 16.67 | 11.97 | 2.05 | 210 |
| 6740 | 2 | 22.31 | 11.85 | 38.97 | 47.46 | 12.00 | 47.89 | 20.00 | 18.30 | 12.95 | 1.60 | 213 |
| 6384 | 2 | 19.56 | 9.45 | 37.95 | 46.11 | 11.75 | 23.15 | 17.08 | 15.76 | 12.10 | 1.88 | 236 |

### Grower: the ten longest order-1 limbs, age 300, seed 1007

| rank | run | axis | place | pa | origin | leaf_beyond_living_m2 | leaf_beyond_all_m2 | section_m2 | sapwood_m2 | pipe_radius_m | drawn_basal_cm | sapwood/section |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 408 | 6 | 0 | 6 | Lateral | 82.1394 | 106.9232 | 1.214487 | 0.030386 | 0.62176 | 124.35 | 0.025 |
| 1 | 117 | 3 | 0 | 6 | Lateral | 346.6527 | 435.9878 | 1.149783 | 0.121748 | 0.60497 | 120.99 | 0.106 |
| 2 | 274 | 4 | 0 | 6 | Lateral | 147.4780 | 192.4063 | 0.672980 | 0.053568 | 0.46283 | 92.57 | 0.080 |
| 3 | 5038 | 116 | 0 | 6 | Lateral | 15.2810 | 20.2002 | 0.563743 | 0.005609 | 0.42361 | 84.72 | 0.010 |
| 4 | 110 | 2 | 0 | 6 | Lateral | 35.8555 | 45.6003 | 0.530127 | 0.012734 | 0.41079 | 82.16 | 0.024 |
| 5 | 1067 | 23 | 0 | 6 | Lateral | 13.4310 | 17.6211 | 0.169207 | 0.004921 | 0.23208 | 46.42 | 0.029 |
| 6 | 319 | 5 | 0 | 6 | Lateral | 29.0120 | 37.5271 | 0.271755 | 0.010539 | 0.29411 | 58.82 | 0.039 |
| 7 | 6690 | 159 | 0 | 7 | Lateral | 6.5165 | 8.7411 | 0.021964 | 0.002479 | 0.08361 | 16.72 | 0.113 |
| 8 | 3097 | 79 | 0 | 7 | Lateral | 6.6013 | 8.6621 | 0.020765 | 0.002357 | 0.08130 | 16.26 | 0.114 |
| 9 | 24072 | 702 | 0 | 6 | Lateral | 7.9159 | 10.2748 | 0.166121 | 0.003219 | 0.22995 | 45.99 | 0.019 |
