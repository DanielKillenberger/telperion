# Dead branches: the paper before the build (29 Dec 2026)

Approved on 29 Dec 2026 by the host, who runs the build. What was decided beyond it is in the spec's Decision Context. Written before any product code was changed.

## 1. Survey (R1)

Only the Wood Handbook table was read at its source. Everything else is known from excerpts a web search returned, mostly of abstracts; the pages refused or did not answer. No source gives years by thickness for a named species.

| Wood | What is said | Source, and how it was read |
|---|---|---|
| Douglas fir | Attached dead branches lose 4.34 % of their mass a year; they were rated in five decay classes, whose criteria were not seen | Ishii and Kadotani 2006, Can. J. For. Res. 36, 378-389; abstract in excerpt |
| Scots pine | Branches die about 7 years after they stop growing; over 40 years pass from death until the stem has grown over them. That bounds how long they stay, it does not measure it | Mäkinen 1999, Can. J. For. Res. 29, 585-594; abstract in excerpt |
| Scots pine, whole dead trees | Bark and fine branches fall off, then the wood turns silver grey; this may take decades | Kelo study, Forest Ecosystems 4:12, 2017; excerpt |
| A pine forest | Leaving out attached dead branches understates branch turnover by 38 %; the lag from death to fall can be decades in some species | Lim et al. 2024, PNAS 121(42) e2401035121; abstract and excerpt |
| Oak, young | Branches die early and are shed slowly; beech the other way round | Self-pruning models for young *Quercus robur* and *Fagus sylvatica*, Antwerp repository irua/95544; abstract in excerpt. A 2021 review excerpt says the opposite: dead oak branches break off soon |
| Eucalypts | *E. nitens* and *E. globulus* shed dead branches poorly in plantations; *E. pilularis* keeps more small dead ones than *E. grandis* | Excerpts. Nothing found on the ghost gum |
| Larch | Dead branches persist with age, no years given | NC State Extension; excerpt |
| Ponderosa pine, western red cedar | No figure found for branches. Dead tops are common on old cedars | Oregon Department of Forestry; excerpt |
| Decay resistance of heartwood | Resistant: western red cedar, white oaks. Moderate: western larch, Douglas fir. Slight or none: other pines, spruces, beech, birches | [Wood Handbook 2010, Table 14-1](https://ww2.arb.ca.gov/sites/default/files/barcu/regact/2014/capandtradeprf14/usfswoodhandbook2010.pdf); table read |

The last row cannot set the parameter. It puts pines in the lowest class, and pines are the trees known for keeping dead branches.

Photographs, seen as thumbnails: ghost gum, thin dark dead limbs inside the living crown (Trephina Gorge 06); Scots pine, pale bare tops with broken ends (iNaturalist 49151846).

## 2. The code today

- **Death.** `run_pass2b_turnover` (pass2.rs) ends a side limb after two years in debt with all it carries. `is_main` is spared, so the leader never dies this way. A lean year can take more; none did in the twelve sweep runs.
- **Removal.** `compact_dead` (engine.rs, arena.rs) drops the segments the same year and renumbers segments, cohorts, storage, scars, trims, saw faces, rings and twig ends.
- **What relies on it.** Light comes from leaves only; living wood casts no shade on the crown either. Sap, debt and stocks skip what is not alive. Random draws go by key, not by number. A cut in the grower tests living segments only.
- **`Tree::dead`** is a list of node ranges, set when old leaf bases, loose fibre and frond axes are hung on the finished tree. It reaches the surface, the coarser steps, the packets and the shaders, and does one thing: dead wood never takes a young shoot's colour. The wind does not read it. The exporter does not read it. No reader was found in the Unreal plugin.

## 3. The law

One row, years that a centimetre of dead wood's thickness stays up: a piece `d` cm thick, dead `t` full years, stands while `t + 1 < row x d`, and falls with whatever bore it.

- Reason: decay works inward from the surface at a steady pace, and a limb built to one working stress breaks when the same share of its radius is gone. Both give a time in proportion to thickness. This is our reasoning; no source found states it.
- At nought nothing stands, so today's tree is unchanged to the byte.
- A 2 mm twig goes within the first year at any value up to 5, so fine twigs need no rule of their own.
- Fallen wood is dropped every year, which bounds the store on a tree of any age.
- Dead limbs are kept in a list of their own beside the living segments, each held in its bearer's frame, as scars are. Light, sap, debt and numbering then never see them, and the living tree is the same at every value.
- Value: Douglas fir's 4.34 % a year matches 4 to 8 years a centimetre on our 80-year Douglas fir (4.8 % and 3.2 %). The paper's trees were 450 years old, so this is a rough anchor.

**Dying back over years is another law.** It is about leaf lost while a limb is still alive and in debt. This row settles only that spec's R5, how long the bare stub stays.

## 4. The look

- Bare wood: the sapwood and heartwood colours that cut wood already uses.
- Bark lost: by the share of its standing time a piece has used up. No row.
- Grey: weathering of bare wood, the same for all woods, so a constant and no row.
- Broken end: where the standing part stops.
- The shaders get only one bit for dead. They need the share used up, which touches the packet and the wood shaders.

## 5. Counts

Throwaway hook, one run each; years a centimetre across. "Thick" is 4 cm or more at the foot, dying a year over the last 30 years.

| Tree, age, seed | Thick limbs dying a year | Segments standing at 2 | at 4 | at 8 | Share of living segments at 4 | Thick limbs standing at 4 |
|---|---|---|---|---|---|---|
| Scots pine 150, 1 | 2.6 | 1,836 | 3,625 | 7,115 | 37 % | not counted |
| Scots pine 150, 2 | 1.6 | 301 | 1,222 | 3,440 | 13 % | 57 |
| Scots pine 250, 1 | 0 | 0 | 5 | 315 | 0.1 % | 1 |
| Oregon oak 120, 1 | 0.1 | 16 | 48 | not kept | 0.3 % | not counted |
| Oregon oak 200, 1 | 1.9 | 3,467 | 5,674 | 8,101 | 17 % | 72 |
| Oregon oak 200, 2 | 1.3 | 2,841 | 5,447 | 7,799 | 15 % | 49 |
| English oak 100, 1 | 0.9 | 1,460 | 2,998 | 6,068 | 11 % | 17 |
| Ghost gum 60, 1 | 0.4 | 179 | 391 | 695 | 12 % | 9 |
| Ghost gum 60, 2 | 0.2 | 76 | 238 | 518 | 8 % | 4 |
| Western red cedar 80, 1 | 1.4 | 1,531 | 3,806 | 8,354 | 7 % | 25 |
| Western red cedar 80, 2 | 0.4 | 631 | 1,545 | 3,582 | 3 % | 6 |
| Douglas fir 80, 1 | 0.2 | 214 | 760 | 1,780 | 2 % | 5 |
| Norway spruce 150, 1 | 0 | 247 | 577 | 1,163 | 0.4 % | 0 |
| European beech 200, 1 | 0 | 0 | 0 | 0 | 0 % | 0 |

- **Memory** at 4: at most 1.2 MB, at an assumed 208 bytes a segment. At 8: 1.7 MB.
- **Drawn nodes** at 4, estimated at 1.0 to 1.3 a segment: about 1.3 % more on the oak of 200, 0.3 % on the cedar, 4 to 13 % on the pine.
- **Seconds** were not measured. Growth takes most of a build, and dead wood takes no part in it.

It is affordable. Three things do not come out right by this row alone:

1. **Old trees that lose nothing.** The pine of 250 and the beech of 200 gave up no thick limb in 30 years, so they stay tidy.
2. **No dead tops.** The leader is spared, so the cedar's spike top cannot appear.
3. **Very thick limbs.** The oak drops limbs up to 46 cm. At 4 years a centimetre one would stand for 180 years, and dead wood reaches 12 % of the oak's living wood by volume.

Larch and ponderosa pine were not measured: they have no finished recipe yet.

## 6. Pull requests

1. **Dead limbs stand and fall.** The row, the store, the drawn wood in `Tree::dead`, year by year, cuts in the grower. At nought equal to the byte.
2. **They look dead.** The share used up through packet and shaders, in Studio, three.js, Unreal and the export.
3. **They move as dead wood.** No leaf drag; pushing and breaking still work.
4. **Values and pictures** for the four species of R8.
