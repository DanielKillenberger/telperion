# Ten pilot species, refitted with parameters only

Values are in `../the-library-opens-with-over-two-hundred-species/changes.json`. Every picture of ours says age, height and
trunk thickness at 1.3 m; the figure is 1.75 m tall and stands at the trunk's own distance. A photograph is set beside our
whole tree or trunk only when its size or age is known, and then ours is drawn with the photographer's camera as read from
the picture. Sizes read from a person carry about 15 % of error.

One `/traits/wood` row was moved: teak's `moeGpa`, with its source below.

What sets the taper of a trunk below its first limb: `/surface/flareRadius` with `/surface/flareFalloff`, a widening of the
foot. The growth itself keeps the section constant there (area follows the shoots above, or the wind and weight load
against `/traits/wood/workingStressMpa`), so there is no growth row for it.

## 66 Umbrella thorn acacia

- As sold, age 60: 9.4, 7.2, 8.6 and 7.3 m high, trunk 35 to 42 cm; today 8.8 m. Cited: 5 to 20 m high, 8 to 13 m wide in
  cultivation (SANBI, https://pza.sanbi.org/node/9642); no source gives a height for an age.
- Same size as the photograph: the tree in Qatar is about 14 m high and 20 m wide, read from the people seated under it
  (0.9 m each, 40 pixels to the metre). Ours reaches that at 150 years: 12.7 to 13.8 m high, 20 to 23 m wide. The values
  sent before never passed 8.4 m up to age 120, and today's values give 9.3 m at 150.
- Not reached: that tree splits into several thick stems near the ground, ours has one trunk of 79 to 91 cm. At 150 years
  the crown is thinner than in the photograph. Leaves still stand as small stars along the twig. No thorns, no dead wood.
  No photograph of known size was found for the age sold.
- Photographs, Wikimedia Commons: "Qatar, Al Ghuwayriyah (5), village scene.JPG" (Vincent van Zeijst, CC BY-SA 3.0); twigs
  "Vachellia tortilis … (44910726164).jpg" and "… (44910731374).jpg" (Dinesh Valke, CC BY-SA 2.0), size unknown, for form only.

### Why the crown edge closes

`66-crown-edge.jpg`: one tree, one row at its extreme each time, seen from below. Share of sky in the picture; the
photographs from below have 21 and 23 %.

| Changed from the values sent before | Sky | Leaf units | Height |
|---|---|---|---|
| nothing | 11 % | 71,461 | 7.2 m |
| no leaves at all | 28 % | 0 | |
| `cauline` 0.25 | 11 % | 71,461 | 7.2 m |
| `leafletCount` 2 | 11 % | 375,564 | 7.2 m |
| `leafletCount` 40 | 14 % | 28,225 | 7.2 m |
| `fineShootLeafM2` 0.002 | 40 %, starved | 17,627 | 6.9 m |
| `fineShootLeafM2` 0.05 | 29 % | 79,541 | 7.1 m |
| `fineShootLenM` 0.03 | 28 % | 87,308 | 7.3 m |
| `fineShootLenM` 0.3 | 59 %, starved | 11,781 | 6.2 m |
| `twigForkProb` 0 | 19 % | 71,461 | 7.4 m |
| `twigReachM` 0.1 | 31 % | 71,461 | 6.6 m |
| `twigReachM` 3 | 24 %, wiry | 71,461 | 8.3 m |

The top of the crown is not at the same height in all of them, so part of the difference is sky above the crown: read the
numbers with the pictures.

- **It is the twigs.** Without a single leaf the bare twigs still hide 72 % of the sky.
- **Not the leaflets.** The leaf area of a shoot is shared out among them, so more leaflets only means fewer leaves.
- **It opens with parameters:** more leaf area per fine shoot, which means fewer twigs, on shorter twigs. Now
  `fineShootLeafM2` 0.03, `twigReachM` 0.5, `twigForkProb` 0.15. No engine change is needed for the openness.
- **Engine fault found:** `/canopy/cauline` between 0 and 1 does nothing on a grown tree. `docs/parameters.md` says each run of
  a twig keeps its leaves by a draw; `foliage/plan.rs` (`cauline` in the planned path) does that, but
  `foliage/plan/carried.rs:101` only asks whether it is 0. It would be the row that sets tufts apart from each other.

## 22 Common hawthorn

- As sold, age 25, in flower on 20 May: 5.2, 5.3, 5.3 and 5.1 m high, trunk 13 to 14 cm; today 4.2 m with many stems from the
  ground. Cited: 4 to 8 m high, full size after 10 to 20 years (RHS,
  https://www.rhs.org.uk/plants/4775/crataegus-monogyna/details).
- Same size as the photograph: "Lone hawthorn" is about 5.4 m high with a trunk of about 34 cm, read from the person seated
  beside it. Ours comes nearest at 200 years: 5.7 to 6.3 m and 29 to 31 cm. The photograph is from July, ours is in flower.
- The owner's words "it forks slightly above the ground not on the ground" are read as the real plant: one short trunk,
  first fork at 0.5 to 0.8 m at the age sold.
- Not reached: the photographed sprays of blossom crowd along some shoots and leave others green. Tried: `axillaryShare` 1
  with `lateralFlowering` 0.03, 0.012 and 0.005, and 0.5 with 0.012. The flowers get fewer and stay evenly spread. The wind has
  shaped the photographed tree, ours is not. Some low limbs of the old tree curl like wire. No thorns.
- No photograph of known size was found for the age sold.
- Photographs, Wikimedia Commons: "Lone hawthorn - geograph.org.uk - 1386386.jpg" (Roger Smith, CC BY-SA 2.0); flowers "Gibberd
  Garden Crataegus Monogyna Hawthorn blossom Harlow Essex England.jpg" (Acabashi, CC BY-SA 4.0), size unknown, for form only.

## 185 Teak

Four pairs, each at its own stage.

| Photograph | Its size | How known | Ours |
|---|---|---|---|
| Keanae, Maui, 2003 | trunk about 42 cm | person beside it, 134 pixels to the metre | 65 years: 17.5 to 21.9 m, 45 to 50 cm |
| Plantation in Kerala, 2018 | 73 years | sign on the tree, "1945" | 73 years: 19.2 to 24.0 m, 50 to 57 cm |
| Cairns Botanic Gardens, 2024 | trunk about 1.06 m, more than 16 m high | walkers behind it, scaled by the horizon | 140 years: 29.3 to 31.0 m, 97 to 115 cm |
| Kannimara teak | 41.8 m, girth 7.24 m = 2.30 m, about 500 years | Wikipedia, "Kannimara Teak" | 300 years: 34.6 to 35.2 m, 2.02 to 2.39 m |

Growth by age, three seeds, against cited stands:

| Age | Ours, height | Ours, trunk | Cited trunk (poor to good site) | Cited height |
|---|---|---|---|---|
| 10 | 4.4 to 4.7 m | 7 cm | 7 to 30 cm | 15 m (El Salvador), 19 m (Costa Rica) |
| 20 | 6.4 to 8.2 m | 13 to 14 cm | 13 to 44 cm | 21 m at 18 to 20 years (Java) |
| 40 | 10.4 to 15.0 m | 27 to 28 cm | 19 to 48 cm | |
| 60 | 15.9 to 20.6 m | 41 to 45 cm | 24 to 61 cm | 22 m (Betul, about 60 years) |
| 84 | 22.1 to 26.1 m | 57 to 66 cm | | 31 m (Java) |
| 200 | 32.6 to 34.2 m | 1.39 to 1.65 m | | |
| 300 | 34.6 to 35.2 m | 2.02 to 2.39 m | | |
| 500 | 35.0 to 35.6 m | 2.78 to 3.27 m | | 41.8 m, 2.30 m (Kannimara) |

Trunks: FAO, AC773E, table 1, https://www.fao.org/4/AC773E/ac773e08.htm. Heights: FAO y7205e tables 7 and 9,
https://www.fao.org/4/y7205e/y7205e07.htm; JIRCAS, https://www.jircas.go.jp/sites/default/files/publication/jarq/32-1-065-077_0.pdf;
AsiaFlux, https://asiaflux.nies.go.jp/site-info/BFT.html. The cited trees stand in plantations or forest, ours stands alone.

- **Findings.** The trunk is inside the cited range from 10 to 60 years. The young tree is far too short: a third of the cited
  height at 20 years. The old tree stops at 35 m where the giant has 42 m, and passes its trunk 200 years too early.
- **The crown was my mistake, not a limit of carbon.** `crownClearFrac` 0.55 with strength 9 stripped the lower crown. With
  0.38 and 5.5 the 65-year tree is as high as before and full, and it grows a rounded crown by 140 years.
- **Not reached:** the giant. Its trunk is a straight column, ours has a swollen foot, bends, and its bark is stretched. At
  140 years the lower limbs are still too thin and bare, and the crown is wider and thinner than at Cairns. No flowers.
- **Wood rows, what was read.** Teak and rubber carry the wood rows of the shipped Oregon white oak, apart from density.
  - Moved: `moeGpa` 8.6 to 9.4. Teak, green, 9,400 MPa: Wood Handbook, FPL-GTR-190 (2010), table 5-5a. Effect small.
  - Not moved, `workingStressMpa`. The same table gives a green bending strength of 80 MPa for teak. No file says how the
    working stress follows from it. White oak has 57 MPa there (another oak than ours) for our 12.7, which would give teak
    about 18: 0.8 m more height and a quarter more leaves in the trial.
  - Not moved, `pMax`. Betul, a forest of mostly teak, takes up 6.91 g of carbon per m2 and day, 2.52 kg a year (Deb Burman
    and others, preprint, https://doi.org/10.5194/egusphere-2026-3597, section 3.2.2). Its leaf area index is given as "-3.5"
    (AsiaFlux). Turned back through our light equation this is a `pMax` of 0.90; with the 3.0 of the teak plantation at Mae Moh
    (Igarashi, thesis, chapter 2.3) it is 1.02. Ours is 0.515. But 1.02 gives a trunk of 43 cm at 20 years and 1.49 m at 60,
    more than twice the best cited site; 0.65 gives 20 and 65 cm, near the good sites. The two kinds of source
    disagree, so the row waits for a decision.
  - Rubber: a review of 58 papers gives 23.0 t of carbon per hectare and year (https://www.mdpi.com/1999-4907/17/6/653), but
    no leaf area index was read, and rubber is not in table 5-5a. Nothing moved.
- Photographs, Wikimedia Commons: "Starr 030807-0063 Tectona grandis.jpg" (Forest & Kim Starr, CC BY 3.0); "Teak plantation in
  Kerala.jpg" (Anand.osuri, CC BY-SA 4.0); "Cairns Botanic Gardens SF19.jpg" (Steve Fitzgerald, CC BY-SA 4.0); "Kannimara Teak –
  showing its height.jpg" (Thankachan Nellikkunnel, CC BY-SA 4.0).
