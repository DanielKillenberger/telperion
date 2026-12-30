# The wood's height on other species

29 Dec 2026. Closeness .8, six seeds, medians. Wood only, read by the beech scans' yardstick.

**It works on all of them and by degree: a taller wood gives a longer bare trunk, shorter limbs and a narrower crown at the same height. The lime, which bears shade, gains most to the eye. The birch gets thin at .7.**

| Species, age | Wood over tree | Tall, m | Trunk, m | Widest, m | First limb, share of height | Low limbs, m |
|---|---|---|---|---|---|---|
| Small-leaved lime, 70 | .5 | 19.3 | .73 | 9.8 | .04 | 8.3 |
| (bears shade) | .6 | 19.6 | .61 | 8.1 | .13 | 6.6 |
| | .7 | 19.7 | .49 | 7.0 | .18 | 5.6 |
| Silver birch, 60 | .5 | 18.5 | .45 | 10.2 | .16 | 7.6 |
| (needs light) | .6 | 19.0 | .36 | 8.9 | .20 | 6.4 |
| | .7 | 19.1 | .29 | 6.3 | .25 | 5.2 |
| Scots pine, 80 | .5 | 15.7 | .61 | 13.8 | .23 | 7.7 |
| (needs light) | .6 | 17.4 | .48 | 11.7 | .38 | 6.1 |
| | .7 | 18.0 | .36 | 9.6 | .45 | 4.7 |

- **By eye, two seeds each, bare:** the lime goes from a broad crown on long bare low limbs to a clean trunk under a full, narrow crown; .6 and .7 both look right. The birch at .6 is a good forest birch; at .7 its crown is sparse. The pine was read, not looked at.
- **Over 12 seeds at 40 years, closeness .7, from .4 to .7** (the beech, pine and birch of `stand_tests.rs`): bare trunk 1.44 to 1.73 times as long, crown .52 to .79 as wide. Spruce, oak and cherry go the same way; oak and cherry also lose 11 to 15 % of their height.

## Weak points

- No scan of a lime, birch or pine was compared. This says that the row moves them the right way, not which value is right.
- The lime is the maker's start file with its retired rows left out and its look rows ignored, among neighbours it was not fitted for.
- First-limb figures of single trees vary by .1 to .2 at one setting.
- A taller wood also thins the trunk by a third to two fifths from .5 to .7. For the beech that was right; for these it is not checked.
