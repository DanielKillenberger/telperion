# The older tests this change moved: the same 24 trees on both builds

30 Dec 2026. Each cell is before / after: master at 69feddfae, then this change. **Bold** misses the test's own bar, which is unchanged. The tests themselves ask fewer trees: 8 acacias, 12 walks, four baobabs, one tree of each fruiting species.

| Test | What it promises | Is that broken for the eye? | Cause |
|---|---|---|---|
| Glimpse of a leaf's hang | A sheet's quick look and the full measure say the same, within 2° | No, but one was 3° off | The quick look reads 4,000 leaves by a whole step, so a tree with 4,001 is read by half. On 24 cherries it misses twice before and twice after. **Cured**: 10,000 leaves, evenly spread. Worst of 48 trees 1.4°. The old bar stands |
| A baobab's trunk seldom folds | No ring of a thick trunk passes through the next | Yes, on both builds: the end of the trunk turns out over itself like a cuff | `relax`, which spreads a sharp bend, weighed its rings by how near they had come. A tight bend drew them together to nothing, and then its corner went unseen. **Cured**: they are weighed by how far apart they grew. Of 240 trunks 1 folded before (6.8) and 4 after (48.6); with the cure 1 stands just past the bar (.46 to .45), none further. The old bar stands |
| Acacia: `crownArrest` flattens the crown | The top flattens by more than .25 at the mean of 8 trees | No. The least flattened tree, seed 11, turns from a spire to a table on both builds | None in the rule. The mean of 24 is .223 before and .209 after, so .25 was over both; the first 8 trees have .260 and .244 |
| Walk from beech to spruce | No step of 20 changes height by .15, leaf by .22 or reach by .18 | Yes, on both builds: a limb is there and at the next step it is not. Before, one tree lost its leader | A limb that no longer pays goes whole in one year. `a-limb-given-up-dies-back-over-years`, parked, is that fault. The mean step is smaller now: height .036 to .028, leaf .039 to .036, reach .032 to .030 |
| Fruit hangs in spring where it hung in autumn | Fruit stays on its twig, and what goes with a shed twig is the rest: over 92 % stays | No. Of 4,500 lost fruits before and 4,807 after, all but 26 each time went with their twig | The same: a whole limb given up at bud break. The pine's row of 3.25 makes it lose less than before, not more |
| Four baobabs differ | Heights .4 m and widths .5 m apart | No. Over 24 trees widths go from 7.2 to 18.4 m before and 7.8 to 18.0 after | None. The four trees named are .50 m apart by chance |

| Seed | Acacia flattens by | Walk, worst step over its bar | Baobab width, m | Spruce 12 keeps, % | Spruce 24 | Pine 24 | Cherry 24 | Birch 24 |
|---|---|---|---|---|---|---|---|---|
| 1 | **0.20** / **0.21** | 0.84 / **1.12** | 16.2 / 13.3 | 93 / 93 | 96 / 95 | **87** / **89** | 99 / 98 | 99 / 99 |
| 2 | 0.30 / 0.29 | 0.59 / 0.56 | 7.2 / 7.8 | 99 / 99 | 96 / 97 | 95 / 93 | 100 / 99 | 100 / 99 |
| 3 | 0.29 / 0.28 | 0.97 / **1.00** | 15.5 / 14.9 | 98 / 97 | 94 / 93 | **91** / 93 | 92 / 93 | 98 / 96 |
| 4 | **0.22** / **0.19** | 0.45 / 0.52 | 10.1 / 9.6 | 100 / 99 | 99 / 98 | **91** / 94 | 97 / 99 | 97 / 97 |
| 5 | 0.33 / 0.29 | 0.84 / 0.42 | 9.8 / 9.6 | 99 / 99 | 98 / 98 | **91** / 94 | 96 / 96 | 98 / 99 |
| 6 | 0.27 / **0.24** | 0.98 / 0.80 | 12.7 / 11.6 | 100 / 100 | 98 / 98 | 93 / 93 | 100 / 98 | 99 / 98 |
| 7 | **0.16** / **0.16** | 0.95 / 0.97 | 13.8 / 13.2 | 100 / 99 | 97 / 97 | **89** / **89** | 100 / 99 | 94 / 97 |
| 8 | 0.31 / 0.29 | 0.76 / 0.52 | 11.5 / 11.6 | 95 / 95 | 97 / 98 | 95 / 93 | 97 / 99 | 100 / 98 |
| 9 | **0.19** / **0.17** | 0.91 / 0.94 | 15.6 / 14.8 | 98 / 94 | 95 / 93 | 93 / 93 | 99 / 99 | 98 / 99 |
| 10 | **0.19** / **0.16** | 0.87 / 0.66 | 14.0 / 14.2 | 97 / 97 | 95 / 93 | 92 / **89** | 99 / 98 | 96 / **83** |
| 11 | **0.12** / **0.10** | 0.66 / 0.51 | 13.6 / 12.2 | **89** / **90** | 93 / 94 | **85** / 92 | 96 / 96 | 97 / 98 |
| 12 | **0.17** / **0.16** | 0.78 / 0.40 | 18.4 / 16.3 | 93 / 94 | 94 / 93 | 94 / **92** | 99 / 99 | 99 / 98 |
| 13 | **0.24** / **0.23** | 0.90 / **1.09** | 13.7 / 13.2 | 98 / 96 | 94 / 93 | 94 / 96 | **91** / 96 | **91** / 94 |
| 14 | **0.15** / **0.14** | 0.64 / 0.83 | 16.0 / 16.0 | 94 / 95 | **91** / **90** | 92 / 93 | 99 / 98 | 97 / 99 |
| 15 | **0.25** / 0.25 | 0.50 / 0.45 | 12.2 / 12.8 | 97 / 95 | 94 / 97 | **91** / **88** | 96 / 95 | 96 / 100 |
| 16 | **0.24** / **0.21** | 0.62 / 0.46 | 12.0 / 12.7 | 98 / 98 | 95 / 95 | 94 / 95 | 98 / 97 | 99 / 98 |
| 17 | **0.22** / **0.22** | 0.59 / 0.73 | 17.0 / 15.7 | 100 / 97 | 94 / 93 | 95 / 95 | 99 / 99 | 95 / 99 |
| 18 | **0.15** / **0.14** | 0.53 / 0.47 | 14.7 / 13.1 | 95 / 94 | 93 / 92 | **91** / 95 | 98 / 100 | 93 / **91** |
| 19 | **0.21** / **0.19** | 0.72 / 0.84 | 15.4 / 13.7 | 94 / 94 | 96 / 94 | **91** / **91** | 99 / 99 | 99 / 98 |
| 20 | **0.19** / **0.18** | **1.44** / 0.55 | 14.8 / 14.3 | 99 / 97 | 94 / 93 | 93 / 94 | 96 / 97 | 97 / 99 |
| 21 | **0.21** / **0.19** | 0.62 / 0.42 | 11.9 / 12.8 | 100 / 96 | 96 / 96 | **90** / **91** | 96 / 95 | 97 / 99 |
| 22 | 0.26 / 0.26 | 0.49 / 0.55 | 14.4 / 13.8 | 100 / 99 | 95 / 95 | 96 / 97 | 99 / 99 | 96 / 99 |
| 23 | **0.22** / **0.21** | 0.57 / 0.43 | 13.1 / 11.0 | 97 / 98 | 92 / **88** | **89** / **89** | 94 / 95 | 93 / 98 |
| 24 | 0.26 / 0.28 | 0.56 / 0.58 | 17.2 / 18.0 | 98 / 97 | 97 / 96 | **88** / **88** | 96 / 97 | 97 / 98 |
| Mean | 0.22 / 0.21 | 0.74 / 0.66 | 13.8 / 13.2 | 97 / 96 | 95 / 95 | 92 / 92 | 97 / 98 | 97 / 97 |
| Miss | 17 / 17 | 1 / 3 | 0 / 0 | 1 / 1 | 1 / 2 | 12 / 9 | 1 / 0 | 1 / 2 |

"Walk" is the largest of a tree's 60 readings over its bar. "Keeps" is the share of the fruit of 31 December still there in spring at phase .24.
