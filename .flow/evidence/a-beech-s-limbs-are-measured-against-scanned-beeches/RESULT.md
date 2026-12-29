# Our beech beside scanned beeches

Measured on 29 Dec 2026 with [yardstick.py](yardstick.py), which reads [trace.py](trace.py) (points to limbs) and [figures.py](figures.py) (limbs to figures). The scans, their credit and the rule that chose them are in [SOURCES.md](SOURCES.md).

**In a wood, at 100 years, our beech is half as tall as a real one, its crown starts at half the relative height, its limbs hardly fork, and every tree has a bough far outside its crown.** Real beeches lie 0.62 of their own spread from each other over the 21 figures kept; the unseen half lies 0.57 from the first; ours lies 0.89.

## What stood beside what

| | Trees | Height | Trunk at 1.3 m |
|---|---|---|---|
| Scans compared against | 2215-03, 2219-24, 2220-04, 2221-01, 2215-10, 2214-30, 2218-21, 2214-27, 2218-16 | 28 to 38 m | 44 to 90 cm |
| Scans unseen until the end | 2214-03, 2215-17, 2218-14, 2219-13, 2219-04, 2220-03, 2220-01, 2221-14, 2221-20 | 29 to 38 m | 44 to 64 cm |
| Ours, preset, `neighbourCloseness` 1 | 9 seeds, 100 years | 14.5 to 16.2 m | 43 to 50 cm |
| Ours, preset, `neighbourCloseness` 0.7 | the same seeds | 14.4 to 16.1 m | 45 to 52 cm |
| Trial | the same seeds | 26.1 to 30.4 m | 59 to 70 cm |

The scanned trees have at least 88 to 113 rings (middle tree of a stand), so 100 years and the trunk's thickness both match. The three trees looked at while the reader was built went into the first half; the other six were drawn. The reader was committed before the unseen half was read. After that, one thing changed, on our side only: our trees are now read with all their drawn twigs. Before, twigs under 5 mm were left out, which was 77 % of the wood's length and made our crowns look emptier than they are. The proof was repeated the same way: it now drops five more bands of crown width and keeps the trunk at 0.7. Our mean gap went from 0.93 to 0.89.

The trial is the preset with closeness 1 and two rows moved:

- `crownArrest` 0.6 to 0. It is the ceiling of an umbrella crown, made for flat-topped trees. A beech in a wood has none.
- `paAgingRate` 0.024 to 0.014. Our other species have 0.003 to 0.012; the beech's is twice the next highest.

No measured value of either was found for the beech. "Inside the botanical range" here means inside what our other species use, or between that and today's beech.

## Can the reader be trusted

Six of our trees, three of the preset and three of the trial, were turned into points as a scanner leaves them (15 mm grid, 6 mm noise), read back and compared with their true figures. Once whole; once with twigs under 5 mm missing and three in ten 20 cm cells lost in the upper half. A figure is kept when both come back within half the scans' own spread. That limit was set before the proof was run.

- **Thickness** is read from 8 cm. **A limb's course** is readable from 3 cm: 85 to 92 % of such limbs are found again, with the middle third's angle off by 1 to 3 degrees (middle limb). Under 3 cm it is off by 8.
- Angles are less sure at the trunk (6 to 10 degrees off) and in the last third (4 to 12). Those limits are for single limbs; the figures below pool 200 and more.
- **Dropped:** limbs a metre of crown, the ways' section over their parent's, limb length high in the crown, the trunk at 0.6, 0.8 and 0.9 of the height, and crown width in eight of ten bands. Crown width comes back well when all twigs are seen and not when the fine ones are missing. How many of them the scans hold is not known.
- Winding and turning are read over a limb's inner half. Further out a scanned limb runs into a plate of twigs where its own line is one of many. This, and the count of side branches, were added after looking at the first limbs, before the unseen half was read.

## The figures

Middle value, with the 10 and 90 % marks. The gap is how far one tree lies from the first half of the scans, over their spread (middle tree). "Real" is the same gap for a scanned tree.

| Figure | Scans | Unseen | Ours, closeness 1 | Trial | Real | Ours | Trial |
|---|---|---|---|---|---|---|---|
| Lowest limb of 2 m, share of height | 0.41 (0.24 to 0.50) | 0.45 | 0.23 (0.18 to 0.27) | 0.21 | 1.15 | 1.75 | 1.99 |
| Side branches of 1 m, a metre of limb | 1.1 (0.4 to 1.9) | 1.0 | 0.26 (0 to 1.1) | 0.18 | 0.28 | 1.26 | 1.34 |
| Angle at the trunk, degrees above level | 39 (2 to 66) | 42 | 38 (20 to 54) | 37 | 0.29 | 0.42 | 0.38 |
| Angle, middle third | 45 (-2 to 75) | 41 | 27 (8 to 50) | 25 | 0.23 | 0.60 | 0.59 |
| Angle, last third | 37 (-18 to 71) | 34 | 18 (-15 to 56) | 18 | 0.24 | 0.51 | 0.47 |
| Trunk at 0.2 of the height, over 1.3 m | 0.88 | 0.89 | 0.97 * | 0.89 | 0.91 | 2.16 * | 0.78 |
| Trunk at 0.3 | 0.84 | 0.84 | 0.88 * | 0.79 | 0.75 | 1.16 * | 1.10 |
| Trunk at 0.4 | 0.81 (0.76 to 0.89) | 0.81 | 0.78 * | 0.62 (0.58 to 0.69) | 0.75 | 1.59 * | 4.40 |
| Trunk at 0.5 | 0.72 | 0.73 | 0.59 * | 0.51 | 0.80 | 0.94 * | 1.30 |
| Limb thickness over the trunk's | 0.42 (0.26 to 0.70) | 0.39 | 0.37 (0.22 to 0.43) | 0.32 | 0.92 | 0.78 | 0.80 |
| Limbs under 8 cm, share | 0.74 | 0.89 | 0.84 * | 0.81 | 1.18 | 0.90 * | 0.90 |
| Thinner way over thicker | 0.44 (0.27 to 0.85) | 0.41 | 0.39 (0.24 to 0.58) | 0.37 | 0.87 | 0.79 | 0.73 |
| Gap around the trunk over an even one | 0.75 (0.13 to 2.2) | 0.69 | 0.91 (0.20 to 1.9) | 0.88 | 0.16 | 0.20 | 0.16 |
| Limb length low in the crown, share of height | 0.29 (0.10 to 0.54) | 0.22 | 0.32 * | 0.24 | 0.54 | 0.51 * | 0.44 |
| Limb length, middle of the crown | 0.23 (0.08 to 0.37) | 0.21 | 0.22 * | 0.13 | 0.49 | 0.44 * | 0.75 |
| Winding, length over the straight line, less 1 | 0.06 (0.02 to 0.30) | 0.05 | 0.03 (0.01 to 0.10) | 0.03 | 0.48 | 0.49 | 0.47 |
| Turning, degrees a metre | 44 (22 to 106) | 36 | 29 (14 to 67) | 28 | 0.49 | 0.56 | 0.53 |

\* Not comparable (R4): our tree is half as tall, so 1.3 m stands twice as high on it, and the 2 m and 8 cm limits cut off more of it. The trial tree is comparable. The four kept figures not listed are the trunk at 0.1 and 0.7 and two crown bands that lie under most crowns; the mean gap holds them and the starred ones too. Closeness 0.7 gives the same picture as 1 (mean gap 0.89).

Crown half width did not pass the proof and is only an indication: at 0.4 to 0.5 of the height the scans have 0.09 of the height and ours 0.21; at 0.8 to 0.9 the scans have 0.13, ours 0.18 and the trial 0.04. The trial's crown is a cone, the scans' a column.

**A single bough far out of the crown.** The host's measure: the crown seen from 16 sides in 20 bands; how far a band reaches beyond the narrowest of the four above and of the four below, over the crown's radius. At 0.4 or more 14 of 18 real beeches have one, so 0.4 does not tell them from ours. The size does: real beeches 0.29 to 0.85, none over 1. Ours in the wood 1.0 to 2.2, 9 of 9 over 1. In the preset's own looser setting (closeness 0.32) 0.7 to 1.5, 6 of 9 over 1. The trial 0.9 to 1.8, 6 of 9.

## Height, and the law that holds it

| Top height, m | 40 years | 60 | 80 | 100 | 120 |
|---|---|---|---|---|---|
| Beech yield table, class I | 15.4 | 23.1 | 28.6 | 32.5 | 35.4 |
| Class II | 12.3 | 19.6 | 24.8 | 28.5 | 31.2 |
| Ours, closeness 1, seed 4 | 14.2 | 16.2 | 16.2 | 16.2 | 16.2 |
| The same without `crownArrest` | 14.1 | 19.6 | 19.6 | 19.6 | 19.6 |
| Trial, seed 4 | 10.9 | 17.3 | 26.0 | 30.0 | 30.0 |

The yield table is Schober's of 1967. It was read as the height function that the forest research institute NW-FVA fitted to it and publishes in its R package [et.nwfva 0.2.0](https://cran.r-project.org/package=et.nwfva), not in the printed table. As a second source, [Schick et al. 2023](https://doi.org/10.3389/ffgc.2023.1201636) give a mean height of 30.8 m at 100 years on German research plots.

**The leader stops because of its years, not its height.** Each year's shoot is the longest shoot times the leader's vigour, and vigour falls to nothing as the leader's physiological age reaches 1 (`Traits::vigor` and `pa_step_yr`, `grow/traits.rs`). That age rises every year by `paAgingRate` × (0.25 + 1.5 × age), whatever the tree's size or light. At the beech's 0.024 it reaches 1 after about 55 years. From then on the tree never grows taller, only thicker. A real beech slows down but still grows at 120. Before that, `crownArrest` damps every leader above 12.1 m (`tip_g`, `grow/pass2.rs`), which takes another 3.4 m. The pull of water up the stem (`heightScale`), which is thought to slow a real tall tree, hardly acts here: set to 60 or 200 instead of 120, it moves the height by 0.3 m or less.

So a slower clock gives the height, but as a late sprint and a sudden stop, not the table's early rise and slow levelling. A parameter reaches the height at 100 years; the shape of the curve needs a rule.

## The largest gaps and where each points

Checked by moving one row at a time off the trial tree, three seeds each, read from the trees' own wood.

1. **Height: a missing rule, part parameter.** As above: the ageing clock stops the leader; height itself should slow it. `crownArrest` should be 0 in the beech.
2. **Limbs do not fork: a parameter, `paStepBranch`, tied to a missing rule.** A side branch starts older than its parent by this step. At the beech's 0.28 a branch of a branch has little life left. At 0.14 (our other broadleaves have 0.05 to 0.25) side branches go from 0 to 0.7 a metre in the middle limb, limbs in the middle crown from 0.13 to 0.25 of the height, the angle in the last third from 15 to 29 degrees, and the lone bough from 1.5 to 0.5. All four move onto or towards the scans. **But the tree drops from 28 to 17 m**, and none of ten further settings gave both. The reason in the code: every bud on the tree is rationed each year by one common scale from one carbon store (`s_scale`, `grow/propose.rs`), so more living limbs leave less for the leader. That this is the whole reason was not proven. A real leader in the light keeps its share.
3. **Lone boughs: the same row.** Few limbs stay alive long; those that do run on alone, unbranched. The step is the only row tried that takes the bough into the real range without lowering the crown.
4. **The crown starts too low: a missing setting.** The neighbours of our wood reach half the tree's height, and their leaves only the upper half of that (`TOP` and `BASE`, `grow/wood.rs`). Above it the tree stands in full side light, so no limb above that is shaded off. The scans' neighbours stand as tall as they do. No row tried lifts the lowest limb above 0.21. It also explains the trunk, which should thin little below the crown (0.81 at 0.4 of the height) and in the trial thins to 0.62 because limbs already leave there.
5. **Limbs flatten outwards: a parameter.** They leave the trunk as real ones do (38 against 39 degrees) and then sink to 18 where real ones hold 37. `lateralPitchHi` 0.1 to 0.5 gives 10 degrees back in the last third, `paStepBranch` 15.
6. **Limbs are a little too straight: a parameter, small.** Doubling the two wander rows doubles the winding, at 1.3 m of height. Real winding is 0.05 to 0.06, ours 0.03, but the reader's own error on turning only just passed the proof, so this is the least sure of the six.

How evenly limbs stand around the trunk, how thick they are beside it and how a fork shares its wood already lie as close to real beeches as those lie to each other.

## What the eye says

Eight limbs of each, at one scale and seen from the side, and whole trees, are on the owner's private page (`beech-scan`). Two limbs a tree, picked by a rule: the middle one and the one at nine tenths by length, of the limbs over 4 m. The eye agrees with the figures: scanned limbs fork into boughs that carry plates of twigs; ours are one line in a sleeve of short twigs. The verdict is the host's.

## Weak points

- 18 trees from one region, all tall, at least 30 m apart, and half of the dataset chosen as declining. Ours were taken from the least defoliated, but 10 to 20 % is not none.
- The dataset's authors cut each tree out of its wood. A neighbour's branch left in, or one of its own cut off, is not noticed here.
- A dead limb counts as a living one. The scans are leafless.
- In dense plates of twigs, neighbouring twigs can join into one false side branch of a metre. The proof shows this adds about 0.27 a metre to ours; on a scan, with denser plates, it may add more. The pictures show the forks are real; the exact 1.1 is not certain.
- Where two stems part evenly, the reader takes the one with more wood as the trunk, so one of the two becomes a "limb". The scans have more of these than ours.
- The trial's rows were chosen for height alone, on seed 4. It is no proposal for the preset.
- The lowest band of a lone bough's measure depends on the lowest limb, and gaps between sparse limbs raise it as well as a long bough does.

## Again

`beech_wood.rs` goes into `crates/telperion-core/examples/` and writes a grown tree; `yardstick.py` says how to read one and compare. A tree takes 5 to 30 seconds and the 36 grown ones two minutes on four threads. The rows are `{"traits":{"form":{…}}}`; the seeds are 4 and 104 to 804 by hundreds.
