# What a square metre of beech leaf costs, in sun and in shade

29 Dec 2026. Looked up only; nothing is built.

**A shade leaf of beech weighs 51 g a square metre, a sun leaf 115: less than half. The very lowest weigh about 20 to 30. Its respiration by area falls by about the same share. So "cheaper in shade" has a source; "cheaper everywhere", as I tried, has none.**

| | Sun leaves | Shade leaves | Shade over sun |
|---|---|---|---|
| Area for its weight, cm2/g | 86.9 ± 3.2 | 196.4 ± 22.1 | 2.26 |
| **Weight for its area, g/m2** (from the row above) | **115** | **51** | **.44** |
| Respiration by day, µmol CO2/m2 s | 2.2 ± .6 | 1.2 ± .2 | .55 |
| Best photosynthesis, same unit | 7.5 ± 2.3 | 9.5 ± 1.1 | no real difference |
| Leaves measured | 6 | 8 | |

Source: Legner, Fleck and Leuschner 2014, [Trees 28:263-280](https://link.springer.com/article/10.1007/s00468-013-0947-0), table 2, read in the authors' [open copy](https://www.nw-fva.de/fileadmin/nwfva/publikationen/pdf/legner_2014_within-canopy_variation.pdf). Adult trees in a mixed old forest. "Sun" is more than 25 % of the open sky, "shade" less.

- **Lowest leaves:** 20 to 30 g/m2 in beech, lime and hornbeam ([Hagemeier and Leuschner 2019](https://www.mdpi.com/1999-4907/10/3/265/htm)). That came through a summary of the page; I have not read the sentence itself.
- **Whole trees:** 172 cm2/g, so 58 g/m2 (Bartelink 1997, abstract).

## Against our beech

Ours pays one price everywhere: `lmaC` .03 kg of carbon per m2. With carbon at 48 % of the dry weight (my assumption) the source gives .055 in sun, .025 in shade and about .012 at the bottom.

- **Our .03 is the right mean** (.028 from whole trees). Lowering it for all leaves, as in my test at .02, is wrong.
- **What is missing is the spread:** about half the price in shade, about double at the top.
- **Halving `leafDarkRespRate` has no support.** The source gives leaf respiration by area, and only a fall from sun to shade.

A cause for it would be one: a leaf is built as thick as its light pays for. That is a growth rule for every species, so it needs its own spec and lime, hornbeam, maple and ash stand in the same table to check it: shade over sun .35, .41, .54 and .50.
