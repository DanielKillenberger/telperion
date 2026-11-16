# Survey for the top-down probe: parameters, measured trees, laws, gaps

16 Nov 2026, by a reading agent for the host. Nothing was built, run or changed. This file lists what exists; it designs nothing and recommends no design.

**Tags.** [code] read in this worktree, file and line. [record] a file under `.flow/`. [source read] the source's own text was opened in this survey, by a literature sub-agent, at the URL given; spot-check a number before it reaches a table. [abstract only] an abstract, snippet or secondary quotation. [not read] the text was not opened. [arithmetic] computed here from tagged inputs. [unknown] not determined.

## 1. Parameters we have

Rows are named in `crates/telperion-space/src/species.rs` (`PaState`, lines 73-262; `Form`, 268-349; `Zone`, 383-401) and grouped in `crates/telperion-core/src/catalogue/group.rs:76-125` [code]. A preset states them per physiological age (PA) under `/space/ages/<n>/`. The ages on the shared axis are `chain.rs:12-28` [code]:

- **Oak** uses 2 trunk, 3 fork, 4 leader, 6 limb, 7 bough, 8 sprig (the young stem's laterals), 9 branch, 12 shoot, 13 twig, 14 short shoot (`oak.rs:71-81`).
- **Spruce** uses 0 seedling, 1 sapling, 2 trunk, 4 crown leader, 8 a branch's first years, 9 branch, 10 branchlet, 11 spur, 12 shoot (`spruce.rs:37-46`).

Line numbers below are in `crates/telperion-core/presets/oregon-white-oak.values` (O) and `norway-spruce.values` (S). "Kind": **M** a measured quantity a forester or flora can supply for a new species; **M?** measurable in principle, but the shipped value is an estimate; **K** an internal knob of the bottom-up rules with no measured counterpart.

| Row | Oak | Spruce | Unit | Source the preset or record gives | Kind |
|---|---|---|---|---|---|
| `inverseHeight` (O206, S183) | 1/34.8 | 1/61 | per m | Oak: potential height on a good site, Gould, Harrington and Devine 2011, checked against the text (O203-205). Spruce: a reported maximum, USDA FEIS (S180-182). The two are different kinds of measure | M |
| `form/sapwood` (O225, S194) | 4.348 = 1/0.23 | 2.778 = 1/0.36 | cm² sapwood per m² leaf | Phillips et al. 2003, Table 1, *Q. garryana* at 10 m (O213-224); McDowell et al. 2002, Table 1, 28 spruces of 7 to 31 m (S190-193) | M |
| `form/sapwoodTall`, `sapwoodFrom`, `sapwoodTo` (O227-230) | 0.622 at 25 m against 10 m | unset (1) | share; m | Phillips's second plot, 0.37 at 25 m and 250 years | M, where a source measured two sizes |
| `form/sapwoodRings` (O226, S195), `sapwoodRingsTall` (O228) | 16.0, times 1.619 at 25 m | 30 | years | Oak: Hollstein's German oak classes through Haneca et al. 2009, read secondary, "estimated for Q. garryana". Spruce: "estimated: no ring count was read" | M? |
| `form/sag` (O234, S199) | 5e-6 | 6.1e-6 | per m | 4ρg/E at green density 1,060 and 960 kg m⁻³, E 8.3 and 6.2 GPa (Lavers 1983 through Niklas and Spatz 2010, Table 1). No row holds wood density by itself | M (density and stiffness are tabulated) |
| `leafArea` per node (O192, S246) | 0.00181 at every age | 0.00020 to 0.00168 by age: 0.033565 m² per m of shoot times the internode | m² | Oak: mean of 616 *Q. robur* leaves, Visakorpi et al. 2020 (`oak.rs:137-140`). Spruce: 18 to 31 needles per cm (Bellan et al. 2019) times 13.7 mm² (Gebauer et al. 2019) (`spruce.rs:366-373`) | M |
| `leafYears` (O208, S172) | 1.0 | 5.5 | years | Flora of North America, "deciduous"; Muukkonen and Lehtonen 2004, half a cohort shed at 5.5 years, range 5.1 to 7.2 (S142-160) | M |
| `leafLife`, `budburst`, `senescence`, `colouring`, `leafFall` (O195-199) | 0.53; day 128; 264; 16; 45 | budburst 132, the rest stand-ins | years; day; days | Rötzer et al. 2004 for *Q. robur* and spruce; colouring and fall are the beech's by the centroid rule: stand-ins (O173-188) | M? |
| `elongation`, `expansion` | 14, 35 | 35, 35 | days | Dougherty et al. 1979 (white oak stand-in); Rossi et al. 2009 | M? |
| `divergence` (O191, S169) | 2.513 (2/5) | 2.4 (golden angle) | rad | Spiral sourced, "the 2/5 fraction is estimated" [record, fn-195 SOURCES.md] | M |
| `internode` × `zones/*/nodes` = yearly shoot (O189-242, S243-275) | trunk 0.32 to 0.40; leader 0.30 to 0.40; limb 0.18 to 0.25; bough 0.15 to 0.21 [arithmetic] | seedling 0.08 to 0.12; sapling 0.17 to 0.22; trunk 0.29 to 0.38; crown leader 0.21 to 0.27; branch 0.20 then 0.14 [arithmetic] | m a year | "The node counts and internode are estimated"; the oak's height checked against Kint et al. 2010 (abstract) and a Jüttner stand table; the sprig against Hibbs and Yoder's 15.7 cm a year. Spruce: "Leader growth ... estimated; gives 22 m at 80" [record, fn-195 and fn-194 SOURCES.md] | M? (height increment is measured; the node law is K) |
| `lifespan` by PA (O189, 285, 327, 388) | trunk 12, fork 2, leader 6, limb 500, bough 60, sprig 10, branch 12, twig 5, shoot 4, short 3 | seedling 2, sapling 8, trunk 35, leader 300, branch 6 then 300, branchlet 10, spur 40, shoot 2 | years | Estimated. 500 and 300 are "as long as an oak (a Norway spruce) lives", no source in the code (`oak.rs:293`, `spruce.rs:196-197`) | K, but for tree longevity (M) |
| `shedding`: years dead wood is kept (O329, S357) | limb 5, bough 4, sprig and branch 3, fine wood 2 | branch 3, branchlet and spur 1, shoot 3 | years | "estimated, an arborists' account, no measured persistence found" (`oak.rs:259-262`) | M? |
| `insertion` (O331, S313) | limb 0.5, bough 0.6, sprig 0.7, branch 1.0 | branch 1.5, branchlet 0.9 | rad from the bearer | "angles estimated (MODEL-OAK: no source gives an oak angle)"; spruce 40 to 70° from a snippet [record] | M? |
| `form/elevation`, `tropism`, `wander`, `roll`, `straightening`, `bendLength` | limb elevation 1.05, bough 0.9 | branch 1.0 (0.35 young), branchlet −1.0 | rad; per m | Estimated from stills [record] | K |
| Whorl: `zones/2/buds` and `lateral` | 3 buds; limbs at p 0.8 over 2 fork years | 5 buds at p 0.85, about 4.25 branches a whorl | count; probability | "estimated; S4 shows 3 to 4 lateral buds" [record, fn-194 SOURCES.md] | M? (branches per whorl is measured in forestry) |
| `apicalControl` (O202) | 0.45 | unset: 0.5 (`chain.rs:78`) | share | "Host values from fn-197's renders, not sourced" [record] | K |
| `shadeHazard`, `balanceHazard`, `tolerance` (O200, 207; S179, 184) | 1.0; 2.0; 0 | 0.2115; 0.4231; 0 | exponent; hazard; balance | Oak: host values, not sourced. Every other species: the oak's times (5 − T)/(5 − 2.4), T the shade-tolerance score of Niinemets and Valladares 2006; spruce T 4.45 (`tolerance.rs:1-21`, `spruce.rs:361-364`) | T is M; the hazards are K, anchored on the oak |
| `shadeSize` (O201, 348) | 1.5 trunk, 0.5 limb and bough, 1.0 fine | unset (0) | exponent | Host values | K |
| `viability`, `abortion`, `relay*`, `epitony`, `takeover`, `continuation` | limb abortion 0.15 with relay 1; bough viability 0.999 | branch viability 0.998 | probability | "Rule sourced; rate and epitony estimated" [record] | K |
| `form/primary` (O212, S261) | 0.009 trunk and limb, down to 0.0006 | 0.0025 trunk, down to 0.0004 | m radius | "Estimated from the stills" [record] | M? (twig diameter is in floras: FNA "2-4 mm", O163-165) |
| `form/dominance` (S329) | none (0) | 0.35 on branches | share | Estimated "for variety between seeds" [record] | K |
| Sleeping buds: `dormant`, `delay`, `rate` | p 0.1, 6 years, 0.04 a year | p 0.45, 1 year, 0.3 a year | | Rule sourced, values estimated or tuned to a still | K |
| Leaf blade | 100 mm × `canopy/size` 0.725 = 72.5 mm (O29, O57) | needle 18 × 1.5 mm (S36-37) | | Oak: the middle of FNA's "25-120(-140)" mm, an estimate (O53-56) | M |
| Site light (`presets/space.rs:64-66`) | extinction 0.5, sky 0.5, every preset alike | | | k 0.5 "cited from memory" [record, fn-195 SOURCES.md] | site, not species |
| `/skeleton/habit/*` (O6-18, S6-19) | apicalDominance 0.1, lateralPitch 55°, lateralsPerStation 5 | 1.0, 88°, 5 | | "calibrated against the frozen profile". Whether any stage still reads them was not checked [unknown] | K |

**What this says about the rows.**

- The rows a forester could look up for a new species, with a source behind today's value: potential height, leaf area per sapwood area, leaf or needle size, leaf lifespan, phyllotaxis, wood density and stiffness, shade-tolerance score. Seven traits.
- Measurable but shipped as estimates: yearly shoot length by axis kind, branch angle, branches per whorl, dead-branch persistence, twig radius, sapwood rings, phenology.
- No row holds: wood density alone, a height-growth rate or site quality, a crown width, a branch count, tree longevity as a trait, or specific leaf area [code].
- The oak preset is not one species. Its sapwood and height are *Q. garryana*, its leaf *Q. robur*, its phenology *Q. robur* and *Q. alba*, its sapwood rings German oak [code, O170-224].

## 2. Measured trees we already hold

"Open" is open-grown, "stand" forest-grown. Every entry is [record] unless tagged; the record that holds it is named once per block.

### Oak

| Number | Value | Trees | Source |
|---|---|---|---|
| Trunk at 1.3 m by age, open | 28 to 40 cm at 40; 56 to 79 at 80; 83 to 109 at 120; 121 to 152 at 200; 156 to 192 at 300 | *Q. robur*, Britain. A rule, not a table of trees: even rings of 3.5 to 5 mm to 70 to 100 years, then rings of constant area, 76.6 to 109.2 cm² a year | White 1998, Tables 1a and 2 (TREES-AGAINST-NATURE.md S1; OAK-SAPWOOD-BY-SIZE.md) |
| Trunk by age, woodland | 20 cm at 40, 40 at 80, 54 at 120, 96 at 300 | *Q. robur*, inside woodland | White 1998 |
| Fastest open trunk growth | 0.645 cm a year at most, peaking near 46 cm: a ceiling of 26, 52, 77, 194 cm at 40, 80, 120, 300 | *Q. garryana*, open | Gould, Marshall and Harrington 2008 (fn-341 R1-MEASURES.md) |
| Trunk and height, two stands | 23 ± 1 cm and 10 m at 40 years (1,200 a hectare); 56 ± 5 cm and 25 m at 250 years (140 a hectare) | *Q. garryana*, stand | Phillips et al. 2003, Table 1 (OAK-SAPWOOD-BY-SIZE.md) |
| Height | 14 m at 47 to 70 years, 24 m at 95 to 135; mature 15 to 27 m on 60 to 100 cm; record 36.6 m; potential 34.8 m | *Q. garryana*, forest | Stein 1990; Gould et al. 2011 (fn-341) |
| Height against trunk | "almost constant rate for trees < 30 cm DBH ... little additional height growth is predicted for trees > 60 cm" | *Q. garryana* | Gould et al. 2011 (fn-341) |
| Mean height by age, stand | class I: 15.6 m at 40, 23.8 at 80, 28.1 at 120, 34.2 at 200; class III: 8.8, 16.9, 21.8, 25.9. Ages 20 to 200 | *Q. robur/petraea*, stand yield table | Jüttner 1955 (`.flow/evidence/fn58/validation/oregon-white-oak/fixtures/ertragstafeln.md`, a transcription) |
| Mean trunk by age, stand | class I: 10.4 cm at 40, 24.0 at 80, 37.5 at 120, 63.2 at 200 | same | same |
| Trunk from height, amenity trees | DBH = exp(1.68021) × H^0.91195 × exp(0.09454), R² 0.41, n = 1,008; 95% of trees under 22 m; no ages | *Q. robur*, open (urban) | UK urban tree handbook v1.4 (TREES-AGAINST-NATURE.md S2) |
| Crown width against trunk, open | MCW ft = 3.0786 + 1.9242 D in; 75 trees, D 0.6 to 37.3 in (to 95 cm), adjusted R² 0.9633; not to be used past that D | *Q. garryana*, open | Paine and Hann 1982 (CROWN-SPREAD.md) |
| Crown radius against trunk, open | ln(cr m) = −1.4370 + 0.8157 ln(d cm), the 95% quantile; n = 4,839 | *Q. robur* | Pretzsch et al. 2015, Table 2 (fn-341) |
| Crown ratio | mean 0.80, one open oak woodland; open trees "have short boles bearing very large, crooked branches" | *Q. garryana* | Gould et al. 2008; Stein 1990 (fn-341) |
| Leaf per crown projection | 2.5 to 7.7, mean 4.4 m² per m², 14 harvested trees; stand LAI 3.9 | *Q. douglasii*, open; sessile oak stand, 45 years | Karlik 2002; Bréda et al. 2003 (LEAF-SURVEY.md) |
| Leaf per sapwood, by size | 0.23 ± 0.02 m² per cm² at 10 m, 0.37 ± 0.01 at 25 m; sapwood depth 4.3 and 4.2 cm | *Q. garryana*, stand | Phillips et al. 2003 |
| Sapwood rings by age | 16.0 under 100 years, 20.4 at 100 to 200, 25.9 over 200 | German oak, read secondary | Hollstein in Haneca et al. 2009 |
| Main branch over parent stem | 14 of 38 main branches are forks (ratio above 2/3); trees of 140 to 160 years, median trunk 53 cm; the per-branch values are in figures only | *Q. robur/petraea*, stand | Kędra 2019, preprint (DOMINANCE-SOURCES.md 1.2) |
| Branch diameters, whole crown | count by 1 cm class scales at −2.41, −2.37, −2.44 (−2.61 with dead wood); trees over 200 years, 65 to 95 cm, over 25 m | *Q. petraea*, coppice with standards | Dassot et al. 2019 (DOMINANCE-SOURCES.md 1.3) |
| Section across a junction | Leonardo exponent 1.8 to 2.3 "for a large number of species"; daughters "a little larger" than the mother | several; *Fagus crenata* | Eloy 2011; Minamino and Tateno 2014 (fn-341) |
| Shoots on a first-order branch | "proportional to the basal stem cross-sectional area of the branch" | *Q. crispula*, open, 9.6 m | Suzuki 2003 (DOMINANCE-SOURCES.md 1.4) |
| Laterals within a yearly shoot | whorl branches "approx. 60% longer" than interwhorl; 42% of whorl buds and 28% of the others form branches | *Q. petraea* | Harmer 1991 [abstract only] (DOMINANCE-SOURCES.md 2.1) |
| Young growth | saplings 15.7 cm a year; 1.3 to 4.2 m after 8 years in the field | *Q. garryana*; *Q. robur* | Hibbs and Yoder 1993 through FEIS; Kint et al. 2010 [abstract only] (fn-195 SOURCES.md) |
| Limb angle | none for any oak. Stand-in: 10 to 50°, basal slope 30.5 ± 15° | *Fagus crenata* | Minamino and Tateno 2014 (fn-341) |
| Leaf | 18.1 cm² mean of 616 leaves | *Q. robur* | Visakorpi et al. 2020 |

### Norway spruce

| Number | Value | Trees | Source |
|---|---|---|---|
| Mean height by age, stand | class I: 7.1 m at 20, 16.6 at 40, 29.7 at 80, 35.9 at 120; class III: 3.9, 9.3, 21.2, 28.2. Ages 20 to 120 only | stand yield table | Wiedemann 1936/42 (`.flow/evidence/fn58/validation/norway-spruce/fixtures/ertragstafeln.md`, a transcription) |
| Mean trunk by age, stand | class I: 15.5 cm at 40, 30.7 at 80, 44.3 at 120; class III: 10.3, 20.7, 31.2 | same | same |
| One stand | 15.3 ± 4.0 cm and 15.5 ± 3.3 m at about 36 years, 5,000 a hectare; 691 to 2,372 new shoots a tree; shoot 4.8 cm | stand | Bellan et al. 2019 (TREES-AGAINST-NATURE.md S6; LEAF-SURVEY.md) |
| Height against trunk, stand | 11.6 m at 12.6 cm; 20.3 m at 26 cm | Finnish height curve, read in a compendium | Oinas and Sikanen 2000 in Widlowski et al. 2003 (S3) |
| Amenity trees | typical 19 m and 47 cm, n = 27; no age, no equation | open (urban) | UK handbook (S2) |
| Height, loose | "75 to 100 feet tall ... may grow to 75 feet in 50 years"; up to 61 m reported in central Europe | landscape trees; a maximum | Iowa State extension (fn58 fixture); USDA FEIS |
| Leaf per tree | 87 to 174 m² at 26 cm (Burger 1941, "verified up to DBH ≈ 50 cm"); 154 m² at 26 cm (Gower et al. 1993) | stand, read in a compendium | Widlowski et al. 2003 (S3) |
| Leaf per sapwood | 0.36 m² per cm², 28 trees of 7 to 31 m | stand | McDowell et al. 2002, Table 1 |
| Needles | half a cohort shed at 5.5 years, all by 12; 23.6 needles per cm; 13.0 mm² a needle | 15th-whorl branches, Finland; a Czech stand | Muukkonen and Lehtonen 2004; Bellan et al. 2019 |
| Branch angle | 40 to 70° | not stated | a snippet [abstract only] (fn-194 SOURCES.md) |

`OLD-OAK-WOOD.md` and `DIAMETER-SCALING.md` hold censuses of today's grower and one cited statistic (Dassot's, above); they hold no other measured tree [record]. `docs/species-onboarding.md` names roles and artifacts and lists no sources [record].

### Missing from what we hold

**Oak, to 300.**
- Height by age for an open-grown oak, at any age [unknown]. The only height by age is a stand table to 200 (Jüttner) and forest ranges for *Q. garryana*.
- Trunk by age from measured open trees past White's rule. White is a growth rule with three site classes; its 200 and 300 figures are the rule run forward.
- Crown width past a trunk of 95 cm on the species' own equation; Pretzsch's fitted diameter range is not in the record [unknown].
- Crown base or crown length by age for an open tree: one stand mean (0.80).
- Total leaf of an open-grown oak at any age: only leaf per crown projection for another species.
- Limb count, limb diameter, limb length, limb angle, limb lifespan: no measured value for any oak.

**Spruce, to 300.**
- Anything past 120 years: height, trunk, crown.
- An open-grown spruce's trunk or height by age, at any age.
- Any crown width or crown radius equation; any crown base figure.
- Branches per whorl, branch diameter and angle by position, branch lifespan, dead-branch persistence: no measured value held (the whorl count rests on a photograph).
- Sapwood rings (the row is an estimate); potential height on a site (the row is a reported maximum).

## 3. Laws from the literature

Read by three literature sub-agents on 16 Nov 2026; I did not re-open the texts. They read the passages holding equations and tables, never a whole paper. Several texts were scans, so a coefficient marked "OCR" needs a second look at the page. "Any species?" asks whether the law's parameters can be measured or looked up for an arbitrary species.

### 3a. Height by age

| Law | Equation and variables | Gives the probe | Needs | Any species? |
|---|---|---|---|---|
| Chapman-Richards, dynamic form. Socha et al. 2020, Forests 11(3): 301, mdpi.com/1999-4907/11/3/301 [source read] | H1 = H0 · [(1 − exp(−b2·t1)) / (1 − exp(−b2·t0))]^b3; H in m, t in years. Oak (*Quercus* sp.) b2 0.022, b3 1.591; Norway spruce b2 0.016, b3 1.606. Stem analysis of stand trees, oak 18 to 145 years, spruce 10 to 154 | Height each year | Two fitted shape numbers per species, and one known (age, height) pair that sets the asymptote for the site | Published for main forestry species only. The asymptote is a site value, not a species trait |
| Height by age, site and density. Pretzsch, Caicoya and del Río 2025, Trees 39: 113 [source read] | h = (a·ln SI + b·ln SDI) · (1 − e^(c·age))^d. Spruce a 24.48, b −5.63, c −0.02, d 1.42; oak a 15.73, b −0.99, c −0.009, d 0.99. Dominant stand trees, 11 to 188 years, SDI 76 to 3,156 trees a hectare | Height each year, with a density term whose low end is the nearest thing to open-grown | Site index and stand density | Fitted coefficients; forestry species only |
| One-plot fit. Fekedulegn et al. 1999, Silva Fennica 33(4) [source read] | ω(t) = β0 (1 − β1 e^(−β2 t))^(1/(1−β3)); spruce β0 28.35 m, β2 0.0254; one plot, ages 20 to 64, three of four parameters not significant | Nothing beyond the two above | | |
| Oregon white oak has none. Gould, Harrington and Devine 2011 [source read] | "A height-age curve has not been developed for OWO". Its substitute is potential height against trunk diameter with a stand basal-area term: MAXHT = 114.25 ft · (1 − e^(−0.02659·SI))^2.25993 | Potential height only (the row we hold) | A Douglas-fir site index; stand basal area | No |
| Richards 1959, Chapman 1961, Pienaar and Turnbull 1973 | | | | [not read] |

### 3b. Height, crown and leaf against trunk diameter

| Law | Equation and variables | Gives the probe | Needs | Any species? |
|---|---|---|---|---|
| Crown radius, "open-grown" edge. Pretzsch et al. 2015, Urban For. Urban Green. 14: 466 [source read] | ln(cr m) = a + α ln(d cm), 95% quantile. *Picea abies* a −0.6713, α 0.5083 (n 10,775, d 2.2 to 98.9 cm, ages 16 to 283); *Q. robur* a −1.4370, α 0.8157 (n 4,839, d 3.6 to 196.1 cm, ages 16 to 220) | Crown radius from the trunk, both species | Two fitted numbers per species | The paper tabulates common European species. The edges are quantiles of mostly stand data, not measured solitary trees |
| Height, "open-grown" edge. Same paper [source read] | ln(h m) = a + α ln(d cm), 5% quantile. Spruce a −0.1753, α 0.9113; *Q. robur* a −0.5239, α 0.7163 (n 69 only) | Height from the trunk | As above | As above; the oak row rests on 69 trees |
| Maximum crown width, solitary trees. Paine and Hann 1982, OSU Res. Pap. 46 [source read] | MCW ft = a0 + a1 D in + a2 D². Oregon white oak 3.0786, 1.9242, 0.0; 75 open-grown trees, D 0.6 to 37.3 in | Crown width from the trunk | Three fitted numbers | 16 Oregon species |
| Open-grown trees in Austria. Hasenauer 1997, For. Ecol. Manage. 96 | Crown width, trunk from height, height to live crown base, for 11 species on 435 open-grown trees | Would give the spruce's crown width and crown base | | [abstract only]; no coefficient seen. Paywalled |
| Height to crown base, Oregon white oak. Gould et al. 2008 [source read] | HCB = Ht / (1 + exp(1.0579 − 0.00183 CCFL − 0.2864 ln BA)) | Nothing for a solitary tree: ln(BA) is undefined | | No |
| Elastic similarity. McMahon 1973, Science 179: 1201 [source read, equations garbled]; form printed in Niklas and Spatz 2004, PNAS 101: 15661 [source read] | L_crit = 0.79 (E/γ)^(1/3) D^(2/3) for a column, 1.24 for a cone; trees stand at about a quarter of it. Niklas and Spatz: height against D is convex and meets 2/3 only at large D | An upper bound on height from the trunk | Wood stiffness E and green density | Yes, both are tabulated. It overestimates ordinary trees' heights "by one or more orders of magnitude" |
| Metabolic scaling. West, Brown and Enquist 1999, Nature 400: 664 [source read, table partly garbled]; Enquist and Niklas 2002 [source read] | Predicted: H ∝ D^(2/3), leaf mass or crown area ∝ D², mass ∝ D^(8/3). Leaf mass against D observed 1.99 across species | Exponents with no species input | None | Yes, by construction |
| Its measured failures. Muller-Landau et al. 2006, Ecol. Lett. 9: 575 [source read]; Pretzsch and Dieler 2012, Oecologia 169: 637 [source read] | Tropical stand: H against D 0.593 (0.460 for large trees), crown area against D 1.36 (predicted 2). Stand plots: H against d 0.63 spruce (0.37 to 0.78), 0.60 sessile oak; crown cross-section against d 1.50 and 1.60 (theory 1.33). "no clear correspondence with metabolic scaling" | The size of the error in the row above | | |
| Leaf area of open-grown deciduous trees. Nowak 1996, For. Sci. 42 [source read, OCR] | ln Y = −4.3309 + 0.2942 H + 0.7312 D + 5.7217 S − 0.0148 C; Y leaf m², H crown height m, D crown diameter m, S a species shading factor (*Q. robur* 0.81), C = πD(H + D)/2; n 88, R² 0.91. Crown height 1 to 12 m, width 1 to 14 m, dbh 11 to 53 cm; no oak sampled, deciduous only | Total leaf from crown size, small trees | A shading factor per species | Deciduous only; not valid at a mature oak's size |
| Asymptotic height against D (Thomas 1996) | H = Hmax (1 − exp(−a D^b)) | | | [not read]; no temperate per-species table found |

### 3c. Pipe model, sapwood per leaf, Leonardo's rule

| Law | Equation and variables | Gives the probe | Needs | Any species? |
|---|---|---|---|---|
| Pipe model. Shinozaki, Yoda, Hozumi and Kira 1964, Jpn. J. Ecol. 14, parts I and II [source read, scan OCR] | F(z) = L · C(z): leaf amount above height z is proportional to the stem and branch cross-section at z; L is the "specific pipe length". Fails below the crown, where disused pipes of shed branches remain. Leaf and branch amounts proportional to "the cross-sectional area of the trunk at the height just below the lowest living branch" | Trunk and limb section from the leaf above; leaf of a limb from its section | One ratio per species | Measured for many species (we hold oak and spruce) |
| Where it fails. Lehnebach et al. 2018, Ann. Bot. 121 [source read] | "A_L:A_S ratios should not be considered as merely species-specific": the ratio moves with size, age, site and density; "SW area increases from the crown base to breast height"; disused pipes are not heartwood; Leonardo's rule "does not hold in general conditions" | A warning on a single constant | | |
| Whole-tree pipe model with carbon balance. Valentine and Mäkelä 2005, Tree Physiol. 25 [source read] | State: height H, crown base H_C, section at crown base A_C. W_F = ρ_F A_C; W_F ∝ L_C^z with z 1.85 for Norway spruce (2.75 Scots pine); A_t2 = A_t1 (L_C,t2 / L_C,t1)^z; dH_C/dt = S(C) dH/dt; "the growth rate of height is proportional to crown length" | Height, crown base, section at crown base and leaf per year, with no branches | About a dozen parameters, fitted from inventory data | Fitted for pine, spruce, birch; no oak. Stepped, not closed in age |
| Mäkelä's precursor, IIASA WP-85-89 [source read, OCR] | η_i A_i = W_f for stem, branches, roots; dA_i/dt = λ_i G/(φ_i ρ_i h_i) − d_i A_i − (u_i/h_i) A_i. Height growth is an input. Scots pine values only; sapwood turnover 0.01 a year marked "guess" | The form of a sapwood balance | | No values for our species |
| Leonardo's rule. Eloy 2011, PRL 107 [source read]; Bentley et al. 2013, Ecol. Lett. 16 [source read]; Minamino and Tateno 2014 [source read]; Aratsu 1998 [source read] | d^Δ = Σ d_i^Δ, Δ in 1.8 to 2.3 (cited by Eloy, not measured by him). Daughter over parent area: *Quercus gambelii* 1.05, pines 0.97 to 0.99 (9 trees, about 7,100 nodes). *Fagus crenata* 18% over, *Abies homolepis* 14% over with bark. *Q. alba* area-preserving above 5 cm | Limb sections from the trunk's at a fork | One exponent, near 2 | Yes: close to 2 on every species measured |
| Valentine 1985; Mäkelä 1986; Mäkelä 1997; Sone et al. 2009 | | | | [abstract only] or [not read] |

### 3d. Leaf by height within the crown

| Law | Equation and variables | Gives the probe | Any species? |
|---|---|---|---|
| Beta profile, Norway spruce. Sterba, Dirnberger and Ritter 2019, Forests 10(7): 570 [source read] | f(x) = x^(p−1) (1−x)^(q−1) / B(p, q), x the relative distance from the top to the crown base; mean p 1.916, q 1.450; p = 1.777 + 0.000808 LA; peak at "0.70 ± 0.18"; n 74, stands of 40 to 170 years, leaf 8 to 614 m². Age and crown length not significant | Where the spruce's leaf sits by height | Two shape numbers; fitted for spruce |
| Kantola 2008, thesis summary [source read] | No function. Spruce foliage "peaked at about 5 m from the stem apex downwards regardless of tree age or growing space" | The peak's depth, which disagrees in form with the row above | |
| Oak. Hagemeier and Leuschner 2019, Forests 10(3): 265 [source read] | Four *Q. petraea* of about 150 years; an unfitted histogram peaking near 0.78 of tree height | A single point | No fitted oak profile exists in what was read |
| Maguire and Bennett 1996; Weiskittel et al. 2009; Schreuder and Swank 1974; Mori and Hagihara 1991 | | | [abstract only] or [not read] |

### 3e. Limb-level laws

| Law | Equation and variables | Gives the probe | Any species? |
|---|---|---|---|
| Spruce, branches per yearly shoot. Colin and Houllier 1992, Ann. Sci. For. [source read, OCR] | N = AGUL^0.4634 · exp(−0.0195) · exp(−0.0057 NGU); AGUL shoot length in cm, NGU the growth unit counted from the top; median 7.6 at 1 m shoots. 117 trees, mostly 20 to 60 years | Limbs made per year from the year's height growth | Fitted for spruce |
| Spruce, branch angle. Same [source read, OCR] | Angle from the stem (°) = 24.392 + 79.298 (1 − exp(−0.031842 NGU))^(1/3) | Limb angle by depth in the crown | Fitted for spruce |
| Spruce, thickest branch. Colin and Houllier 1991 and 1992 [source read, OCR] | MAXD cm = 0.5624 + 0.1142 DBH. By depth: DBRMAX = α XR + β XR² above a break ξ, a second parabola below; ξ, α, γ linear in crown ratio, H, H/DBH; nine coefficients; 86 trees, 30 to 180 years | Limb diameter by position | Fitted for spruce |
| Spruce, crown ratio. Same [OCR, bracketing reconstructed] | CR% = 100 (0.13273 + exp(−2.2412e-4 AGE^1.5) − 5.4098e-3 H/DBH − 2.3791e-4 H²) | Crown base by age, stand trees | Check against the page before use |
| Oak, young trees. Storch 2011, Freiburg thesis [source read; forms rebuilt from coefficient tables] | 74 *Q. petraea* and *Q. robur*, 4 to 29 years, dbh 2 to 27 cm. Branch length cm = −14.204 + 10.242 AD mm (r² 0.90); branch diameter from dbh, age and angle (r² 0.66); angle (r² 0.18); crown base m = −1.761 + 1.051 H − 0.454 BHD; live branches = 2.040 + 1.095 crown length + 2.650 ir; a logistic for branch survival | Limb length from limb diameter; young-tree limb counts | To age 29 only |
| Oak crown width, woodland. Hemery, Savill and Pryor 2005 [source read] | Crown diameter m = 1.71733 + 15.6159 dbh m, n 64 | A stand counterpart to section 2's open equations | |
| Horton-Strahler ratios. Leopold 1971 [source read]; Borchert and Slade 1981 [source read]; Steingraeber and Waller 1986 [source read] | Bifurcation ratio 4.7 to 6.5 on one or two small trees; "neither constant for all trees of a given species nor within crowns"; "stepwise ratios are not constant from order to order" (9 to 12 at the finest step, about 2 higher up). Sugar maple 3.19 forest-grown, 7.05 open-grown [abstract only] | A count ratio between levels, shown not to be a constant | No oak or spruce value; no diameter ratio read |
| Mäkinen et al. 2003; Hein et al.; Nutto 1999; McMahon and Kronauer 1976; Whitney 1976 | | | [abstract only] or [not read] |

### 3f. Architectural models as a parameterisation

- **Hallé, Oldeman and Tomlinson 1978** [not read].
- **Barthélémy and Caraglio 2007**, Ann. Bot. 99: 375, PMC2802949 [source read]. A model is defined by four groups of traits, in its words:
  1. "the growth pattern, i.e. determinate vs. indeterminate growth and rhythmic vs. continuous growth";
  2. "the branching pattern, i.e. terminal vs. lateral branching vs. no branching, monopodial vs. sympodial branching, rhythmic vs. continuous vs. diffuse branching, immediate vs. delayed branching";
  3. "the morphological differentiation of axes, i.e. orthotropic vs. plagiotropic vs. axes with mixed" features;
  4. "lateral vs. terminal flowering".
- "there are apparently only 23 architectural models found in nature". Rauh: "growth and branching are rhythmic, all axes are monopodial and sexuality is lateral".
- The axis categories of a species' architectural unit are "generally small (no more than five or six…)". Reiteration: "the organism duplicates its own elementary architecture"; it builds most forest-tree crowns.
- **Does it map onto parameters?** The traits are switches and categories with no numbers. Today's rows already carry them by degree: `rhythm`, `abortion` and `relay` (monopodial against sympodial), `form/elevation` (orthotropic against plagiotropic), `flowering`, and the PA rows as axis categories [code, `species.rs:103-157`]. The review gives no measured value for any trait, and none for old-tree stages.
- The review assigns neither the oak nor the spruce to a model. Our code puts the oak on Rauh and the spruce on Massart, after Prusinkiewicz and Remphrey 2000 and a CIRAD lecture [code, `oak.rs:1-10`, `spruce.rs:1-8`]; the sub-agent could not confirm Massart for spruce from a text it opened [unknown].

### 3g. Generators and growth models: what is top down in each

| Method | Decided top down | Decided bottom up | Inputs | Direct at an age? |
|---|---|---|---|---|
| Borchert and Honda 1984, Bot. Gaz. 145 [source read] | One flux from the base, split at each fork: F_2i = F_i R_f, F_2i+1 = F_i (1 − R_f) | Which terminals fork (F above F_min) or die | Abstract, tuned | No, stepped |
| Pałubicki et al. 2009, ACM TOG 28(3) [source read] | Resource v from the base: v_m = v λQ_m / (λQ_m + (1−λ)Q_l), children summing to the parent; n = ⌊v⌋ metamers per bud | Light Q summed from the tips; shedding below a light threshold; d^n = d_1^n + d_2^n | α, λ (0.46 to 0.54), weights, a shed threshold, n of 2 to 3. Artist-tuned | No, stepped. Today's `apicalControl` is this λ [code, `species.rs:227-232`] |
| GreenLab. Yan et al. 2004; de Reffye et al. 2021, Ann. Bot. 127 [source read] | One yearly pool: Q(t) = Λ I Sp (1 − exp(−k Sf(t)/Sp)), shared by sink over demand: Δq = P(u) Q(t−1) / D(t) | Organ counts, from an automaton over physiological ages | Sinks and resistances, inverse-fitted to destructive organ-mass series; Sp "should be interpreted as an empirical parameter" | Biomass no: Q(t) needs every earlier year |
| GreenLab substructures. Cournède et al. 2006, Simulation 82 [source read] | A tree as a recursion of substructures by physiological and chronological age, "computed only once for each kind"; cost by ages squared, not by organ count | | The automaton's tables | Counts yes, by recursion over ages; no geometry |
| GreenLab, stochastic. Kang et al. 2008 [source read] | Means and variances of organ counts by compound generating functions, 0.45 s against 450 s of simulation | | As above | "the error is accumulated when computing the results from plant age 1 to n" |
| LIGNUM. Perttunen et al. 1996, Ann. Bot. 77 [source read] | Whole-tree balance P − M = iW_n + iW_o + iW_r; one scalar λ solved so that new shoots, their sapwood to the base and the roots spend it exactly | Each shoot's relative length; sapwood summed tip to base | Fitted to young Scots pine | No, stepped |
| Valentine and Mäkelä 2005; CROBAS [source read] | Everything: three state variables, no branches (section 3c) | Nothing | Inventory-fitted | No, stepped |
| Weber and Penn 1995, SIGGRAPH [source read] | Per-level value tables (nLength, nDownAngle, nRotate, nCurve, nBranches, nTaper...); length_child = length_trunk · length_child,max · ShapeRatio(...); radius_child = radius_parent (length_child / length_parent)^RatioPower | Nothing | About 10 numbers per level, by eye: "The user needs no knowledge of botany". No age, no conservation | A mature tree only |
| Prusinkiewicz et al. 2001, positional information [source read] | Functions of position along an axis set internode length, branch length and angle: "progressing from global plant characteristics specified by the user to algorithmically generated details" | | Drawn curves | No age |
| Boudon et al. 2003, bonsai [source read] | One silhouette envelope per branching system; a child's is "scaled so as to place point T on the parent silhouette" | | Drawn envelopes | No age |
| Makowski et al. 2019, ACM TOG 38 [source read] | A tree as a graph of branch modules; vigour split by the Borchert-Honda form; module shapes picked from a morphospace | Light summed up the graph | Tuned | No, stepped |
| Livny et al. 2011, texture-lobes [source read] | Skeleton and lobe hulls; patches "added until the lobe geometry is filled" | | A scanned tree | No |
| Level of detail on a finished tree. Cook et al. 2007; Neubert et al. 2011; Zhang et al. 2014 [source read] | Nothing: each prunes or redraws a fully generated tree (Cook: keep a share λ, scale area by 1/λ) | | | |
| Pirk et al. 2012 [source read] | Any age read directly: l(t) = v_g (t − t_start) | | A finished skeleton | Yes, but only by shrinking a known mature tree |
| Sievänen et al. 2008; Mäkelä 1997; Godin and Caraglio 1998; Remolar et al. 2002 | | | | [not read] or [abstract only] |

## 4. Gaps

Numbers a tree or a limb would need per year for which no law with a readable source was found.

**The tree.**
- Height by age for an open-grown tree, either species. Every height-age law read is fitted on stand dominants and needs a site index.
- Any number past about 190 years. Fitted ranges end at 145 to 188 years; the yield tables we hold end at 120 (spruce) and 200 (oak); White's rule alone reaches 300, for the trunk, by assumption of constant ring area.
- Trunk by age for an open-grown spruce.
- Crown radius or crown base by age. Every crown law runs against trunk diameter, and the two crown-base equations read are driven by stand basal area. Hasenauer 1997 would cover open-grown spruce and was not readable.
- Total leaf of an open-grown tree at a mature size. Nowak's equation stops at 53 cm and sampled no oak; the handbook tables for urban trees were not read.
- Leaf by height for an oak: one histogram of four trees.
- What a tree sheds per year, as mass or as limbs. Nothing read gives a rate.
- A crown shape function with printed parameters for oak or spruce (Purves et al. 2007's are in an appendix that was not read).

**The limb.**
- Limb count by tree age for an oak beyond age 29, and for a spruce the survival of whorl branches to an age. Only the number made per yearly shoot is given.
- Limb length by position for a spruce; limb length for a mature oak (Storch's line holds to 13 cm limbs).
- Limb diameter for an oak past a 27 cm trunk.
- Limb angle for an oak: one fit with r² 0.18 on young trees.
- Limb death age, dead-limb persistence, and the rate at which the crown base rises, for either species, open-grown.
- Leaf per limb, either species. The pipe model implies it from the limb's section; no direct measurement was read beyond Suzuki 2003's shoot count for another oak.
- Yearly extension of a limb against its length or the tree's size (also missing in CROWN-SPREAD.md 4e) [record].

**The method.**
- No published method draws children so that their leaf, length or count sum to a total decided beforehand for the parent. Exact sums exist only for a flux recomputed each year (Borchert-Honda, Pałubicki, Makowski, GreenLab) or by solving one scalar (LIGNUM).
- No published method makes detail only where a camera looks while keeping the far view unchanged; every level-of-detail method read starts from the full tree.
- No whole-tree model read is closed-form in age. The nearest are GreenLab's substructure counts and Pirk et al.'s replay of a finished skeleton.

## Contradictions with a ruling, listed and not resolved

1. **R3 against the sources.** The probe's numbers are to answer to measured trees, open-grown to 300. For height by age no such tree is held or was found; the only laws are stand curves with a site parameter.
2. **"No value without a source" against today's rows.** Yearly shoot lengths, lifespans, angles, whorl counts and every light-response row are estimates tuned on stills or on renders of today's grower [record, fn-195 and fn-194 SOURCES.md]. A law that took them as parameters would inherit values fitted to today's output, which R2 excludes unless each is listed as an estimate.
3. **"Nothing per species" against fitted coefficients.** The branch laws that exist (Colin and Houllier, Storch) and the height curves are regressions with coefficients per species, not traits. A new species has them only if a forester fitted them; a made-up parameter set has no meaning for them.
4. **The oak is three species.** Trunk by age is *Q. robur* (White), height and sapwood *Q. garryana*, branch statistics *Q. petraea*. A check against "the oak" mixes them.
5. **`tolerance.rs` anchors every species' light response on the oak's host-chosen values** [code, `tolerance.rs:1-21`]. It is today's grower and outside the probe, but it is a species used as a reference.
6. **Hand-tuned inputs in the graphics literature.** Weber and Penn's tables, Pałubicki's λ and thresholds and Makowski's modules are set by eye, against the 9 Nov 2026 ruling on hand-tuned rules.
7. **Stepping.** Every sourced growth model read computes year t from year t − 1. The 15 Nov 2026 ruling names direct lookup by age as the ideal and R4 asks that year y equal year T cut back; none of the models read gives either as published.
