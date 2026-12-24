# Ten pilot species, refitted with parameters only

Values are in `../the-library-opens-with-over-two-hundred-species/changes.json`. Every picture of ours says age, height and
trunk thickness at 1.3 m; the figure is 1.75 m tall and stands at the trunk's own distance. A photograph is set beside our
whole tree or trunk only when its size or age is known, and then ours is drawn with the photographer's camera as read from
the picture. Sizes read from a person carry about 15 % of error.

Large pictures: `<index>-pairs.tsv` lists, one line for each photograph, the photograph, today's still, the new stills and their
captions. The files lie on the MacBook under `/tmp/sp3/large/`, 1200 pixels or more on the long side unless the note says so.

`/material/barkMoss`, one reason each: acacia 0, dry savanna; ghost gum 0, dry inland and the bark sheds; crape myrtle 0.1, sunny
gardens and the bark sheds; teak 0.1, months of dry season; hawthorn 0.5, damp hedges; lime 0.5, damp woods and parks; frangipani 0.1, sunny places with a dry season;
rubber 0.4, damp tropical lowland, and the photographed trunk has moss at its foot. The sheets
of acacia and teak were drawn before this and still show the older amount.

One `/traits/wood` row was moved: teak's `moeGpa`, with its source below.

**Trunk thickness, corrected on 24 December.** `species_measure` gives the grown wood and leaves out the widening of the foot that the
renderer draws on top (`flareRadius`, root plate). With a flare that reaches high, the drawn trunk at 1.3 m is thicker than the number:
teak 57 cm where the sheet said 47. Every thickness in the sheets, in the pair lists and in the tables below that say "drawn" is now the girth
of the drawn surface at 1.3 m, divided by pi, as with a tape round a tree. `drawn-trunk-measure.py` holds the code. Cited thicknesses
are measured on whole trunks, so the drawn number is the one to compare.

What sets the taper of a trunk below its first limb: `/surface/flareRadius` with `/surface/flareFalloff`, a widening of the
foot. The growth itself keeps the section constant there (area follows the shoots above, or the wind and weight load
against `/traits/wood/workingStressMpa`), so there is no growth row for it.

## 66 Umbrella thorn acacia

- As sold, age 60: 9.4, 7.2, 8.6 and 7.3 m high, trunk 37 to 44 cm drawn; today 8.8 m, 34 cm. Cited: 5 to 20 m high, 8 to 13 m wide in
  cultivation (SANBI, https://pza.sanbi.org/node/9642); no source gives a height for an age.
- Same size as the photograph: the tree in Qatar is about 14 m high and 20 m wide, read from the people seated under it
  (0.9 m each, 40 pixels to the metre). Ours reaches that at 150 years: 12.7 to 13.8 m high, 20 to 23 m wide. The values
  sent before never passed 8.4 m up to age 120, and today's values give 9.3 m at 150.
- Not reached: that tree splits into several thick stems near the ground, ours has one trunk of 91 to 104 cm drawn. At 150 years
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

- As sold, age 25, in flower on 20 May: 5.2, 5.3, 5.3 and 5.1 m high, trunk 14 to 15 cm drawn, seed 4 forks at 1.3 m; today 4.2 m with many stems from the
  ground. Cited: 4 to 8 m high, full size after 10 to 20 years (RHS,
  https://www.rhs.org.uk/plants/4775/crataegus-monogyna/details).
- Same size as the photograph: "Lone hawthorn" is about 5.4 m high with a trunk of about 34 cm, read from the person seated
  beside it. Ours comes nearest at 200 years: 5.7 to 6.3 m and 30 to 33 cm drawn. The photograph is from July, ours is in flower.
- The owner's words "it forks slightly above the ground not on the ground" are read as the real plant: one short trunk,
  first fork at 0.5 to 0.8 m at the age sold.
- Not reached: the photographed sprays of blossom crowd along some shoots and leave others green. Tried: `axillaryShare` 1
  with `lateralFlowering` 0.03, 0.012 and 0.005, and 0.5 with 0.012. The flowers get fewer and stay evenly spread. The wind has
  shaped the photographed tree, ours is not. Some low limbs of the old tree curl like wire. No thorns.
- No photograph of known size was found for the age sold.
- Photographs, Wikimedia Commons: "Lone hawthorn - geograph.org.uk - 1386386.jpg" (Roger Smith, CC BY-SA 2.0); flowers "Gibberd
  Garden Crataegus Monogyna Hawthorn blossom Harlow Essex England.jpg" (Acabashi, CC BY-SA 4.0), size unknown, for form only.

## 185 Teak

Four photographs, each at its own stage, and both ages of sale. Thickness drawn, with the flare offered as an option below.

| Photograph | Its size | How known | Ours |
|---|---|---|---|
| Keanae, Maui, 2003, whole and foot | trunk about 42 cm | person beside it, 134 pixels to the metre | 52 years: 14.3 to 18.1 m, 40 to 43 cm |
| Plantation in Kerala, 2018 | 73 years | sign on the tree, "1945" | 73 years: 19.2 to 24.0 m, 59 to 67 cm |
| Cairns Botanic Gardens, 2024 | trunk about 1.06 m, more than 16 m high | walkers behind it, scaled by the horizon | 120 years: 27.4 to 29.9 m, 101 to 120 cm |
| Kannimara teak | 41.8 m, girth 7.24 m = 2.30 m, about 500 years | Wikipedia, "Kannimara Teak" | 255 years: 34.3 to 34.9 m, 2.27 to 2.68 m |

Growth by age, three seeds, against cited stands (drawn with the option's flare; the flare as sent is 1 cm thicker at 60 years and 15 cm at 140, seed 1):

| Age | Ours, height | Ours, trunk drawn | Cited trunk (poor to good site) | Cited height |
|---|---|---|---|---|
| 10 | 4.4 to 4.7 m | 7 cm | 7 to 30 cm | 15 m (El Salvador), 19 m (Costa Rica) |
| 20 | 6.4 to 8.2 m | 14 to 15 cm | 13 to 44 cm | 21 m at 18 to 20 years (Java) |
| 40 | 10.4 to 15.0 m | 29 to 31 cm | 19 to 48 cm | |
| 60 | 15.9 to 20.6 m | 48 to 52 cm | 24 to 61 cm | 22 m (Betul, about 60 years) |
| 84 | 22.1 to 26.1 m | 68 to 79 cm | | 31 m (Java) |
| 200 | 32.6 to 34.2 m | 1.77 to 2.09 m | | |
| 300 | 34.6 to 35.2 m | 2.63 to 3.11 m | | |
| 500 | 35.0 to 35.6 m | 3.70 to 4.34 m | | 41.8 m, 2.30 m (Kannimara) |

Trunks: FAO, AC773E, table 1, https://www.fao.org/4/AC773E/ac773e08.htm. Heights: FAO y7205e tables 7 and 9,
https://www.fao.org/4/y7205e/y7205e07.htm; JIRCAS, https://www.jircas.go.jp/sites/default/files/publication/jarq/32-1-065-077_0.pdf;
AsiaFlux, https://asiaflux.nies.go.jp/site-info/BFT.html. The cited trees stand in plantations or forest, ours stands alone.

- **Findings.** The trunk is inside the cited range from 10 to 60 years. The young tree is far too short: a third of the cited
  height at 20 years. The old tree stops at 35 m where the giant has 42 m, and passes its trunk 250 years too early.
- **The crown was my mistake, not a limit of carbon.** `crownClearFrac` 0.55 with strength 9 stripped the lower crown. With
  0.38 and 5.5 the 65-year tree is as high as before and full, and it grows a rounded crown by 140 years.
- **Not reached:** the giant. Its trunk is a straight column, ours has a swollen foot and bends. At
  120 years the lower limbs are still too thin and bare, and the crown is wider and thinner than at Cairns. No flowers.
- **Option, not put into the values: the photographed taper.** The verdict on teak and its age of sale is open, so `changes.json` keeps the
  flare sent before. Sheet and pair list show the library today, the pilot as sent and the option, at 60 and at 140 years too. The option is
  `/surface/flareRadius` 1.8, `/surface/flareFalloff` 0.09, `/traits/roots/plate` 0.4. Read from the Keanae photograph, in pixels at the foot, at 1.3 m and at about 4 m: 82, 62, 48, so
  1.3 and 1.7. Trunk of ours drawn at the foot, at 1.3 m and at 4 m, seed 1, 55 years unless noted:

  | `flareRadius`, `flareFalloff`, `plate` | Foot, 1.3 m, 4 m | Ratios | Bark at the foot |
  |---|---|---|---|
  | 2.1, 0.15, 0.85 (sent before, 65 years) | 83, 57, 46 cm | 1.5, 1.8 | folds into ribs |
  | 2.0, 0.4, 0.25 (65 years) | 84, 76, 63 cm | 1.1, 1.3 | plain |
  | 1.25, 0.3, 0.25 | 49, 47, 40 cm | 1.0, 1.2 | plain |
  | 1.8, 0.09, 0.4 (**option**) | 60, 46, 38 cm | 1.3, 1.6 | plain, roots still show |

  2.0 with 0.4 gives the ratio of 1.2, but it widens the whole trunk: 76 cm at 1.3 m on a tree whose wood is 47 cm. The ribs come from
  the root plate: strong at 0.85, still there at 0.5 with the long flare, gone at 0.4 with the short one.
  Trunk at 1.3 m, pilot as sent against option, seed 1: 51 and 50 cm at 60 years, 142 and 127 cm at 140, 284 and 245 cm at 255.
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
    disagree. Decided: the row stays, because 0.65 would be fitted and not cited.
  - Rubber: a review of 58 papers gives 23.0 t of carbon per hectare and year (https://www.mdpi.com/1999-4907/17/6/653), but
    no leaf area index was read, and rubber is not in table 5-5a. Nothing moved.
- **Open gap: the height at 20 years.** Ours is 6.4 to 8.2 m, cited is 21 m at 18 to 20 years (Java), and 15 to 19 m at 10
  years. The trunk is right at that age (13 to 14 cm). Tried, none reaches it:

  | Tried | Height at 20 years | Trunk at 20 years |
  |---|---|---|
  | `pMax` 0.65, 0.70, 0.75, 0.80 | 9.5, 10.3, 10.8, 11.1 m | 20, 23, 28, 30 cm |
  | `pMax` 1.02 | 13.6 m | 43 cm |
  | `branchReadiness` 1.4 to 3.7, `sympodialAbort` 0 to 0.15, less crown clearing | no gain near the cited height | |

  More carbon goes mostly into the trunk. Not known: which rows hold back early height at an unchanged trunk.
- The age sold stays at 60 until the owner has seen 60 and 140.
- Photographs, Wikimedia Commons: "Starr 030807-0063 Tectona grandis.jpg" (Forest & Kim Starr, CC BY 3.0); "Teak plantation in
  Kerala.jpg" (Anand.osuri, CC BY-SA 4.0); "Cairns Botanic Gardens SF19.jpg" (Steve Fitzgerald, CC BY-SA 4.0); "Kannimara Teak –
  showing its height.jpg" (Thankachan Nellikkunnel, CC BY-SA 4.0).

## 111 Small-leaved lime

| Photograph | Its size | How known | Ours, trunk drawn |
|---|---|---|---|
| "Alte Linde", Gärtringen, 2018 | about 12.5 m, trunk 47 cm, age unknown | bench of about 1.8 m under it | 38 years: 12.3 to 13.0 m; 40, 71 and 42 cm |
| Englischer Garten, Munich, 2008 | about 22 m, 200 years | sheep at its foot (0.7 m high), age from the caption | 72 years: 18.6 to 21.3 m, 107 to 152 cm |

Growth by age, three seeds:

| Age | Ours, height | Ours, trunk drawn | Cited |
|---|---|---|---|
| 10 | 4.0 to 4.2 m | 6 to 11 cm | about 3.5 m at 11 years |
| 20 | 7.1 to 7.4 m | 16 to 31 cm | 7 m planted, 10 m in nature |
| 70 | 18.2 to 20.7 m | 103 to 146 cm | trunk 25 cm at 75 years, in forest |
| 100 | 23.1 to 24.3 m | 1.70 to 2.19 m | 20 m planted, 40 m in nature |
| 200 | 25.0 to 26.5 m | 3.16 to 3.80 m | |

Cited: Radoglou and others 2009, Die Bodenkultur 60 (3), section 5 and the part on urban trees,
https://diebodenkultur.boku.ac.at/volltexte/band-60/heft-3/radoglou.pdf. Leaf 3 to 8 cm, flowers in clusters of 5 to 11:
https://en.wikipedia.org/wiki/Tilia_cordata.

- **Changed.** Dense egg-shaped crown nearly to the ground, wide limbs, leaves without the coarse teeth that made them look
  like maple, rougher bark, more flowers.
- **Not reached: the trunk is too thick for its age**, though less than before. `apicalControl` was tried between 0.61 and 0.69, with a
  shorter flare (`flareRadius` 1.6, `flareFalloff` 0.05 in place of 1.8 and 0.1). At 70 years, seeds 1, 2 and 3, trunk drawn:

  | `apicalControl` | Trunk | Leaf area | Look |
  |---|---|---|---|
  | 0.61, old flare (sent before) | 129, 160, 131 cm | 633, 760, 642 m2 | full |
  | 0.61 | 119, 148, 121 cm | the same | full |
  | 0.64 (**taken**) | 103, 146, 107 cm | 515, 746, 540 m2 | full, a little narrower |
  | 0.65 | 96, 146, 101 cm | 469, 742, 497 m2 | thinner below |
  | 0.67 | 82, 142, 88 cm | 370, 715, 397 m2 | gaps, seed 3 like a fir |
  | 0.69 | 72, 133, 77 cm | 299, 650, 322 m2 | like a fir, seed 2 excepted |

  So 0.64 takes a fifth off the trunk of two seeds and keeps four fifths of their leaves, and at 38 years those two now stand near the
  47 cm of the photograph (40 and 42 cm). Seed 2 grows several leaders from low down and hardly reacts. No value gives a trunk fit for
  70 years with a lime's crown. The only cited figure, 25 cm at 75 years, is from a closed forest; no source was found for a free-standing lime.
- **Wood value or form row? A form row** sets how much leaf the crown carries, and the trunk follows. No wood value of lime is
  sourced, so none moved. Trial only, seed 1 at 70 years: `pMax` 0.36 in place of 0.515 gives 17.4 m and 59 cm of wood with a quarter of the
  leaves; `workingStressMpa` 17.8 in place of 12.7 gives 21.4 m and 113 cm.
- Not reached: the notch of the heart-shaped leaf base, the pale bract beside the flowers, the fine teeth of the margin (the
  blade has 26 segments, more teeth than that turn into large ones). Bark plates still stretch at the root flare.
- Photographs, Wikimedia Commons: "Alte Linde am Aidlinger Weg, Gärtringen, von Süden.jpg" (Gunnar Arndt, CC BY-SA 4.0);
  "Sheep and lime.JPG" (N p holmes, CC BY-SA 3.0). Size unknown, for form only: "Winterlinde in Siebenhöf Stamm 2015-05 NDM
  ZT-063.jpg" (Duke of W4, CC BY-SA 3.0 at), "Tilia-cordata-bark.JPG" (Sten Porse, CC BY-SA 3.0), "Atlas roslin pl Lipa
  drobnolistna 7459 8087.jpg" (Joanna Boisse, CC BY-SA 4.0).

## 71 Ghost gum

| Photograph | Its size | How known | Ours |
|---|---|---|---|
| Trephina Gorge, 2007 | 27.0 m, girth 4.43 m = 1.41 m, "over 300 years" | measured, https://dn.com.au/Big_Famous_Trees_gallery/pages/Ghost-gum-Corymbia-aparrerinja-Trephina-Gorge.html; age from the sign, https://anbg.gov.au/photo/apii/id/dig/44774 | 180 years: 24.5 to 26.0 m, 1.20 to 1.57 m drawn; today 13.3 m, 0.98 m |

The same sign gives 33 m; the measured figure is used. Ours is matched by size: at 300 years it has the same height but a trunk of 1.53 to
2.03 m, too thick. As sold, age 60: 12.6 to 15.5 m, 50 to 58 cm drawn; today 12.8 m, 51 cm. By age: 10
years 3.9 m, 20 years 6.1 to 6.7 m, 100 years 20.2 to 23.2 m and 81 to 101 cm drawn. The species grows to about 20 m, leaf 5 to 16.5 cm long
and 0.7 to 3.2 cm wide (CSIRO EUCLID). No source gives a height for a young age.

- **Changed.** Twice today's height when old, low fork with heavy white limbs, open clumps of leaves, darker leaf green, bark with a
  fine grain in place of plain white.
- **Not reached: leaves that hang.** Ours stand up like small stars. This is the engine, see "Leaves cannot hang" below.
- Not reached: the old crown still lies in flat layers and a leader stands out at the top, the real one is a round cloud. Flowers can
  hardly be seen. The peeling patches wait until after 1.0. No photograph of known size was found for the age sold.
- Photographs, Wikimedia Commons: "Trephina Gorge 05.jpg" and "06.jpg" (Prince Roy, CC BY 2.0), the originals are only 800 pixels
  long; size unknown, for form only: "Ghost gum bark.jpg", "Corymbia aparrerinja flowers.jpg" (Mark Marathon, CC BY-SA 4.0).

### Leaves cannot hang

On a grown tree these `/canopy` rows change nothing, the picture is the same file: `upward`, `outward`, `forwardLean`, `leanRise`,
`divergence`, `leafSplay`, `cauline` between 0 and 1, `size`. Tested one at a time on the ghost gum (seed 3), and `upward`, `outward`,
`forwardLean`, `leafSplay`, `divergence` also on the silver birch or the European beech. `scatter` as a control does change it.
Cause: `place_carried_sprays` (`grow/foliage_pack.rs:452`) places the leaves of every grown tree and is not given them. Its directions are
fixed: forward along the twig and up to the light. `foliage/station.rs:391-395` reads them, but grown trees do not pass there.
So no species can have hanging leaves by its values.

## 86 Crape myrtle

| Photograph | Its size | How known | Ours |
|---|---|---|---|
| In flower, Virginia, August 2016 | about 4 m, rough (3.7 to 4.4) | lens and horizon | 23 years: 4.2 to 4.6 m |
| Bare, Kula, Maui, 7 March 2011 | over 5.3 m, thickest stems about 14 cm, about 8 stems | person beside it | 40 years: 5.4 to 5.9 m, thickest stem 14 to 17 cm |

As sold, age 25: 4.5 to 4.8 m, thickest stem 8 to 9 cm; today 4.8 m and 12 cm. Full grown 6.7 to 7.2 m from 100 years on.
Cited: 3 to 9 m high, 4.5 to 7.5 m wide, several main stems (https://hgic.clemson.edu/factsheet/crape-myrtle/). No source gives a height
for an age.

- **Changed.** A vase of many pale stems from the ground in place of a small tree with flat layers; smooth bark; flowers in upright
  bunches at the ends of the shoots.
- **The flower cluster is no engine gap.** The one try worked: long stalks (`pedicel` 0.05), `spreadVariation` 1, `pedicelVariation` 0.9
  (its upper end), `scatter` 0.7, 64 florets, no yellow eye. The bunches are smaller and pinker than in the photograph and lack the
  long crinkled claw of the petal.
- Not reached: a mixed bush. Side shoots leave green poles between the stems of the old plant, where the real one is bare.
- **Measuring fault found:** `species_measure` leaves out stems that started as side shoots at the ground (`BudFate::Lateral`,
  `examples/species_metrics/mod.rs:128`). It read 9 cm where the thickest stem has 21 cm, and nothing at all for the second seed. The
  numbers here come from a private copy that cuts the drawn surface at 1.3 m; "stems" are those with at least a third of the thickest.
- Photographs, Wikimedia Commons: "2016-08-07 10 11 08 Crape Myrtle in full bloom along Tranquility Court….jpg" and "… 10 11 22 …
  blossoms….jpg" (Famartin, CC BY-SA 4.0); "Starr-110307-2285-Lagerstroemia indica-habit with Kim-Kula Botanical Garden-Maui
  (25077934565).jpg" (Forest and Kim Starr, CC BY 3.0 us); bark, size unknown: "Lagerstroemia sestri.jpg" (Fontema, CC BY-SA 3.0).

## 90 Red frangipani

| Photograph | Its size | How known | Ours |
|---|---|---|---|
| Haiku, Maui, 9 June 2009 | about 4.4 m, age unknown | bin of 1.07 m beside it, and the lens | 38 years: 4.3 to 4.5 m, thickest stem 16 to 18 cm drawn; today 7.0 m, 34 cm |

As sold, age 25: 2.8 to 3.4 m, thickest stem 8 to 10 cm; today 5.4 m, 20 cm. **Option, not put into the values: sold at 38 years** it is 4.1 to
4.5 m and 15 to 18 cm over four seeds, the size of the photographed plant. Both ages are on the sheet and in the pair list; the choice is open. By age: 10 years 1.4 to 1.6 m, 60 years 5.8 to 6.5 m, 100 years 7.8 to 8.0 m. Cited: up to
8 m high, 8 to 10 m wide (NParks, https://www.nparks.gov.sg/florafaunaweb/flora/3/0/3074). No source gives a height for an age.

The three faults of the last sheet:

| Fault | Verdict | What did it |
|---|---|---|
| Petals narrow and orange | **values** | Orange came from `bloomEyeShare` 0.22 with an orange eye, now 0, and from the colour spread between leaves, which petals share: `leafChromaVariation` 0.49 to 0.1, `hueRange` 0.025 to 0.005. `petalWidth` 0.036 at `petalLength` 0.042; darker red |
| Flowers low on the stems | **values** | They sat on small shoots of old stems. `crownClearFrac` 0.5 with `crownClearStrength` 12, `budDecayRate` 1, `budStockPerM` 30. One or two clusters still hang just below the crown of seed 3 |
| Short trunk where the plant splits at the ground | **values, for some seeds only** | `basitony` 1, `basalBudRelease` 0.6, `flareRadius` 1.25: seeds 1 and 4 now split low, seeds 2 and 3 keep about half a metre of trunk at 38 years |

On the split: 19 settings were drawn (`basitony` 0 to 1, `basalBudRelease` 0 to 1, `basalStoolSpread` 0 to 1, `acrotonyStart` 0.2 to 0.9,
`sympodialAbort` 0 to 0.4, `basalDecumbency` 0.4, `whorlStrength`, `apicalRelaxHeightM` 0.3, clearing weak and strong). Each brings one seed
down and leaves another. The code agrees: a basal shoot starts at a place drawn per seed along the first shoot (`grow/propose.rs`, `t_att`),
4 to 36 % of its length with `basitony` 1, and which of them survive is not set by any row I found. No row says "split at the ground". Whether
that is a gap to fill or natural spread between plants is yours to judge; I do not claim it as proven.

- **Changed before.** Thick grey forking stems, bare up to a tuft of long leaves at each end, flowers at the ends.
- Not reached: the photographed plant has more and finer stems, and its leaves are a lighter green.
- Photographs, Wikimedia Commons: "Starr-090609-0346-Plumeria rubra-flowering habit-Haiku-Maui (24869864431).jpg" (Forest and Kim Starr,
  CC BY 3.0 us); flowers, size unknown, for form only: "Red frangipani or plumeria rubra.jpg" (Marisankar Mk, CC BY-SA 4.0), the original is
  1280 by 589 pixels.

## 196 Para rubber tree

| Tree | Its size | How known | Ours |
|---|---|---|---|
| Japanese Cemetery Park, Singapore, 2013 (photograph) | trunk about 85 cm, over 17 m, the top is outside the picture; age unknown | benches and lens | 58 years: 19.1 to 21.6 m, 82 to 90 cm drawn; today 16.4 m, 96 cm |
| Singapore heritage tree HT 2018-294 (figures only) | 19.6 m, girth 2.46 m = 78 cm, more than 50 years in 2018 | measured, https://heritagetrees.nparks.gov.sg/heritagetrees/ht-2018-294/ | the same: 82 to 90 cm |

The photograph looks up by 23 degrees, ours can look up by 20 at most, so the camera is nearly but not quite the same.

| Age | Ours, height | Ours, trunk drawn | Cited |
|---|---|---|---|
| 6 | 3.2 to 4.0 m | 4 to 5 cm | trunk 11 cm (girth 35.3 cm, plantation clones) |
| 10 | 5.6 to 6.1 m | 8 to 9 cm | |
| 25 | 11.6 to 13.1 m | 24 to 26 cm | |
| 45, as sold | 16.5 to 19.0 m | 57 to 62 cm; today 14.7 m, 71 cm | |
| 100 | 25.6 to 28.8 m | 1.69 to 1.93 m | 20 to 25 m planted, up to 43 m wild |

Cited: girth, Goncalves and others 1998, https://www.scielo.br/j/gmb/a/CsJvfJFdcGnfsJWshTHgJSb/?lang=en; height planted, NParks,
https://nparks.gov.sg/florafaunaweb/flora/2/9/2953; height wild, Wikipedia, "Hevea brasiliensis".

- **Changed.** The fringe of thin black twigs is gone, large three-part leaves, limbs from about 2 m up, a full crown, a foot with roots, finer bark.
- **Not reached: the leaves hang** in the photograph in layers, ours stand up. Engine, see the table below; the owner should see it after that.
- **Not reached: the young tree is too thin**, 4 to 5 cm at 6 years against 11 cm. The same gap as the teak's early height.
- Not reached: the real trunk is straighter than seeds 2 and 3, and its reddish flaky bark is only hinted at.
- Photograph, Wikimedia Commons: "Rubber tree Singapore.jpg" (ProjectManhattan, CC BY-SA 3.0).

## Leaf pose to set once the engine reads the `/canopy` rows

The pose is from the photographs, the values are what the rows should need by their description; nobody could try them yet. Start
there, draw one round, correct. Ghost gum and lime are not finished before this pass, rubber neither.

| Species | Pose in the photographs | `upward` | `outward` | `forwardLean` | `divergence` | `leafSplay` |
|---|---|---|---|---|---|---|
| 71 Ghost gum | old leaves hang straight down, both faces to the side | -1 | 0 | 0 | 137.5 | 0 |
| 196 Rubber | three leaflets hang from a long stalk, blades point down and out | -0.7 | 0.3 | 0 | 137.5 | leave |
| 111 Lime | nearly level to slightly hanging, in two rows along the twig | -0.3 | 0.3 | 0.2 | 180 | leave |
| 185 Teak | large leaves in pairs, spreading, the tips sink | -0.3 | 0.5 | 0.1 | leave | leave |
| 22 Hawthorn, 66 acacia, 86 crape myrtle | no hanging; look again only because the rows start to act | leave | leave | leave | leave | leave |
| 90 Frangipani | young leaves up, old ones level: already right, set by `rosettePitch` 40 and the spread 85 | leave | leave | leave | leave | leave |

"leave" keeps today's value. Those rows do nothing today and will begin to act with the fix, so **every** species changes its look with
it, not only these: draw all ten again. For the acacia `cauline` between 0 and 1 will also start to thin the leaves.

### A second measuring fault

`species_measure` stops with "degenerate: foliage transform" (`examples/species_metrics/mod.rs:281`) when a leaf of a tuft has shrunk to
size zero. The renderer draws the same tree without trouble. Seen on some seeds of the frangipani at 29, 42 and 60 years, never at 25.

### A third measuring fault

`dbh_m` leaves out the drawn flare, see the top of this file. The larger the flare, the larger the error: rubber as sold today 52 cm measured,
71 cm drawn. The size bar of the QA check compares this number with cited trunks, so species with a long `flareFalloff` pass it with a
trunk that looks too thick. It belongs to the same repair as the measure for many stems.
