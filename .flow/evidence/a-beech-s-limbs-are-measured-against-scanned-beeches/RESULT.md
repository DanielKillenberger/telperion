# Our beech beside scanned beeches

Measured on 29 Dec 2026 with [yardstick.py](yardstick.py), which reads [trace.py](trace.py) (points to limbs) and [figures.py](figures.py) (limbs to figures). The scans, their credit and the rule that chose them are in [SOURCES.md](SOURCES.md).

**In a wood, at 100 years, our beech is half as tall as a real one, its crown starts at about half the relative height, its limbs carry a quarter of the side branches and flatten outwards where real ones hold their angle, and every tree has a bough far outside its crown.** Over the 12 figures that every set has, real beeches lie 0.46 of their own spread from each other, the unseen half lies 0.43 from the first, and ours lies 0.68.

## What stood beside what

| | Trees | Height | Trunk at 1.3 m |
|---|---|---|---|
| Scans compared against | 2215-03, 2219-24, 2220-04, 2221-01, 2215-10, 2214-30, 2218-21, 2214-27, 2218-16 | 28 to 38 m | 44 to 90 cm |
| Scans unseen until the end | 2214-03, 2215-17, 2218-14, 2219-13, 2219-04, 2220-03, 2220-01, 2221-14, 2221-20 | 29 to 38 m | 44 to 64 cm |
| Ours, preset, `neighbourCloseness` 1 | 9 seeds, 100 years | 14.5 to 16.2 m | 43 to 50 cm |
| Ours, preset, `neighbourCloseness` 0.7 | the same seeds | 14.4 to 16.1 m | 45 to 52 cm |
| Trial | the same seeds | 26.1 to 30.4 m | 59 to 70 cm |

Age and trunk thickness match: the scanned trees have at least 88 to 113 rings (middle tree of a stand). **The neighbours match only in part (R4).** The scanned trees stood in closed stands and were dominant or codominant, so their neighbours were about as tall; how tall each one was is not in the data. Our wood reaches half the tree's height at most (`TOP`, `grow/wood.rs`), at any closeness. Every figure that hangs on side light, the lowest limb and the trunk's taper first, therefore compares two settings as well as two trees.

The three trees looked at while the reader was built went into the first half; the other six were drawn. The reader was committed before the unseen half was read. Three things changed after that:

- Our trees are read with all their drawn twigs. Before, twigs under 5 mm were left out, 77 % of the wood's length, which made our crowns look emptier than they are.
- After review, a figure must also come back on four in five of the proof trees, and the mean holds only figures every set has. That took the trunk at 0.4 to 0.7 of the height out. Limb thickness is split by height, and the share of thin limbs is gone, because a thin limb and a hidden one look the same.
- A limb now starts at 2.5 m outside the trunk, not 2 m. On the proof trees no limb that long is under 3 cm thick, so the length keeps the limit for readable courses on both sides. On a scan 3 cm itself cannot be checked.

The trial is the preset with closeness 1 and two rows moved:

- `crownArrest` 0.6 to 0. It is the ceiling of an umbrella crown, made for flat-topped trees. A beech in a wood has none.
- `paAgingRate` 0.024 to 0.014. Our other species have 0.003 to 0.012; the beech's is twice the next highest.

No measured value of either was found for the beech. "Inside the botanical range" here means inside what our other species use, or between that and today's beech.

## Can the reader be trusted

Six of our trees, three of the preset and three of the trial, were turned into points as a scanner leaves them (15 mm grid, 6 mm noise), read back and compared with their true figures. Once whole; once with twigs under 5 mm missing and three in ten 20 cm cells lost in the upper half. A figure is kept when both come back within half the scans' own spread, on four in five of the trees that have it. The first limit was set before the proof was run, the second after review.

- **Thickness** is read from 8 cm. **A limb's course** is readable from 3 cm: 82 to 86 % of such limbs are found again, with the middle third's angle off by 1 to 2 degrees (middle limb), the angle at the trunk by 6 to 10 and the last third's by 4 to 10. Those are single limbs; the figures below pool about 200.
- **Dropped:** limbs a metre of crown, the ways' section over their parent's, limb length high in the crown, limb thickness in the middle and high crown, the trunk from 0.4 of the height up, the reach of a lone bough, turning along a limb (by a hair), and crown width in eight of ten bands. Crown width comes back well when all twigs are seen and not when the fine ones are missing. How many of them the scans hold is not known.
- Winding is read over a limb's inner half. Further out a scanned limb runs into a plate of twigs where its own line is one of many. This, and the count of side branches, were added after looking at the first limbs, before the unseen half was read.

## The figures

Middle value, with the 10 and 90 % marks. The gap is how far one tree lies from the first half of the scans, over their spread (middle tree). "Real" is the same gap for a scanned tree.

| Figure | Scans | Unseen | Ours, closeness 1 | Trial | Real | Ours | Trial |
|---|---|---|---|---|---|---|---|
| Lowest limb, share of height † | 0.41 (0.24 to 0.50) | 0.45 | 0.23 (0.18 to 0.27) | 0.21 | 1.15 | 1.75 | 1.99 |
| Side branches of 1 m, a metre of limb | 1.2 (0.4 to 2.0) | 1.1 | 0.29 (0 to 1.2) | 0.23 | 0.36 | 1.32 | 1.36 |
| Angle at the trunk, degrees above level | 40 (5 to 67) | 43 | 39 (22 to 55) | 37 | 0.30 | 0.42 | 0.39 |
| Angle, middle third | 47 (4 to 76) | 45 | 27 (8 to 52) | 25 | 0.25 | 0.69 | 0.71 |
| Angle, last third | 40 (-11 to 71) | 33 | 18 (-14 to 56) | 19 | 0.25 | 0.62 | 0.63 |
| Limb thickness over the trunk's, low crown | 0.42 (0.24 to 0.71) | 0.37 | 0.36 (0.22 to 0.42) | 0.31 | 0.97 | 0.73 | 0.75 |
| Gap around the trunk over an even one | 0.78 (0.09 to 2.3) | 0.71 | 0.87 (0.21 to 1.9) | 0.92 | 0.12 | 0.26 | 0.16 |
| Limb length low in the crown, share of height | 0.30 (0.12 to 0.54) | 0.22 | 0.34 * | 0.30 | 0.66 | 0.58 * | 0.47 |
| Limb length, middle of the crown | 0.24 (0.11 to 0.37) | 0.21 | 0.24 * | 0.14 | 0.51 | 0.54 * | 0.82 |
| Winding, length over the straight line, less 1 | 0.06 (0.02 to 0.30) | 0.05 | 0.03 (0.01 to 0.11) | 0.03 | 0.50 | 0.47 | 0.51 |
| *Not in the mean, a set has too few trees:* | | | | | | | |
| Thinner way over thicker | 0.44 (0.27 to 0.85) | 0.41 | 0.39 (0.24 to 0.58) | 0.37 | 0.87 | 0.79 | 0.73 |
| Trunk at 0.2 of the height, over 1.3 m † | 0.88 | 0.89 | 0.97 * | 0.89 | 0.91 | 2.16 * | 0.78 |
| Trunk at 0.3 † | 0.84 (0.76 to 0.92) | 0.84 | 0.88 * | 0.79 | 0.75 | 1.16 * | 1.10 |

\* Not comparable: our tree is half as tall, so 1.3 m stands twice as high on it and the 2.5 m limit cuts off more of it. The trial tree is comparable here.
† Not comparable in the neighbours' height, for ours and the trial.

Two crown bands that lie under most crowns make up the 12. The mean holds the starred figures too. Closeness 0.7 gives the same picture as 1 (mean 0.66); the trial lies at 0.71.

Crown half width did not pass the proof and is only an indication: at 0.4 to 0.5 of the height the scans have 0.09 of the height and ours 0.21; at 0.8 to 0.9 the scans have 0.13, ours 0.18 and the trial 0.04. The trial's crown is a cone, the scans' a column.

**A single bough far out of the crown.** The host's measure: the crown seen from 16 sides in 20 bands; how far a band reaches beyond the narrowest of the four above and of the four below, over the crown's radius. At 0.4 or more 14 of 18 real beeches have one, so 0.4 does not tell them from ours. The size does: real beeches 0.29 to 0.85, none over 1. Ours in the wood 1.0 to 2.2, 9 of 9 over 1. In the preset's own looser setting (closeness 0.32) 0.8 to 1.5, 6 of 9 over 1. The trial 0.9 to 1.8, 6 of 9. **This figure did not pass the proof:** it is read wrong by 0.2 to 0.3 on average. The middle trees lie 0.8 apart, about three times that, and whole trees show it to the eye, so the difference stands and its size does not.

## Height, and the law that holds it

| Top height, m | 40 years | 60 | 80 | 100 | 120 |
|---|---|---|---|---|---|
| Beech yield table, class I | 15.4 | 23.1 | 28.6 | 32.5 | 35.4 |
| Class II | 12.3 | 19.6 | 24.8 | 28.5 | 31.2 |
| Ours, closeness 1, seed 4 | 14.2 | 16.2 | 16.2 | 16.2 | 16.2 |
| The same without `crownArrest` | 14.1 | 19.6 | 19.6 | 19.6 | 19.6 |
| Trial, seed 4 | 10.9 | 17.3 | 26.0 | 30.0 | 30.0 |

The yield table is Schober's of 1967. It was read as the height function that the forest research institute NW-FVA fitted to it and publishes in its R package [et.nwfva 0.2.0](https://cran.r-project.org/package=et.nwfva), not in the printed table. As a second source, [Schick et al. 2023](https://doi.org/10.3389/ffgc.2023.1201636) give a mean height of 30.8 m at 100 years on German research plots.

**The leader's clock runs out.** Each year's shoot is the longest shoot times the leader's vigour, and vigour falls to nothing as the leader's physiological age reaches 1 (`Traits::vigor` and `pa_step_yr`, `grow/traits.rs`). That age rises every year by `paAgingRate` × (0.25 + 1.5 × age), whatever the tree's size or light. At the beech's 0.024 it reaches 1 after about 55 years. From then on the leader has no vigour to extend with, and the measured height stands still, 16.19 to 16.21 m from 60 to 120 years at closeness 1, while the trunk thickens. Slowing the clock moves the stop as the formula says: 94 years at 0.014, where growth ends between 80 and 100; at 0.007 the tree still grows at 120. Light, water and the year's carbon also set each shoot's length before that, so the clock explains the stop, not the whole curve. A real beech slows down but still grows at 120. Before that, `crownArrest` damps every leader above 12.1 m (`tip_g`, `grow/pass2.rs`), which takes another 3.4 m. The pull of water up the stem (`heightScale`), which is thought to slow a real tall tree, hardly acts here: set to 60 or 200 instead of 120, it moves the beech without `crownArrest` by 0.4 m or less, and the 30 m trial by 1.2 m at most.

So a slower clock gives the height, but as a late sprint and a sudden stop, not the table's early rise and slow levelling. A parameter reaches the height at 100 years; the shape of the curve needs a rule.

## The largest gaps and where each points

Checked by moving one row at a time off the trial tree, three seeds each, read from the trees' own wood.

1. **Height: a missing rule, part parameter.** As above: the ageing clock stops the leader; height itself should slow it. `crownArrest` should be 0 in the beech.
2. **Limbs do not fork: a parameter, `paStepBranch`, tied to a missing rule.** A side branch starts older than its parent by this step. At the beech's 0.28 a branch of a branch has little life left. At 0.14 (our other broadleaves have 0.05 to 0.25) the middle limb goes from 0 to 0.9 side branches a metre, limbs in the middle crown from 0.13 to 0.26 of the height, the angle in the last third from 15 to 31 degrees, and the lone bough from 1.5 to 0.5. All four move onto or towards the scans. **But the tree drops from 28 to 17 m**, and none of ten further settings around it kept both. A likely reason in the code: all buds share one carbon store each year, each by a weight of its light, vigour and cost with no place set aside for the leader (`ref_share`, `grow/sinks.rs`), and one scale then fits them all to what is there (`s_scale`, `grow/propose.rs`). So more living limbs leave less for the leader. That is now shown, and the leader's own limbs shading it is a second reason ([RULES.md](RULES.md)). Fewer side shoots (`branchReadiness`) keep more of both, which was not among those ten. `twigReachM` 1.6 instead of 1.08 also gives 0.9 side branches a metre and keeps the height at 28.6 m, but only because longer twigs pass the 1 m mark; the angles, the limbs' length and the lone bough hardly move.
3. **Lone boughs: the same row, at the same price.** Few limbs stay alive long; those that do run on alone, unbranched. `paStepBranch` 0.14 brings the bough to 0.5, `sympodialAbort` 0.8 to 0.8. Both lower the tree, to 17 and 20 m. Since this figure did not pass the proof, these are read from the trees' own wood.
4. **The crown starts too low: cause open.** The neighbours reach half the tree's height, and their leaves only the upper half of that (`TOP` and `BASE`, `grow/wood.rs`). Above it the tree stands in full side light, so little shades its limbs off there. No row tried lifts the lowest limb above 0.21. A wood nearly as tall as the tree was tried afterwards and does not lift it; it starves the tree ([RULES.md](RULES.md)). It may also explain why the trial's trunk is a little thin at 0.3 of the height (0.79 against 0.84): limbs already leave below that.
5. **Limbs flatten outwards: a parameter.** They leave the trunk as real ones do (39 against 40 degrees) and then sink to 18 where real ones hold 33 to 40. `lateralPitchHi` 0.1 to 0.5 gives 12 degrees back in the last third, `paStepBranch` 16.
6. **Limbs may be a little too straight: a parameter, small.** Real winding is 0.05 to 0.06, ours 0.03. That is no further than real trees lie from each other, and the second measure of it, turning, did not pass the proof. Doubling the two wander rows nearly doubles the winding, at 1.3 m of height.

How evenly limbs stand around the trunk, how thick they are beside it low in the crown and how a fork shares its wood already lie about as close to real beeches as those lie to each other.

## What the eye says

Eight limbs of each, at one scale and seen from the side, and whole trees, are on the owner's private page (`beech-scan`). Two limbs a tree, picked by a rule: the middle one and the one at nine tenths by length, of the limbs over 4 m. The eye agrees with the figures: scanned limbs fork into boughs that carry plates of twigs; ours are one line in a sleeve of short twigs. The verdict is the host's.

## Weak points

- 18 trees from one region, all tall, at least 30 m apart, and half of the dataset chosen as declining. Ours were taken from the least defoliated, but 10 to 20 % is not none.
- The dataset's authors cut each tree out of its wood. A neighbour's branch left in, or one of its own cut off, is not noticed here.
- A dead limb counts as a living one. The scans are leafless.
- In dense plates of twigs, neighbouring twigs can join into one false side branch of a metre. The proof shows this adds about 0.1 a metre to ours; on a scan, with denser plates, it may add more. The pictures show the forks are real; the exact 1.2 is not certain.
- Where two stems part evenly, the reader takes the one with more wood as the trunk, so one of the two becomes a "limb". The scans have more of these than ours.
- Thickness by height is judged low in the crown only. Higher up, too few limbs of 8 cm show a ring.
- The sweeps rest on three seeds a row and on the trees' own wood, not on points.
- The trial's rows were chosen for height alone, on seed 4. It is no proposal for the preset.
- The lowest band of a lone bough's measure depends on the lowest limb, and gaps between sparse limbs raise it as well as a long bough does.

## Again

`beech_wood.rs` goes into `crates/telperion-core/examples/` and writes a grown tree; `yardstick.py` says how to read one and compare. A tree takes 5 to 30 seconds and the 36 grown ones two minutes on four threads. The rows are `{"traits":{"form":{…}}}`; the seeds are 4 and 104 to 804 by hundreds.
