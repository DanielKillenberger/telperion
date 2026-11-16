# Stage 2 results: the top-down tree as numbers, 16 Nov 2026

Builder's run of STAGES.md stage 2 against DESIGN.md (laws T1-T4, L1-L5, readings of section 8a). Opus built it; nothing was tuned. `pine-measured.md` was not opened. P3 is not part of this run.

Files: `topdown.py` (laws, `python3 topdown.py run`, `python3 topdown.py table X.traits`), `checks.py` (P2 report, P5a, P5b, P4), `oak.traits`, `spruce.traits`, `madeup.traits`, `oak.ranges`, `spruce.ranges` (DESIGN.md section 4's measured ranges, read by file name, no species in code), `oak.tsv`, `spruce.tsv`, `madeup.tsv` (tree numbers per year). Seed 1; with vigour and weight spread 0 the seed changes nothing.

## Age tables as printed

Trunk is the diameter at the base (T3's section); the measured trunks are at 1.3 m. Limb columns are the largest living limb by diameter. Brackets are DESIGN.md section 4's ranges.

```
== oak
 age         height m         trunk cm        crown r m   leaf m2         LAI limb d cm limb l m living dead
  40   12.8 [8.8-15.6]   12.0   [28-40]   1.35                20.1 3.50 [2.5-7.7]       6.1     2.85     19    0
  80   20.9 [16.9-23.8]   23.5   [56-79]   1.87   [7.1-8]      38.3 3.50 [2.5-7.7]       9.9     3.92     31    0
 120   26.0 [21.8-28.1]   33.3             2.21                53.6 3.50 [2.5-7.7]      12.7     4.62     39    0
 200   31.3 [25.9-34.2]   50.2             2.70                79.9 3.50 [2.5-7.7]      17.0     5.63     46    0
 300   33.7             66.5 [156-192]   3.10    [15.7]     105.6 3.50 [2.5-7.7]      21.0     6.47     50    0

== spruce
 age         height m         trunk cm        crown r m   leaf m2         LAI limb d cm limb l m living dead
  40   13.5 [9.3-16.6]   15.7             2.12                99.1 7.01  [6.8]       4.4     2.15     80    0
  80   23.9 [21.2-29.7]   30.2             2.85     [2.9]     178.6 7.01  [6.8]       6.8     2.87    143    0
 120   32.1 [28.2-35.9]   43.9             3.35               247.5 7.01  [6.8]       8.7     3.37    192    0
 200   43.5             69.6             4.09               368.9 7.01  [6.8]      11.7     4.11    260    0
 300   51.6            100.1             4.78               503.8 7.01  [6.8]      14.8     4.80    309    0

== madeup
 age         height m         trunk cm        crown r m   leaf m2         LAI limb d cm limb l m living dead
  40   29.7            138.3            10.54              2728.8 7.82             48.2    11.26     59    0
  80   49.6            268.2            14.46              5142.5 7.82             76.9    15.37     99    0
 120   62.9            377.8            17.11              7195.9 7.82             98.5    18.14    125    0
 200   77.8            564.4            20.89             10724.4 7.82            132.6    22.11    155    0
 300   85.5            743.5            24.00             14161.2 7.82            163.2    25.40    171    0
```

## Pass bars

**P1, closure: pass, with the OPEN list below.** Every limb's diameter and length come out of the laws at every year of all three trees, finite. Constants in the code: g; 0.79 and the golden angle, both stated in DESIGN.md; every other number is a trait in the `.traits` files. Constants that are not in DESIGN.md section 6's list: the oak's c inside its stated range (OPEN 1), the rings-by-age steps (pinned by section 8a.8 from SURVEY.md), the dead-wood persistence (OPEN 3; it touches only the dead count, never a diameter or length), and the two spreads, 0 here (section 8a.2 and 8a.4 call them further estimates).

**P2, range (first round, no corrections made):**

| Tree | Quantity | Age | Value | Range | Verdict |
|---|---|---|---|---|---|
| oak | height | 40 / 80 / 120 / 200 | 12.83 / 20.93 / 26.04 / 31.31 | Jüttner III to I | pass at all four |
| oak | trunk | 40 | 11.97 cm | 28-40 | fail, 57.3% below 28 |
| oak | trunk | 80 | 23.46 cm | 56-79 | fail, 58.1% below 56 |
| oak | trunk | 300 | 66.53 cm | 156-192 | fail, 57.3% below 156 |
| oak | crown radius | 80 | 1.87 m | 7.1-8.0 | fail, 73.7% below 7.1 |
| oak | crown radius | 300 | 3.10 m | 15.7 | fail, 80.3% below |
| spruce | height | 40 / 80 / 120 | 13.45 / 23.94 / 32.11 | Wiedemann III to I | pass at all three |
| spruce | crown radius | 80 | 2.85 m | 2.9 | miss, 1.8% |

Section 4 holds no spruce trunk range and no range past 120 (spruce) or 200 (oak height). The oak fails P2 on trunk and crown, by more than 30%, at every age that has a range. The trunk is a base diameter, so against a 1.3 m measure it is if anything high; the fail is not from that.

**P4, by degree: pass on every listed direction; finite everywhere.** All outputs of the oak finite at every year for every trait times 0.7 and 1.3; the made-up tree finite at every year. Directions held at 40, 120 and 300 (s0 at 40): taller H_max taller; more σ thicker trunk; higher c less leaf and thinner trunk; stiffer wood longer largest limb; denser wood shorter largest limb; faster leader taller at 40, and H(t = 10⁶) = 34.8 = H_max at s0 × 1.3. 0 direction failures. Relative change at 120:

```
           trait    x          height  trunk_diameter    crown_radius            leaf
           h_max  0.7          -0.195          +0.040          +0.045          +0.092
           h_max  1.3          +0.136          -0.011          -0.014          -0.027
              s0  0.7          -0.172          +0.114          +0.141          +0.301
              s0  1.3          +0.114          -0.161          -0.165          -0.303
           sigma  0.7          +0.000          -0.394          -0.283          -0.485
           sigma  1.3          +0.000          +0.456          +0.285          +0.650
      sigma_tall  0.7          +0.000          -0.001          +0.002          +0.005
      sigma_tall  1.3          +0.000          +0.001          -0.002          -0.005
      sigma_from  0.7          +0.000          -0.002          +0.005          +0.011
      sigma_from  1.3          +0.000          +0.001          -0.003          -0.005
        sigma_to  0.7          +0.000          -0.001          +0.004          +0.008
        sigma_to  1.3          +0.000          +0.001          -0.002          -0.003
    rings_by_age  0.7          +0.000          +0.668          +0.407          +0.980
    rings_by_age  1.3          +0.000          -0.309          -0.218          -0.388
          wood_e  0.7          +0.000          -0.275          -0.283          -0.485
          wood_e  1.3          +0.000          +0.277          +0.285          +0.650
        wood_rho  0.7          +0.000          +0.396          +0.407          +0.980
        wood_rho  1.3          +0.000          -0.212          -0.218          -0.388
               k  0.7          +0.000          +0.668          +0.407          +1.828
               k  1.3          +0.000          -0.309          -0.218          -0.529
               c  0.7          +0.000          +0.303          +0.193          +0.714
               c  1.3          +0.000          -0.205          -0.141          -0.373
     limbs_per_m  0.7          +0.000          +0.169          +0.201          +0.443
     limbs_per_m  1.3          +0.000          -0.207          -0.214          -0.382
      limb_angle  0.7          +0.000          -0.580          -0.595          -0.836
      limb_angle  1.3          +0.000          +0.937          +0.965          +2.860
  buckling_share  0.7          +0.000          -0.601          -0.616          -0.853
  buckling_share  1.3          +0.000          +1.110          +1.143          +3.592
       fork_rate  0.7          +0.000          +0.000          +0.000          +0.000
       fork_rate  1.3          +0.000          +0.000          +0.000          +0.000
dead_persistence  0.7          +0.000          +0.000          +0.000          +0.000
dead_persistence  1.3          +0.000          +0.000          +0.000          +0.000
   vigour_spread  0.7          +0.000          +0.000          +0.000          +0.000
   vigour_spread  1.3          +0.000          +0.000          +0.000          +0.000
   weight_spread  0.7          +0.000          +0.000          +0.000          +0.000
   weight_spread  1.3          +0.000          +0.000          +0.000          +0.000
```

(The spreads are 0, so scaling them does nothing; fork_rate is read by no law.)

**P5a: pass.** For oak, spruce and made-up, the history computed to year y equals the history computed to 300 cut back to y, every tree and limb number, exact float equality, for every y in 1..300. 93 s for the three trees.

**P5b: pass.** `limb_alone(traits, seed, address, year)` goes through `grow`, the same public entry, and returns the limb's row; checked on limb 0 and the newest limb at every year, and every limb at 40, 120 and 300: 698 (oak), 1,175 (spruce) and 948 (made-up) limb-years, all exactly equal. 4 min 48 s, because each limb-year is a whole tree. What "alone" had to compute: the whole tree to that year, every limb included. A limb's leaf is its share of the tree's leaf by everyone's weight (L2), the tree's leaf is set by the largest reach of any limb last year (T2, 8a.1), and a limb's death is decided by every limb above it (L5). Nothing smaller than the whole tree determines one limb.

## OPEN: choices the documents did not settle

1. **The oak's c** (`oak.traits`). DESIGN.md gives 0.09 to 0.29 and no value. Taken as exp(−3.5 k) = 0.1738, the LAI 3.5 DESIGN.md's T3 arithmetic used.
2. **fork_rate** (`oak.traits`, `madeup.traits`). No pinned law reads it; section 8a.5 folds forks into limbs per metre. Carried as a trait, unused.
3. **Dead-wood persistence** (`*.traits`). Not in section 3. Taken from SURVEY.md section 1's `shedding` row: oak limb 5, spruce branch 3 years. Counted while year − death year < persistence (`dead_present`). Touches only the dead count.
4. **Made-up tree's unnamed traits** (`madeup.traits`): σ and its change with height, rings by age, dead persistence and buckling share taken from the oak (k is the site's 0.5).
5. **Rings by age** (`rings`): the age is the tree's year for trunk and limbs alike; each step's lower age is inclusive (200 gives 25.9).
6. **T1 discrete or closed form** (`height`): the closed form is used; the yearly shoot is H(t) − H(t−1).
7. **Limb birth** (`new_limb`): the running sum read as floor(limbs per m × H); the birth height is where the sum passes the whole number, (n+1)/limbs per m.
8. **A year with no living limb** (`crown_radius`): R is that year's leader shoot, as for year 1 (the oak has no limb until year 2).
9. **Leaf with no limb to carry it** (`grow`): its sapwood counts at σ(0) on the trunk.
10. **Death** (`kill_overtopped`): judged on all limbs at once on end-of-year reaches.
11. **Shape of a spread** (`draw`): uniform in [−1, 1); every spread is 0 here, so it does not act.

## What behaved badly

- **The crown stays small, it does not run away.** The oak's crown radius is 1.87 m at 80 and 3.10 m at 300 against 7.1 to 8.0 and 15.7; it grows about 0.4 m a century late in life. The smallest example is the oak's first three years: R is 0.398 m in year 1 (the shoot), 0.393 m in year 2 (the shoot, no limb at end of year 1), and 0.342 m in year 3, the reach of the one limb born in year 2 (d 0.77 cm, ℓ 0.71 m, × sin 0.5). From then on the crown is the reach of the lowest limb, which carries only its reach² share of a leaf set by its own reach: at 80 the largest limb holds 4.77 of 38.3 m² (12%), d 9.9 cm (DESIGN.md's paper arithmetic took 25 cm), ℓ 3.92 m, reach 1.87 m. Trunk and leaf follow the crown, so the oak's trunk is about 42% of the low edge of its range at 40, 80 and 300.
- **No limb ever dies** in any of the three trees. Under 8a.6 a limb dies only if a limb born above it reaches further; with one angle for all limbs and older limbs always thicker, none is overtaken. Dead count 0 at every year; living limbs = limbs born. The crown ratio is whatever the first limb's height makes it (oak: first limb at 0.67 m).
- **A taller or faster tree gets a thinner trunk and smaller crown.** H_max × 1.3 gives −1.1% trunk and −2.7% leaf at 120; s0 × 1.3 gives −16% trunk, −30% leaf; limbs per metre × 1.3 gives −21% trunk. More limbs share the leaf, so the largest limb, which sets R, gets less. Not a listed P4 direction; reported.
- **Very sensitive to estimates.** At 120, the limb buckling share (the quarter, an estimate) × 1.3 gives leaf +359% and trunk +111%; limb angle × 1.3 gives leaf +286%, trunk +94%; k × 0.7 gives leaf +183%. The rings N (partly an estimate) × 0.7 gives trunk +67%.
- **The made-up tree** is finite but large: trunk 138 cm at 40 and 7.4 m at 300, crown radius 24 m, 14,161 m² of leaf at 300, from c 0.02 (LAI 7.8), 1.9 rad limbs (sin 0.95) and s0 0.9. No law bounds a trunk.
- **Leonardo (L4)** holds by construction once limbs exist: the sum of the living limbs' sections over the trunk's section is 0.996 at 40 and 0.9999 at 300 on the oak; the deficit is the years before the first limb (`leonardo` column of the tsv).
