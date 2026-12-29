# Result

A crown of fronds bears clusters in the axils of its fronds: flowers, then fruit. Built 29 Dec 2026.

## The three palms

`palms.jpg` shows each beside a photograph. They are proofs of the part, not species of the library. `palms.json` holds each as the shipped `date-palm` preset with rows over it, so any of them can be grown again.

The stalks of the fronds are wood, so they wear the bark's rows. A stalk and a trunk part by thickness: below `/material/matureRadius` the wood is green to yellow, above it the trunk's own colour. A dead frond's stalk stays green, which no row can turn.

## Sizes and their sources

| | Source says | Rows |
|---|---|---|
| Coconut cluster | 1 to 2 m, tens of side branches of one order, in the axil of a leaf; fruit 20 to 30 cm, ripe after 12 months; 12 to 15 leaves a year [1] | axis 1.2 m, one order, fruit 20 to 23 cm, ripe at 0.8 of the year after flowering |
| Date palm cluster | 50 to 150 strands of one order; the fruit's stalk about 1.5 m or longer; about 12 a year, 0 to 25; fruit 18 to 110 mm; 10 to 26 leaves a year [2] | axis 2.1 m, bare for 0.72 of it, one order, 500 strands to 0.5 m, fruit about 27 by 46 mm |
| Fan palm cluster (*Washingtonia robusta*) | to 3.6 m, 5 to 6 orders, the axis to 25 mm thick, side branches to 1.8 m; fruit 4.5 to 6 mm; flowers June to mid July [3] | axis 2.9 m, side stalks 0.8 m, forked, fruit about 6 by 7.5 mm |
| The longest | *W. filifera* to 5 m [4]; *W. robusta*'s side branch 1.8 m [3] | the bounds of `rachis` (5 m) and `pedicel` (2 m) |

1. Useful plants, Naturalis: useful-plants.linnaeus.naturalis.nl, id 127753.
2. FAO Plant Production and Protection Paper 156, chapter I: http://www.fao.org/4/Y4360E/y4360e05.htm
3. UCLA, plants of the Santa Monica Mountains: https://www.smmflowers.org/bloom/ANF-descriptions/Washingtonia_robusta_UCLA_SantaMonicas.pdf
4. Wikipedia, *Washingtonia*.

The date palm bears more strands than the source's most (150), since one strand here carries one fruit and a real one carries many. The fan palm has fewer orders than the source: a stalk forks from its neighbour and does not count orders.

## Clusters a crown bears

Nobody sets a number. The mean of four seeds: coconut 11, date palm 13, fan palm 7. Of a coconut's, about 4 bear fruit, 5 flower and the rest are young or empty; the other bunches show from other sides.

## Seats

A point counts as inside when the middle of a fruit lies inside a frond's stalk or the trunk.

| 4 seeds each | Fruit in a stalk | Fruit in the trunk | Axis in a stalk | Axis in the trunk |
|---|---|---|---|---|
| Coconut | 1.4 % | 0 | 3.8 % | 0 |
| Date palm | 2.5 % | 0 | 8.1 % | 0 |
| Fan palm | 0 | 0 | 0 | 0 |

An axis starts between the stalks it grows from and leans on them, as a real one does.

## Live

Taken on the joined head, 29 Dec 2026, in a headless browser on the real card (the session browser has no WebGPU).

| | Coconut | Date palm | Fan palm |
|---|---|---|---|
| Studio, whole and close | clusters in the axils, flowers and fruit | the same | the same |
| three.js, close | flowers, green and ripe nuts on one crown | strands of ripe dates, stalks bent | forked clusters with small fruit |
| three.js, trunk cut below the crown | the clusters leave with the crown | the same | the same |
| three.js, its four farthest steps | drawn | drawn | the strands thin out, dots remain |

- The far steps draw fruit in the petals' colour, as on every tree (`packages/three/README.md`).
- Over the fan palm's stump a few tips of old leaf bases hang in the air. The same cut of the same palm with `/bloom/flowering` at 0 leaves the same tips, so they do not come from the clusters. Not mended here.
- Unreal was not run: it shows flowers and no fruit today, and `trees-in-unreal-bear-their-fruit` waits for this part.

## Same to the byte

30 trees (12 presets, 11 starts, 7 saved test families) at seeds 1 and 7, whole mesh, this build against its base: 30 the same.

## Size

`dist/telperion.wasm`: 1,903,442 bytes, 96,558 under the ceiling.

## Pictures

Photographs from Wikimedia Commons: coconut, Sanfy, CC BY-SA 4.0; date palm, Vicharam, CC BY 3.0; Mexican fan palm, Forest & Kim Starr, CC BY 3.0.
