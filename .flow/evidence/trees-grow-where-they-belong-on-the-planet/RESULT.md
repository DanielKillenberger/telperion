# Which tree grows where on mote's planet

22 Dec 2026. Branch `prototype/trees-where-they-belong`, code in `crates/telperion-core/examples/belong/`. Processor only; no graphics card was used.

## In short

The belts come out by themselves from each species' tolerances: oak, maple and beech in the lowland, then Scots pine, then spruce, then bare ground, then snow. No species is named in the rule.

- Trees stand on 21.6 % of the planet. On another 18.6 % trees could grow and none of ours fits, nearly all of it near the equator.
- Of 29 real places the rule names the right forest at 20, half right at 3, wrong at 5. One could not be confirmed.
- **The misses share a pattern.** Scots pine loses to beech and spruce where it really rules. The rule knows nothing of poor soil or fire, which are what keep pine there.
- One square kilometre is a list of 29,714 trees in 15 s, the same on every run.

| | |
|---|---|
| R1 tolerances with sources | done; 5 values not found, marked |
| R2 climate that agrees with mote | done; snow agrees on 95 % of the planet |
| R3 maps and profile | done |
| R4 real places | done; misses below |
| R5 list of trees | done; not yet drawn by a renderer |
| R6 gaps | done; library species unchecked, as told |

## R3 The maps

![The planet](planet.png)

![One mountain range](mountain-range.png)

![The way up one mountain](mountain.png)

![One square kilometre](square-kilometre.png)

![The tree line](tree-line.png)

On this mountain (36 degrees north, 82 degrees east) beech, oak, birch and some maple hold the ground up to about 1,150 m, Scots pine to about 1,450 m, spruce with pine to the last trees at 1,690 m. Then 1,270 m of bare cold ground, then snow from 2,960 m.

What looks wrong or needs care:

- **Colours show only the commonest tree.** In the range map the straight borders between beech and oak are places where both hold about 43 % and a small change in rain tips it. They follow mote's own dryness field, which is that smooth over 60 km.
- The planet map is speckled because it asks one point every 37 km and mountains are smaller than that.
- **The first pictures I sent were mirrored**, east for west. They are right now, and a test holds it.

## R1 What each species stands

The full table is `crates/telperion-core/examples/belong/species.csv`: one number a line, each with its source and a note. Two columns of numbers per limit: where the species is gone, and where it is at home. Between them it thins out smoothly.

| | Coldest month, C | | Warmest month, C | Warmth of the year, day-degrees over 5 C | Soil water left in the growing season | Bears shade, 1 to 5 |
|---|---|---|---|---|---|---|
| | too cold: gone / at home | too mild: gone / at home | too hot: gone / at home | gone / at home | gone / at home | |
| European beech | -5.7 / -4.5 | 6.8 / 5.4 | 22.9 / 21.7 | 905 / 1172 | 0.32 / 0.36 | 4.56 |
| Norway spruce | -20.4 / -18.7 | -0.8 / -2.5 | 19.2 / 18.7 | 350 / 534 | 0.40 / 0.43 | 4.45 |
| Scots pine | -40.9 / -35.1 | 0.9 / -1.2 | 21.4 / 20.0 | 375 / 543 | 0.32 / 0.37 | 1.67 |
| Silver birch | -41.7 / -36.4 | 5.3 / 0.9 | 25.1 / 23.0 | 121 / 423 | 0.22 / 0.33 | 2.03 |
| Oregon white oak | -3.3 / -0.1 | 7.3 / 6.2 | 25.4 / 23.3 | 960 / 1267 | 0.20 / 0.26 | 2.40 |
| Japanese maple | -2.3 / -0.9 | 8.7 / 7.2 | none known | 2095 / 2315 | 0.43 / 0.48 | 4.19 |
| Date palm | 7.4 / 13.6 | none known | none known | 1000 over 18 C / 1220 | rain 100 to 400 mm, best 200 to 300 | not found |

Yoshino cherry and weeping willow are marked as planted and never sown; a test holds it.

- **Not found, so marked:** rooting depth of beech and of Japanese maple, life span of Japanese maple, shade and wet-soil tolerance of the date palm. For the first three the middle of the other species stands in; the palm is taken as fully light-seeking and not held back by wet soil.
- **How the limits were read.** For the five species with a drawn range map, the map was laid over real climate records. 1 in 100 places of the range lies beyond "gone", 5 in 100 beyond "at home". So these are the limits of where the tree grows today, with its rivals about, not of what it could survive.
- **Japanese maple rests on two Japanese weather stations** and is the weakest row. Its drought limit is read off a line through the other species' drought scores.
- A first version took the limits of the forest model LPJ-GUESS. It named the wrong tree at 6 of the first 16 places, so it was replaced. That version is in the history at `c62d392ec`.

Sources:

- Range maps: Caudullo, Welk and San-Miguel-Ayanz 2017 (doi 10.1016/j.dib.2017.05.007) for beech, spruce, pine and birch; Little's map for the oak (github.com/wpetry/USTreeAtlas).
- Climate records: WorldClim 2.1, ten minutes.
- Shade, drought and wet-soil scores: Niinemets and Valladares 2006, appendices.
- Width of a limit where only one side is known: middle of 460 North American species, USGS Professional Paper 1650-G.
- Date palm: FAO date palm paper (Y4360E), FAO-56 for roots, FAO EcoCrop sheet 1673 for rain.
- Life span: LPJ-GUESS `europe.ins`, else Wikipedia. Height: Wikipedia. Rooting depth: USDA PLANTS. Maple: Japan Meteorological Agency normals and Japanese Wikipedia.

## R2 The climate

![Climate](climate.png)

- **Snow agrees.** Where the rule says snow lies all year and where mote draws it is the same on 94.8 % of the planet. The rule's line stands 255 m higher than mote's at the middle, more in dry ranges. No tree stands in mote's snow.
- **Dry belts agree.** Rain on level ground is 1,813 mm where mote draws no sand, 444 mm where it draws some, 173 mm where it draws more than half, 27 mm on full sand (middle values). Trees stand on 0.3 % of the planet where sand covers more than half.
- **The planet is colder than the Earth.** Its snow line at the equator lies at only 2,960 m, so level ground at the equator has a yearly mean of 17 C. There can be no hot tropics while mote's snow stays where it is.

### The climate rule

| Step | Number | Source |
|---|---|---|
| Summer warmth at which a year's snow just melts | about 1 C at 1,000 mm | Ohmura and others 1992 |
| Air cools with height | 5.6 C a km over the year | Rolland 2003 |
| and faster in warm months | 2 % for each degree | Kunkel 1989, through Gao and others 2012, table 2 |
| Year's swing, by how far inland | Conrad's index 25 where wet, 60 on sand | index: Conrad; the two values are chosen |
| Sand means dry | rain over what the air takes up: 0.65, 0.20, 0.05 | United Nations drylands classes |
| Air's thirst, soil water, snow melt | LPJ's equations | Sitch and others 2003; Kelliher and others 1995 for leaves |
| Tree line | season mean 6.4 C, 94 days | Körner 2012 |
| New openings in a forest | 1 % a year, 50 to 2,009 m2 | Runkle 1982 |
| Growth by light | two curves | JABOWA, Botkin and others 1972 |

**Chosen, not measured:** the inland values 25 and 60, the share of sunshine (0.40 wet to 0.85 desert), the cap on rain at twice what the air takes up, how fast a species fills an opening (0.1 a year), how deep a hollow must be to gather all water (2 m), and how the wet-soil score turns into a loss.

**Known to be too simple:**

- Rain does not rise with height, and there is no rain shadow.
- Rain hits its cap over much of the wet lowland. At the equator that means about 2,800 mm, which is probably too much, too evenly.
- A slope's facing changes how fast its soil dries, not how warm it is. At the tree line a study found no effect of facing (Paulsen and Körner 2001).

**The port is exact.** mote's own shader was run in a software browser and asked the same questions: 1,188 ground values differ by 0, the climate fields by less than 0.00002. Ledges and loose stones are not in the port.

## R4 The check against real places

Measured monthly climates went in; only species of the same part of the world could come out. For European places the truth is what forest inventories found within 25 km (EU-Forest, `inventory.py`).

| Place | The rule says, share of ground under crowns | Really there | |
|---|---|---|---|
| Zürich | beech 71 %, birch 6 % | beech on 65 % of plots, spruce on 64 % | right |
| Davos | spruce 68 %, pine 6 % | spruce on 90 % | right |
| Säntis summit | no trees | none | right |
| Copenhagen | beech 39 %, birch 7 % | beech on 31 %, spruce 25 % | right |
| Eugene, Oregon | oak 45 % | oak savanna with Douglas fir | right |
| Kyoto | Japanese maple 80 % | in its range, among many trees we lack | right |
| Basra | a few palms, 4 % | palms by the river | right |
| In Salah | no trees | desert | right |
| Singapore | none of ours | rainforest | right |
| Vardø | no trees | treeless | right |
| Sodankylä | spruce 60 %, pine 8 % | pine on 89 %, spruce on 49 % | half |
| Yakutsk | birch 34 % | larch, some birch, some pine | half |
| Białystok | beech 23 %, spruce 22 %, pine 8 % | pine on 83 %, birch 50 %, no beech (6 plots) | **wrong** |
| Uppsala | beech 30 %, pine 14 % | spruce on 85 %, pine 70 %, no beech | **wrong** |
| Braemar | beech 49 %, birch 21 % | pine on 85 %, no beech | **wrong** |
| Navacerrada pass | beech 31 %, birch 20 % | pine on 53 %, no beech | **wrong** |
| *Asked only after the rule was fixed:* | | | |
| Göttingen | beech 46 %, birch 10 % | beech on 84 % | right |
| Kasprowy summit | no trees | spruce ends at 1,550 m | right |
| Patscherkofel summit | no trees | none | right |
| Perm | spruce 48 %, pine 10 %, birch 8 % | spruce 35 %, birch 28 %, pine 10 % | right |
| Novosibirsk | pine 32 %, birch 18 % | birch and pine | right |
| Nuuk | no trees | none | right |
| Victoria, Canada | oak 41 % | oak and Douglas fir | right |
| Riyadh | no trees | desert | right |
| Manaus | none of ours | rainforest | right |
| Reykjavik | none of ours | downy birch scrub | right |
| Zakopane | beech 44 %, spruce 39 % | spruce on 89 %, beech on 6 % | half |
| Sendai | Japanese maple 74 % | fir and beech forest; maple not confirmed | open |
| Soria | birch 15 %, beech 13 % | pine and oak | **wrong** |

- **Only the lower 13 are a clean test.** The first 16 showed that the first tolerances were bad and led to the second. Of the clean 13, 10 are right, but 6 of those are places with no tree of ours. A named forest was right at 4 of 7.
- **Range maps, the half not used for the limits** (every second square of a chessboard). First number: the tree grows there and the rule agrees. Second: it does not, and the rule agrees. Beech 96 / 87 %, spruce 94 / 91 %, pine 92 / 80 %, birch 93 / 69 %, oak 93 / 82 %. Neighbouring squares are alike, so this flatters the rule.
- **Why it fails.** At Białystok, Uppsala and Sodankylä Scots pine is well suited and loses to shade-bearing trees: soil and fire are missing. At Braemar and Soria the climate is outside the pine's limits, because the range is mostly Siberia and its small outposts count for little. Beech is given places it has not reached, which climate alone cannot know.

## R5 One square kilometre

    cargo build --profile ci -p telperion-core --example belong
    target/ci/examples/belong stand OUT.csv 35.7977 82.22827 1000

- **29,714 trees in 15 to 19 s** on four threads of the busy desk, 58 s of processor time. Half a million seeds are each asked for their own climate and soil, which could be shared between neighbours; not tried.
- **The same every time.** Five runs gave the same file (sha256 `3ebce73be423...`). A test asks for two overlapping squares and gets the same trees in both.
- Each line: place in mote's own steps of 1/256 m, metres east and north, height of the ground, preset, seed, age, height, crown radius, how well the place suits it.
- **It keeps to the rule.** On a test square of 400 m each species covers what the rule gives it to within 8 points of a hundred.
- A second square at the tree line has 10,463 trees, in the same time.

For whoever draws it:

- **Every tree has its own seed and an age of 1 to 400 years.** The renderer will want to share trees or cap ages. Growing anything past age 80 was not measured.
- Heights and crowns come from our presets grown at six ages up to 80 (`sizes.csv`), and stay the same after that. Beech stops at 15 m where real ones reach 25 to 35 m, so birch stands over beech. That is the preset, not this rule.
- No tree stands under another's crown. Real old forest has young shade-bearers there.
- Ground heights come from 8 m cells without ledges and stones, so each tree's foot must be settled on the drawn ground.

## R6 The gaps

On 18.6 % of the planet trees could grow and none of ours fits. That is 46 % of all ground where trees could stand.

| Climate | Share of the planet | Library trees that live in nearly that climate |
|---|---|---|
| No winter, wet | 10.0 % | New Zealand pohutukawa, kauri, queen palm, traveller's palm, cockspur coral tree, silk floss tree, Moreton Bay fig |
| No winter, half dry | 3.7 % | blue jacaranda, Monterey cypress, coast redwood, olive, Tasmanian blue gum, African fever tree |
| Mild winter, wet | 1.4 % | kauri, pohutukawa, Monterey cypress, coast redwood |
| Mild winter, half dry | 1.6 % | French tamarisk, silver wattle, Tasmanian blue gum, coast redwood, Aleppo pine, cork oak |
| Cool, half dry | 1.2 % | bristlecone pine, Colorado blue spruce, Atlas cedar, ponderosa pine |
| Cold winter, dry | 0.8 % | almost none: this is larch country in Siberia, and the library has only the European and Japanese larch |

- **All of these: would fill this gap, parameters unchecked.**
- **Five trees would fill about 72 % of the gap:** pohutukawa, queen palm, Monterey cypress, blue jacaranda and French tamarisk. This counts all rain above 1,500 mm as the same. Taken strictly, few library trees live in as much as 2,800 mm, and all of them together fill only 46 %. The rain there is probably too high (R2).
- **How it was matched.** Native regions from the World Checklist of Vascular Plants, sightings there from GBIF, climate from WorldClim. A tree fits a place when 1 in 20 of its native sightings has nearly the same climate. Planted trees inside the native regions could not be told apart. Full lists in `gaps.txt`.
- **Of the 200 local entries, 130 species are further wild trees.** 49 are shrubs, herbs or climbers, 12 grow only planted, 7 we have. That sorting is mine, from general knowledge. Two of the trees had too few sightings and one is not in the checklist under its name.

## Decisions for the host

1. **Scots pine needs soil and fire.** A field for poor, sandy soil would move most of the R4 misses. mote has none; its rockiness is the nearest thing. I did not tune pine up, because that would be the special case the spec forbids.
2. **The grower needs one new input: site vigour**, the share of its yearly growth that the place allows, 0 to 1. Today it takes only age, seed and parameters. A spruce at the tree line therefore comes out as large as one in the valley. The list already carries the number in its last column, `thrives`. Nothing in the grower was changed.
3. **The equator.** Either mote's snow line rises there, or its lowland stays a cool mountain climate and needs trees such as those above.

## Not checked

- No picture of these trees on mote's ground, and nothing in motion.
- No real count of trees a hectare to compare the 297 with.
- Real rain and temperature against height on one real mountain.
- The library species themselves.

## Files

`figures.py` draws the maps. `ranges.py` reads limits off range maps and scores the chessboard. `inventory.py` asks the forest inventories. `library.py` and `gaps.py` make R6. `shader-truth.mjs` asks mote's shader. `places.csv`, `places-new.csv` and `expected-new.txt` are the real places, the last written before the rule was asked. Numbers behind the maps are in `raw/`, which is not committed.

Forest facts outside Europe: Perm from Perm University's geography journal (press.psu.ru, article 10517), Novosibirsk from One Earth's West Siberian forest page, Victoria from the British Columbia government's Garry oak sheets, Sendai from Tohoku University's plot study, Eugene, Yakutsk, the Tatra, Iceland and Greenland from Wikipedia. Kyoto, Basra, In Salah, Singapore, Riyadh, Manaus, Vardø and the summits of Säntis and Patscherkofel are general knowledge.
