# Cherry flowers that hold up close: result

Both cherries now carry flowers of the size their sources give, in umbels on their own stalks, and they read as a full bloom from 14 m. No cluster stands like a wheel and no petal has a fold.

Measured on 22 Dec 2026. "Before" is master at `3fb30af74`. Sargent is seed 7, age 26: before, the film's values; after, [`sargent-cherry.family.json`](sargent-cherry.family.json) in this folder. The film's own file is unchanged. Yoshino is the shipped preset at seed 42.

## Pictures

Before left, after right, same cameras. I looked at every one.

![Sargent cherry in Unreal 5.9](unreal-sargent.jpg)

![Sargent cherry in the browser](browser-sargent.jpg)

![Yoshino cherry in the browser](browser-yoshino.jpg)

![One flower of each cherry, seen down its own axis](petals.jpg)

The browser is a headless Chromium on an RTX 3080 with this repository's web renderer. The chat's own browser has no WebGPU adapter.

## Counts

| | Sargent before | Sargent after | Yoshino before | Yoshino after |
|---|---|---|---|---|
| Clusters | 1,321 | 17,519 | 4,124 | 26,395 |
| Flowers | 15,850 | 70,076 | 20,612 | 131,975 |
| Flower width, median and widest, mm | 54.2, 86.4 | 34.8, 39.5 | 41.3, 101.2 | 31.6, 34.1 |
| Petals that cut a neighbour in their own cluster | 96.6% | 0.0% (0 of 8,160) | 14.0% | 0.1% (10 of 10,175) |
| Petals that cut any flower | 96.6% | 9.5% | 16.2% | 11.2% |

`views.rs` in this folder takes the stills and the counts. The widths are measured on the drawn, opened flower. The smallest ones, 5% under 18 mm, are flowers not yet fully open.

## Sources

| | Sargent cherry | Yoshino cherry |
|---|---|---|
| Flower width | 29 to 43 mm, mean 37 ([Satoh and Kaji, Hokkaido Forestry Experiment Station bulletin 30](https://www.hro.or.jp/upload/3697/kenpo30-2.pdf)); 3 to 4 cm (Oregon State) | 3 to 3.5 cm ([Flora of China text](https://naturelib.net/plantae/prunus-yedoensis/), Wikipedia); 3.5 cm (Oregon State) |
| Petal | 14.4 to 20.6 by 10.8 to 18.0 mm (Satoh and Kaji) | fitted to the width |
| Flowers a cluster | 2 to 6 (Oregon State, Purdue); set to 4 | 5 or 6 (Oregon State, Wikipedia); set to 5. The Flora of China text says 3 or 4 |
| Stalk length | 2.5 to 3 cm (Oregon State); set to 3 cm at most | 2 to 2.5 cm (Flora of China text); set to 2.5 cm at most |
| Stalk thickness | 1 to 2 mm (US PP32619, a Sargent cultivar); set to 1 mm | no source for the species; 1 mm is a sweet cherry's (US PP15386) |

## How the bloom stays full

Smaller flowers alone made both crowns thin. A cherry's terminal bud is a leaf bud and its flowers open from side buds on young wood, so the missing cause was those side buds. `/bloom/lateralFlowering` lets them flower by degree and defaults to 0. At 0.15 the petals cover 77% of the Sargent crown's pixels at 14 m, up from 42%, and about 70% of Yoshino's, up from 49%. 0.15 is the lowest share that still read as full.

**The bare right side of the Sargent cherry** (seed 7, age 26) had two causes. In the film's values, eight sectors round the trunk hold 52 to 400 m of fine wood, so some sides have few shoots. And only shoot tips flowered: one sector had 8 clusters on 124 m of fine wood, another 234 on 400 m. Side buds now give 9.5 to 10.5 clusters per metre in every sector, so what still looks thinner there is fewer shoots. The crown's growth is unchanged.

## Cost

A flower of five petals, its stalk and stamens included, and the distance each level is drawn from at 1080p:

| Yoshino | Triangles before | Triangles after |
|---|---|---|
| Far | 26, from 26 m | 26, from 7.0 m |
| | | 36, from 4.7 m |
| Middle | 172, from 16 m | 58, from 2.35 m |
| Near | 242, nearer than 16 m | 188, from 0.9 m |
| Within arm's reach | none | 698, nearer than 0.9 m |

The far level keeps its 26 triangles and stands closer to the petal than before, 2.2 mm off instead of 8.4 mm.

Frame time on an RTX 3080 at 1080p, the median of three rounds run in turn with master's build, in milliseconds. The rounds differed by at most 0.15 ms on the single tree.

| | Before | After |
|---|---|---|
| One Yoshino, whole | 3.87 | 3.06 |
| One Yoshino, half as far | 5.15 | 5.50 |
| One Yoshino, a quarter as far | 4.16 | 5.25 |
| Eight Yoshino, all in full | 1.61 | 1.80 |
| Eight Yoshino, from further, all in full | 1.02 | 0.98 |
| Eight Yoshino, by distance | 0.72 | 0.72 |
| Eight Yoshino, close to one | 3.18, 3.65, 2.29 | 3.75, 3.81, 2.51 |

The whole tree draws 6.4 times the flowers in less time, because a flower now drops to 26 triangles at 7 m instead of 26 m. Close views cost up to 1.1 ms more.

**What the close view's extra 1.1 ms is spent on.** All of it is in the main pass; shadow and post-processing did not move. Leaving one part out at a time, median of three rounds: the stalks with their cups cost 0.42 ms, the petals' curved shape over flat ones 0.41 ms, the stamens 0.10 ms, and each flower's own stalk length 0.10 ms. The rounds of one build differ by at most 0.09 ms, so the difference is far above the noise. No single cheap change removes most of it, so the look stays.

Unreal keeps three of the five levels, at 698, 188 and 26 triangles. Its frame rate was not measured.

## Other flowering trees

![Telperion, Laurelin and a test's rosemary](others.jpg)

- **Telperion and Laurelin** keep their flowers' size, number and places. Close up their petals are smooth sheets with softer ribs, and the calyx closes a star-shaped hole at the centre of Telperion's flower. Both changes are wanted.
- **Rosemary**, a test's tree, gains a short dark calyx under each flower.
- **A family saved before `pedicelWidth`** gets its stamens' width in Studio, as it was drawn. Read by the core alone, as Unreal does, it gets the row's default of 0.4 mm.

## Checks

- Core library 778 passed, with the parameter reference, generation limits, ground reach and the re-pinned hashes. `tune` and materials passed.
- C interface 19 passed, and its C++ smoke test ran through.
- The web tests passed (767), `tsc` is clean, and `dist/telperion.wasm` is 1,337,240 bytes under a ceiling of 1,338,000.

## Left for later

- The stalk and its cup take the shoot's dark brown. A cherry's are green to reddish. That needs colour rows of their own.
- Stamens are bare lines with no anthers.
- About one petal in ten cuts a flower of another cluster, where shoots cross.
- A young tree's side buds flower as readily as an old one's.

The host named the first two as follow-ups. Nobody has asked for the others.
