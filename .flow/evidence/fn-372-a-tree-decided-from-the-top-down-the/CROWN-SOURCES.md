# Crown width by age, limb extension and leaf per ground for open-grown trees: sources, 16 Nov 2026

Collected for DESIGN-2.md section 5: R_max (crown radius of an old open-grown tree), r_0 (yearly outward extension of a young limb) and λ (leaf per square metre of ground the crown covers), with trunk by age as test data. This file holds the oak and the spruce and the general findings. Scots pine crown material is in `pine-traits.md`, section "Crown traits, 16 Nov 2026"; Scots pine trunk material was appended to `pine-measured.md`, which was not read.

Nothing here is a design reading. No R_max or r_0 was fitted. Each table states what a source's equation gives at an age and says where the equation is read past its stated range. Which species stands in for *Quercus robur* or *Picea abies*, and how a table becomes one trait value, is the host's call.

"Seen" tags: **source** = I read the passage or table in the cited document; **copy** = read in a third-party copy of the source's data files; **tool** = a search tool's summary of the page, which I did not see; **snippet** = search-result text only; **held** = already recorded in SURVEY.md or SOURCE-CHECK.md and not reopened; **not opened** = could not be opened (paywall, bot check or refusal), nothing was worked around.

## 1. What exists and what does not

- **No source opened gives crown width by age for *Quercus robur*, *Picea abies* or any European open-grown oak or spruce.** The one source that gives crown diameter by age for open-grown trees is the US Forest Service's Urban Tree Database. It holds no *Q. robur* and no *P. abies*. It holds thirteen other oaks, one spruce (*Picea pungens*, blue spruce) and *Pinus sylvestris*.
- **The database's trees are young.** Age is years since planting. The oldest aged tree is 74 to 110 years in every oak entry written out below except the Californian valley oak, whose equations run to 220 (one raw tree of 350). The blue spruce reaches 70 and 102. None of this is an old tree's crown, so no entry states R_max; each only shows how far the crown had got by the oldest tree measured.
- **Hasenauer 1997**, the one known open-grown data set for Norway spruce, Scots pine and oak in Europe (435 trees, 11 species, Austria), was **not opened**. Its crown width equations run against trunk diameter, not age (abstract, snippet).
- **Champion or veteran crown spreads: unknown.** The registers found list girth and height, not spread. One figure was seen as a snippet only (section 5).
- **r_0, the yearly outward extension of a young limb: nothing found for oak or spruce** as a measured rate on open-grown trees, and no ratio of branch to leader extension was read at a source for either. The database gives crown diameter at ages 5, 10 and 20, which is the crown's edge and not one limb's extension.
- **λ exists by arithmetic only.** The database gives one-sided leaf area and crown diameter from the same trunk diameter, on the same trees, so their quotient can be written at any age. No source opened states λ for an isolated oak, spruce or pine as a fitted law of crown size. In the raw trees the quotient rises with crown size in most entries (section 4).

## 2. The Urban Tree Database

**Identity.** McPherson, E.G.; van Doorn, N.S.; Peper, P.J. 2016. Urban Tree Database and Allometric Equations. Gen. Tech. Rep. PSW-GTR-253, USDA Forest Service, Pacific Southwest Research Station. The title page names Peper as third author, not de Goede. Data publication: Forest Service Research Data Archive, doi 10.2737/RDS-2016-0005, updated 7 Jan 2020 "to correct a few species' names and systematic errors" (snippet).

**How it was read.** The report PDF was read at research.fs.usda.gov/treesearch/52933 [source]. The archive's own zip returned HTTP 403 to a direct download and was left alone. The data tables were read in a public GitHub copy of the archive, `reitsmairis/tree_root_model`, `data/RDS-2016-0005/Data/` (TS1, TS2, TS3, TS4, TS6) [copy]. Whether that copy is the 2016 or the corrected 2020 version is unknown. One check ties the copy to the report: the report's worked example (33-year-old *Liquidambar styraciflua*, NoCalC) gives dbh 42.2 cm and leaf area 413.2 m², and the copy's coefficients reproduce both. The report prints that example's quadratic term as + 0.00299; the copy has −0.00299, and only the minus sign gives 42.2.

**What the trees are** [source]. 14,487 street and park trees in 17 US cities, sampled 1998 to 2012, one city per climate region. "Age: number of years since planted", taken from residents, urban foresters, construction dates, planting records and photographs; in Queens from cores of a subsample. Crown diameter is the mean of two measurements, parallel and perpendicular to the street. Leaf area is "leaf surface area (one side)", estimated from one or two photographs per tree by the digital image method of Peper and McPherson 2003, which the report gives as ±25 % of true leaf area. Street trees are pruned; the report says so for small species only. The report's Table 3 is titled "equations for predicting open-grown tree growth parameters".

**Equation forms, as printed** (file TS4, and report Table 3):

- `lin`: a + b × (age or dbh)
- `quad`: a + b × x + c × x^2
- `cub`: a + b × x + c × x^2 + d × x^3
- `loglogw1`: EXP(a + b × LN(LN(age or dbh + 1) + (mse/2))), with mse taken from the column "c or mse"
- `loglogw2`: TS4 prints EXP(a + b × LN(LN(age or dbh + 1)) + (SQRT(age or dbh) × (mse/2))). The report's Table 3 prints the last term as "(SQRT(age or dbh) + (mse/2))". The two differ. One row below uses this form (Piedmt *Q. rubra* leaf area); it was evaluated with the TS4 form. Which is right is unknown.

Trunk diameter comes from age; crown diameter, height, crown height and leaf area come from trunk diameter. Every crown-by-age figure below is therefore two equations chained. The report: "equations predicting d.b.h. from age may produce negative values for young ages."

**Ranges.** Each row has "Apps min" and "Apps max", a range of the predicted quantity inside which the authors accept the equation, and "Data min" and "Data max", the range of the measurements. The report: "the level of inference drawn from these model fits should be limited by staying within the Apps min and Apps max ranges." The age range of an entry is carried by its age-from-dbh row.

**Coefficients are printed to five decimals.** For a cubic in age that matters at high ages: the valley oak's d = 0.00002 could be anything from 0.000015 to 0.000025, which moves the trunk at 220 years by ±53 cm and at 120 years by ±9 cm. Cubic rows are flagged where this bites.

**Species held** [copy, TS2 and TS6].

- *Quercus robur*: absent. Oaks present, with the number of regions: *Q. rubra* 7; *Q. phellos* 3; *Q. virginiana* 3; *Q. agrifolia* 3; *Q. palustris* 2; *Q. nigra* 2; *Q. laurifolia* 2; *Q. ilex* 2; *Q. alba* 1; *Q. macrocarpa* 1; *Q. lobata* 1; *Q. shumardii* 1. The three white oaks (section *Quercus*, as *Q. robur* is) are *Q. alba*, *Q. macrocarpa* and *Q. lobata*. Those three and *Q. rubra* are written out below; the rest are listed only.
- *Picea abies*: absent. The only spruce is *Picea pungens*, in three regions.
- *Pinus sylvestris*: present in two regions, InterW (Albuquerque) and TpIntW (Boise). See `pine-traits.md`.

## 3. Oak and spruce in the Urban Tree Database

How to read the tables. "Apps" and "Data" ranges are in the unit of the predicted quantity: centimetres for a dbh row, years for an age row, metres or square metres otherwise. Height is total tree height; "crown ht" is crown length. In the value tables "oldest tree" is the Data max of the entry's age row and "Apps max" is that row's Apps max. The last column names every quantity that lies outside its row's Apps range at that age ("inside" means none does). "Leaf / crown ground area" is my arithmetic: the leaf-area equation's value over π × (crown diameter / 2)², both from the same dbh. dbh by age is the trunk test data.

### 3.1 Oak: coefficients [copy]

| Region (city) | Species | Predicts | From | Form | a | b | c, or mse | d | Apps min to max | Data min to max | n | adj R2 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Piedmt (Charlotte NC) | Quercus alba | dbh (cm) | age | lin | -0.48742 | 1.81656 | - | - | 1.33 to 123.04 | 1.3 to 143.5 | 47 | 0.968 |
| Piedmt (Charlotte NC) | Quercus alba | crown dia (m) | dbh | cub | 0.75315 | 0.3164 | -0.00215 | 0.00001 | 1.17 to 26.12 | 1.2 to 39.6 | 47 | 0.937 |
| Piedmt (Charlotte NC) | Quercus alba | tree ht (m) | dbh | quad | 1.15056 | 0.5531 | -0.00232 | - | 1.88 to 34.17 | 2 to 42 | 47 | 0.932 |
| Piedmt (Charlotte NC) | Quercus alba | crown ht (m) | dbh | quad | 0.42742 | 0.44117 | -0.00179 | - | 1.01 to 27.54 | 1 to 35 | 47 | 0.949 |
| Piedmt (Charlotte NC) | Quercus alba | leaf area (m2) | dbh | loglogw1 | -3.84162 | 7.35824 | 0.68617 | - | 1.4 to 3782.1 | 0.1 to 4951.8 | 39 | 0.889 |
| Piedmt (Charlotte NC) | Quercus alba | age (yr) | dbh | lin | 1.53037 | 0.53108 | - | - | 1 to 68 | 3 to 80 | 47 | 0.969 |
| NMtnPr (Fort Collins CO) | Quercus macrocarpa | dbh (cm) | age | lin | 2.83898 | 1.10137 | - | - | 2.84 to 101.96 | 2.9 to 99.4 | 34 | 0.942 |
| NMtnPr (Fort Collins CO) | Quercus macrocarpa | crown dia (m) | dbh | loglogw1 | -1.29532 | 2.82571 | 0.01755 | - | 0.64 to 20.97 | 1.1 to 21.1 | 33 | 0.967 |
| NMtnPr (Fort Collins CO) | Quercus macrocarpa | tree ht (m) | dbh | quad | 2.22933 | 0.38596 | -0.00179 | - | 3.31 to 22.98 | 4 to 23 | 33 | 0.947 |
| NMtnPr (Fort Collins CO) | Quercus macrocarpa | crown ht (m) | dbh | quad | 1.56355 | 0.30396 | -0.00111 | - | 2.42 to 20.99 | 3 to 20 | 33 | 0.917 |
| NMtnPr (Fort Collins CO) | Quercus macrocarpa | leaf area (m2) | dbh | loglogw1 | -3.74984 | 7.50938 | 0.1509 | - | 0.33 to 2572.14 | 1.4 to 1801.1 | 33 | 0.96 |
| NMtnPr (Fort Collins CO) | Quercus macrocarpa | age (yr) | dbh | lin | -2.36714 | 0.92666 | - | - | 0 to 90 | 0 to 85 | 34 | 0.943 |
| SacVal (Sacramento CA) | Quercus lobata | dbh (cm) | age | cub | 2.28211 | 1.66463 | -0.01025 | 0.00002 | 2.28 to 135.26 | 3.7 to 139.4 | 48 | 0.921 |
| SacVal (Sacramento CA) | Quercus lobata | crown dia (m) | dbh | quad | 1.09621 | 0.30138 | -0.00101 | - | 1.78 to 23.43 | 1.6 to 28.7 | 52 | 0.939 |
| SacVal (Sacramento CA) | Quercus lobata | tree ht (m) | dbh | loglogw1 | 0.18007 | 1.86782 | 0.04209 | - | 1.71 to 23.62 | 2.5 to 31.5 | 52 | 0.837 |
| SacVal (Sacramento CA) | Quercus lobata | crown ht (m) | dbh | loglogw1 | -0.05648 | 1.88419 | 0.05751 | - | 1.37 to 19.19 | 2.5 to 28.5 | 52 | 0.792 |
| SacVal (Sacramento CA) | Quercus lobata | leaf area (m2) | dbh | loglogw1 | -1.57301 | 5.5834 | 0.17214 | - | 0.8 to 1658.8 | 4.1 to 2761.7 | 50 | 0.919 |
| SacVal (Sacramento CA) | Quercus lobata | age (yr) | dbh | cub | -3.3546 | 1.0439 | -0.00773 | 0.00008 | 0 to 220 | 1 to 220 | 48 | 0.908 |
| NoEast (Queens NY) | Quercus rubra | dbh (cm) | age | lin | 2.89687 | 0.91156 | - | - | 2.9 to 139.63 | 2.1 to 171.7 | 76 | 0.908 |
| NoEast (Queens NY) | Quercus rubra | crown dia (m) | dbh | quad | 1.13733 | 0.27575 | -0.00076 | - | 1.93 to 24.89 | 1.4 to 31.3 | 51 | 0.958 |
| NoEast (Queens NY) | Quercus rubra | tree ht (m) | dbh | quad | 2.98261 | 0.30808 | -0.00105 | - | 3.87 to 25.59 | 3.5 to 31.5 | 51 | 0.918 |
| NoEast (Queens NY) | Quercus rubra | crown ht (m) | dbh | quad | 1.45116 | 0.25138 | -0.00092 | - | 2.17 to 18.57 | 1.5 to 27.5 | 51 | 0.847 |
| NoEast (Queens NY) | Quercus rubra | leaf area (m2) | dbh | cub | -3.02473 | 1.36611 | 0.20228 | -0.00112 | 2.6 to 1150.14 | 0.8 to 1498.4 | 28 | 0.884 |
| NoEast (Queens NY) | Quercus rubra | age (yr) | dbh | lin | 0.01607 | 1.01679 | - | - | 0 to 150 | 2 to 95 | 76 | 0.918 |
| LoMidW (Indianapolis IN) | Quercus rubra | dbh (cm) | age | lin | -0.0381 | 1.54005 | - | - | 1.5 to 130.87 | 3.6 to 129 | 22 | 0.804 |
| LoMidW (Indianapolis IN) | Quercus rubra | crown dia (m) | dbh | cub | 1.43282 | 0.30304 | -0.00198 | 0.00001 | 1.88 to 24.77 | 2.6 to 30.5 | 60 | 0.95 |
| LoMidW (Indianapolis IN) | Quercus rubra | tree ht (m) | dbh | quad | 4.17915 | 0.25511 | -0.00052 | - | 4.56 to 28.6 | 4.5 to 34 | 60 | 0.9 |
| LoMidW (Indianapolis IN) | Quercus rubra | crown ht (m) | dbh | lin | 3.57192 | 0.17689 | - | - | 3.84 to 26.72 | 3 to 30 | 60 | 0.88 |
| LoMidW (Indianapolis IN) | Quercus rubra | leaf area (m2) | dbh | loglogw1 | -1.12985 | 5.39091 | 0.25298 | - | 0.41 to 1911.05 | 5.1 to 2877.7 | 58 | 0.886 |
| LoMidW (Indianapolis IN) | Quercus rubra | age (yr) | dbh | cub | 4.17159 | -0.11028 | 0.02927 | -0.00022 | 2 to 85 | 4 to 84 | 22 | 0.879 |
| MidWst (Minneapolis MN) | Quercus rubra | dbh (cm) | age | quad | 1.99374 | 1.63948 | -0.00829 | - | 1.99 to 68.49 | 1.3 to 85.3 | 45 | 0.97 |
| MidWst (Minneapolis MN) | Quercus rubra | crown dia (m) | dbh | quad | 1.59756 | 0.24581 | -0.00108 | - | 2.08 to 13.35 | 0.8 to 16.9 | 45 | 0.826 |
| MidWst (Minneapolis MN) | Quercus rubra | tree ht (m) | dbh | quad | 2.55988 | 0.42636 | -0.00311 | - | 3.4 to 17.16 | 2 to 20.5 | 45 | 0.816 |
| MidWst (Minneapolis MN) | Quercus rubra | crown ht (m) | dbh | quad | 1.17164 | 0.32514 | -0.00243 | - | 1.81 to 12.05 | 1 to 14 | 45 | 0.761 |
| MidWst (Minneapolis MN) | Quercus rubra | leaf area (m2) | dbh | loglogw1 | -3.84238 | 6.6074 | 1.14876 | - | 0.64 to 694.76 | 0 to 772.1 | 44 | 0.811 |
| MidWst (Minneapolis MN) | Quercus rubra | age (yr) | dbh | cub | -0.97311 | 0.73213 | -0.00584 | 0.00011 | 0 to 69 | 0 to 80 | 45 | 0.939 |
| PacfNW (Longview) | Quercus rubra | dbh (cm) | age | cub | 0.12978 | 1.83846 | 0.02001 | -0.00036 | 1.99 to 105.87 | 1.2 to 113.7 | 39 | 0.98 |
| PacfNW (Longview) | Quercus rubra | crown dia (m) | dbh | loglogw1 | -0.33383 | 2.2058 | 0.0115 | - | 0.88 to 21.52 | 0.5 to 27.3 | 39 | 0.988 |
| PacfNW (Longview) | Quercus rubra | tree ht (m) | dbh | cub | 4.32011 | 0.02074 | 0.00596 | -0.00004 | 4.38 to 28 | 2 to 31.5 | 39 | 0.918 |
| PacfNW (Longview) | Quercus rubra | crown ht (m) | dbh | lin | 1.80318 | 0.21653 | - | - | 2.23 to 24.73 | 1.5 to 27 | 39 | 0.939 |
| PacfNW (Longview) | Quercus rubra | leaf area (m2) | dbh | cub | 1.5132 | -1.40346 | 0.45025 | -0.00179 | 0.49 to 2773.62 | 0.3 to 3283.2 | 27 | 0.971 |
| PacfNW (Longview) | Quercus rubra | age (yr) | dbh | quad | 0.64315 | 0.34124 | 0.00265 | - | 1 to 64 | 1 to 74 | 39 | 0.944 |
| Piedmt (Charlotte NC) | Quercus rubra | dbh (cm) | age | lin | 3.86968 | 1.73866 | - | - | 3.87 to 96.02 | 3.6 to 119.4 | 40 | 0.918 |
| Piedmt (Charlotte NC) | Quercus rubra | crown dia (m) | dbh | quad | 0.96017 | 0.31568 | -0.00106 | - | 2.17 to 21.52 | 1.8 to 27.3 | 38 | 0.965 |
| Piedmt (Charlotte NC) | Quercus rubra | tree ht (m) | dbh | cub | 4.21839 | 0.25472 | 0.00317 | -0.00003 | 5.25 to 30.23 | 5 to 43 | 40 | 0.844 |
| Piedmt (Charlotte NC) | Quercus rubra | crown ht (m) | dbh | cub | 2.98316 | 0.2111 | 0.0027 | -0.00003 | 3.84 to 25.24 | 3.5 to 37 | 39 | 0.865 |
| Piedmt (Charlotte NC) | Quercus rubra | leaf area (m2) | dbh | loglogw2 | -4.94756 | 7.97593 | 0.07693 | - | 1.24 to 1914.93 | 0.3 to 6833.7 | 35 | 0.943 |
| Piedmt (Charlotte NC) | Quercus rubra | age (yr) | dbh | lin | 0.21255 | 0.53628 | - | - | 0 to 53 | 3 to 75 | 40 | 0.912 |
| SacVal (Sacramento CA) | Quercus rubra | dbh (cm) | age | quad | 3.22204 | 1.76438 | -0.009 | - | 3.22 to 89.67 | 3.5 to 125.8 | 41 | 0.91 |
| SacVal (Sacramento CA) | Quercus rubra | crown dia (m) | dbh | quad | 0.43051 | 0.383 | -0.00163 | - | 1.65 to 21.64 | 1.4 to 25.6 | 41 | 0.947 |
| SacVal (Sacramento CA) | Quercus rubra | tree ht (m) | dbh | quad | 2.44368 | 0.39304 | -0.00165 | - | 3.69 to 24.39 | 4 to 32 | 40 | 0.888 |
| SacVal (Sacramento CA) | Quercus rubra | crown ht (m) | dbh | quad | 1.89117 | 0.32525 | -0.00133 | - | 2.93 to 20.4 | 3.5 to 26 | 40 | 0.86 |
| SacVal (Sacramento CA) | Quercus rubra | leaf area (m2) | dbh | loglogw1 | -1.78897 | 6.00207 | 0.30299 | - | 2.72 to 1714.19 | 5.1 to 2673.1 | 38 | 0.886 |
| SacVal (Sacramento CA) | Quercus rubra | age (yr) | dbh | quad | -0.48253 | 0.48559 | 0.00471 | - | 0 to 97 | 1 to 110 | 41 | 0.87 |
| TpIntW (Boise ID) | Quercus rubra | dbh (cm) | age | cub | 3.65573 | 0.81496 | 0.01359 | -0.00015 | 3.66 to 78.92 | 5.8 to 100.6 | 56 | 0.914 |
| TpIntW (Boise ID) | Quercus rubra | crown dia (m) | dbh | loglogw1 | -0.64833 | 2.44642 | 0.01213 | - | 1.51 to 19.47 | 2.6 to 25.4 | 56 | 0.965 |
| TpIntW (Boise ID) | Quercus rubra | tree ht (m) | dbh | quad | 2.13906 | 0.41398 | -0.00186 | - | 3.63 to 23.24 | 3.5 to 29 | 56 | 0.933 |
| TpIntW (Boise ID) | Quercus rubra | crown ht (m) | dbh | loglogw1 | -0.46388 | 2.30304 | 0.02699 | - | 1.73 to 19.02 | 2.5 to 26 | 56 | 0.917 |
| TpIntW (Boise ID) | Quercus rubra | leaf area (m2) | dbh | loglogw1 | -1.75502 | 5.95443 | 0.16592 | - | 3.07 to 1278.04 | 7.2 to 2208.1 | 52 | 0.926 |
| TpIntW (Boise ID) | Quercus rubra | age (yr) | dbh | cub | 0.00449 | 0.46461 | 0.02409 | -0.00023 | 0 to 82 | 3 to 95 | 56 | 0.935 |

### 3.2 Oak: what the equations give by age [arithmetic on 3.1]

| Region | Species | Age | dbh cm | Crown diameter m | Height m | Leaf m2 | Leaf / crown ground area | Outside the stated range |
|---|---|---|---|---|---|---|---|---|
| Piedmt | Quercus alba | 5 | 8.6 | 3.3 | 5.7 | 25 | 2.8 | inside |
| Piedmt | Quercus alba | 10 | 17.7 | 5.7 | 10.2 | 131 | 5.1 | inside |
| Piedmt | Quercus alba | 20 | 35.8 | 9.8 | 18.0 | 526 | 7.0 | inside |
| Piedmt | Quercus alba | 40 | 72.2 | 16.1 | 29.0 | 1711 | 8.4 | inside |
| Piedmt | Quercus alba | 68 (Apps max) | 123.0 | 25.8 | 34.1 | 3782 | 7.3 | inside |
| Piedmt | Quercus alba | 80 (oldest tree) | 144.8 | 31.9 | 32.6 | 4747 | 6.0 | age past Apps, dbh, crown, leaf |
| Piedmt | Quercus alba | 120 | 217.5 | 70.8 | 11.7 | 8132 | 2.1 | age past data, age past Apps, dbh, crown, leaf |
| NMtnPr | Quercus macrocarpa | 5 | 8.3 | 2.7 | 5.3 | 13 | 2.2 | inside |
| NMtnPr | Quercus macrocarpa | 10 | 13.9 | 4.6 | 7.2 | 50 | 3.1 | inside |
| NMtnPr | Quercus macrocarpa | 20 | 24.9 | 7.7 | 10.7 | 196 | 4.2 | inside |
| NMtnPr | Quercus macrocarpa | 40 | 46.9 | 12.6 | 16.4 | 703 | 5.6 | inside |
| NMtnPr | Quercus macrocarpa | 80 | 90.9 | 19.6 | 22.5 | 2218 | 7.4 | inside |
| NMtnPr | Quercus macrocarpa | 85 (oldest tree) | 96.5 | 20.3 | 22.8 | 2438 | 7.5 | inside |
| NMtnPr | Quercus macrocarpa | 90 (Apps max) | 102.0 | 21.0 | 23.0 | 2663 | 7.7 | age past data, leaf |
| NMtnPr | Quercus macrocarpa | 120 | 135.0 | 24.7 | 21.7 | 4098 | 8.5 | age past data, age past Apps, dbh, crown, leaf |
| SacVal | Quercus lobata | 5 | 10.4 | 4.1 | 6.4 | 36 | 2.7 | inside |
| SacVal | Quercus lobata | 10 | 17.9 | 6.2 | 9.1 | 100 | 3.4 | inside |
| SacVal | Quercus lobata | 20 | 31.6 | 9.6 | 12.5 | 253 | 3.5 | inside |
| SacVal | Quercus lobata | 40 | 53.7 | 14.4 | 16.1 | 539 | 3.3 | inside |
| SacVal | Quercus lobata | 80 | 80.1 | 18.8 | 19.2 | 900 | 3.3 | inside |
| SacVal | Quercus lobata | 120 | 89.0 | 19.9 | 20.0 | 1023 | 3.3 | inside |
| SacVal | Quercus lobata | 220 (oldest tree, Apps max) | 85.4 | 19.5 | 19.7 | 973 | 3.3 | inside |
| NoEast | Quercus rubra | 5 | 7.5 | 3.2 | 5.2 | 18 | 2.3 | inside |
| NoEast | Quercus rubra | 10 | 12.0 | 4.3 | 6.5 | 41 | 2.7 | inside |
| NoEast | Quercus rubra | 20 | 21.1 | 6.6 | 9.0 | 106 | 3.1 | inside |
| NoEast | Quercus rubra | 40 | 39.4 | 10.8 | 13.5 | 296 | 3.2 | inside |
| NoEast | Quercus rubra | 80 | 75.8 | 17.7 | 20.3 | 775 | 3.2 | inside |
| NoEast | Quercus rubra | 95 (oldest tree) | 89.5 | 19.7 | 22.1 | 937 | 3.1 | inside |
| NoEast | Quercus rubra | 120 | 112.3 | 22.5 | 24.3 | 1115 | 2.8 | age past data |
| NoEast | Quercus rubra | 150 (Apps max) | 139.6 | 24.8 | 25.5 | 1083 | 2.2 | age past data |
| LoMidW | Quercus rubra | 5 | 7.7 | 3.6 | 6.1 | 28 | 2.7 | inside |
| LoMidW | Quercus rubra | 10 | 15.4 | 5.7 | 8.0 | 105 | 4.2 | inside |
| LoMidW | Quercus rubra | 20 | 30.8 | 9.2 | 11.5 | 315 | 4.8 | inside |
| LoMidW | Quercus rubra | 40 | 61.6 | 14.9 | 17.9 | 801 | 4.6 | inside |
| LoMidW | Quercus rubra | 80 | 123.2 | 27.4 | 27.7 | 1790 | 3.0 | crown |
| LoMidW | Quercus rubra | 84 (oldest tree) | 129.3 | 29.1 | 28.5 | 1887 | 2.8 | crown |
| LoMidW | Quercus rubra | 85 (Apps max) | 130.9 | 29.6 | 28.7 | 1911 | 2.8 | age past data, crown |
| LoMidW | Quercus rubra | 120 | 184.8 | 52.9 | 33.6 | 2730 | 1.2 | age past data, age past Apps, dbh, crown, height, leaf |
| MidWst | Quercus rubra | 5 | 10.0 | 3.9 | 6.5 | 29 | 2.3 | inside |
| MidWst | Quercus rubra | 10 | 17.6 | 5.6 | 9.1 | 84 | 3.4 | inside |
| MidWst | Quercus rubra | 20 | 31.5 | 8.3 | 12.9 | 223 | 4.2 | inside |
| MidWst | Quercus rubra | 40 | 54.3 | 11.8 | 16.5 | 504 | 4.6 | inside |
| MidWst | Quercus rubra | 69 (Apps max) | 75.6 | 14.0 | 17.0 | 794 | 5.1 | dbh, crown, leaf |
| MidWst | Quercus rubra | 80 (oldest tree) | 80.1 | 14.4 | 16.8 | 856 | 5.3 | age past Apps, dbh, crown, leaf |
| MidWst | Quercus rubra | 120 | 79.4 | 14.3 | 16.8 | 845 | 5.3 | age past data, age past Apps, dbh, crown, leaf |
| PacfNW | Quercus rubra | 5 | 9.8 | 4.9 | 5.1 | 29 | 1.6 | inside |
| PacfNW | Quercus rubra | 10 | 20.2 | 8.4 | 6.8 | 141 | 2.5 | inside |
| PacfNW | Quercus rubra | 20 | 42.0 | 13.4 | 12.7 | 605 | 4.3 | inside |
| PacfNW | Quercus rubra | 40 | 82.6 | 19.1 | 24.2 | 1950 | 6.8 | inside |
| PacfNW | Quercus rubra | 64 (Apps max) | 105.4 | 21.5 | 25.9 | 2759 | 7.6 | inside |
| PacfNW | Quercus rubra | 74 (oldest tree) | 99.9 | 20.9 | 26.0 | 2569 | 7.5 | age past Apps |
| PacfNW | Quercus rubra | 80 | 91.0 | 20.0 | 25.4 | 2252 | 7.1 | age past data, age past Apps |
| PacfNW | Quercus rubra | 120 | -113.2 | n/a | 136.3 | 8525 | n/a | age past data, age past Apps, height, leaf |
| Piedmt | Quercus rubra | 5 | 12.6 | 4.8 | 7.9 | 17 | 1.0 | inside |
| Piedmt | Quercus rubra | 10 | 21.3 | 7.2 | 10.8 | 71 | 1.7 | inside |
| Piedmt | Quercus rubra | 20 | 38.6 | 11.6 | 17.1 | 294 | 2.8 | inside |
| Piedmt | Quercus rubra | 40 | 73.4 | 18.4 | 28.1 | 1134 | 4.3 | inside |
| Piedmt | Quercus rubra | 53 (Apps max) | 96.0 | 21.5 | 31.3 | 1915 | 5.3 | height |
| Piedmt | Quercus rubra | 75 (oldest tree) | 134.3 | 24.2 | 22.9 | 3589 | 7.8 | age past Apps, dbh, crown, leaf |
| Piedmt | Quercus rubra | 80 | 143.0 | 24.4 | 17.8 | 4025 | 8.6 | age past data, age past Apps, dbh, crown, leaf |
| Piedmt | Quercus rubra | 120 | 212.5 | 20.2 | -86.4 | 8184 | 25.6 | age past data, age past Apps, dbh, leaf |
| SacVal | Quercus rubra | 5 | 11.8 | 4.7 | 6.9 | 65 | 3.7 | inside |
| SacVal | Quercus rubra | 10 | 20.0 | 7.4 | 9.6 | 178 | 4.1 | inside |
| SacVal | Quercus rubra | 20 | 34.9 | 11.8 | 14.2 | 453 | 4.1 | inside |
| SacVal | Quercus rubra | 40 | 59.4 | 17.4 | 20.0 | 991 | 4.2 | inside |
| SacVal | Quercus rubra | 80 | 86.8 | 21.4 | 24.1 | 1644 | 4.6 | inside |
| SacVal | Quercus rubra | 97 (Apps max) | 89.7 | 21.7 | 24.4 | 1715 | 4.6 | inside |
| SacVal | Quercus rubra | 110 (oldest tree) | 88.4 | 21.6 | 24.3 | 1683 | 4.6 | age past Apps |
| SacVal | Quercus rubra | 120 | 85.3 | 21.2 | 24.0 | 1609 | 4.5 | age past data, age past Apps |
| TpIntW | Quercus rubra | 5 | 8.1 | 3.6 | 5.4 | 24 | 2.3 | inside |
| TpIntW | Quercus rubra | 10 | 13.0 | 5.7 | 7.2 | 67 | 2.7 | inside |
| TpIntW | Quercus rubra | 20 | 24.2 | 9.2 | 11.1 | 215 | 3.2 | inside |
| TpIntW | Quercus rubra | 40 | 48.4 | 14.7 | 17.8 | 648 | 3.8 | inside |
| TpIntW | Quercus rubra | 80 | 79.0 | 19.5 | 23.2 | 1280 | 4.3 | inside |
| TpIntW | Quercus rubra | 82 (Apps max) | 79.2 | 19.5 | 23.3 | 1283 | 4.3 | inside |
| TpIntW | Quercus rubra | 95 (oldest tree) | 75.1 | 18.9 | 22.7 | 1197 | 4.2 | age past Apps |
| TpIntW | Quercus rubra | 120 | 37.9 | 12.6 | 15.2 | 449 | 3.6 | age past data, age past Apps |

Notes on the oak rows.

- **Past the range the chained polynomials are not usable.** *Q. alba* at 120 gives a 70.8 m crown; LoMidW *Q. rubra* at 120 gives 52.9 m; PacfNW *Q. rubra* at 120 gives a negative trunk; Piedmt *Q. rubra* at 120 gives a negative height. These are printed so the failure is visible, not as values.
- **Cubic and quadratic age rows turn over inside or just past their range.** *Q. lobata*'s trunk is 89.0 cm at 120 and 85.4 cm at 220; SacVal, TpIntW, MidWst and PacfNW *Q. rubra* fall after 80 to 100 years. For *Q. lobata* this is the five-decimal rounding of d described in section 2, not a statement about the trees: its four 220-year trees measure 132 to 135 cm (below).
- **Linear age rows never level off** (*Q. alba*, *Q. macrocarpa*, NoEast, LoMidW and Piedmt *Q. rubra*): crown diameter keeps rising at the oldest age held. Nothing in these entries shows a crown that has stopped widening.
- LoMidW and NoEast carry no per-tree ages in the raw file (TS3 has −1); their age rows were fitted on a subsample (n 22 for LoMidW *Q. rubra*; cores and records for Queens, per the report).

Raw trees, file TS3 [copy]. Oldest trees with an age, as (age, dbh cm, mean crown diameter m, height m, one-sided leaf m²; −1 = not measured):

- *Q. lobata*, Sacramento, 53 trees, ages 1 to 350: (350, 168.8, 25.0, 22.0, 1,244); (220, 132.1, 25.7, 31.0, 1,788); (220, 132.4, 25.4, 22.0, 2,069); (220, 132.9, 28.7, 22.0, 1,798); (220, 134.8, 22.7, 20.0, 2,018). Widest crown 28.7 m, at 220 years; the next widest is 26.1 m at 62 years (dbh 97.7).
- *Q. alba*, Charlotte, 47 trees, ages 3 to 80: (80, 143.5, 39.6, 39.0, −1); (70, 132.8, 26.2, 38.0, −1); (70, 117.9, 14.6, 28.0, 2,332); (65, 122.4, 21.5, 38.0, 2,337); (65, 125.2, 22.5, 25.0, 4,617). Widest crown 39.6 m, at 80 years; next 31.6 m at 60.
- *Q. macrocarpa*, Fort Collins, 34 trees, ages 0 to 85: (85, 99.4, 21.1, 23.0, 1,737); (75, 82.9, 20.4, 16.0, 1,706); (73, 58.6, 13.5, 17.1, 1,801). Widest crown 21.1 m, at 85 years.
- *Q. rubra*: widest crowns 31.3 m (Queens, dbh 134.6, no age), 30.5 m (Indianapolis, dbh 129.0, no age), 27.3 m (Longview, age 74; Charlotte, age 45), 25.6 m (Sacramento, age 65), 25.4 m (Boise, age 65), 16.9 m (Minneapolis, age 80). Oldest aged tree 110 years (Sacramento: dbh 79.5, crown 22.2 m, height 17.8 m).

So the widest crown radius measured on any oak in the database is 19.8 m (one *Q. alba* of 80 years), and on the only oaks older than 110 years it is 11.4 to 14.4 m at 220 years and 12.5 m at 350. Whether a 220-year valley oak in Sacramento is a full-size old crown or a declining one is unknown.

**Leaf per crown ground area on the raw trees** [arithmetic on TS3: each tree's Leaf / (π × (AvgCdia/2)²), trees split into thirds by crown diameter; median (min to max)]:

| Entry | Smallest third | Middle third | Largest third |
|---|---|---|---|
| *Q. alba* Charlotte | 1.2 to 10.7 m, n 13: 0.73 (0.09 to 6.85) | 11.0 to 18.4 m, n 13: 6.35 (1.64 to 14.44) | 18.7 to 31.6 m, n 13: 6.44 (3.84 to 11.61) |
| *Q. macrocarpa* Fort Collins | 1.1 to 6.7 m, n 11: 1.92 (0.95 to 5.33) | 7.6 to 11.8 m, n 11: 3.27 (2.48 to 7.23) | 12.3 to 21.1 m, n 11: 4.97 (3.43 to 12.58) |
| *Q. lobata* Sacramento | 1.6 to 9.4 m, n 17: 2.04 (1.16 to 6.10) | 9.6 to 17.0 m, n 17: 3.20 (1.71 to 5.57) | 17.4 to 28.7 m, n 17: 2.91 (1.81 to 6.65) |
| *Q. rubra* Queens | 1.4 to 10.8 m, n 9: 2.04 (0.52 to 5.38) | 12.2 to 18.8 m, n 9: 3.81 (0.68 to 5.53) | 19.8 to 29.9 m, n 10: 2.20 (1.74 to 4.02) |
| *Q. rubra* Indianapolis | 2.6 to 8.7 m, n 19: 2.48 (0.96 to 5.16) | 8.9 to 16.5 m, n 19: 4.51 (2.32 to 6.31) | 17.1 to 30.5 m, n 20: 4.33 (2.79 to 6.32) |
| *Q. rubra* Minneapolis | 1.8 to 4.4 m, n 14: 0.24 (0.06 to 0.59) | 4.7 to 8.1 m, n 14: 1.10 (0.37 to 2.45) | 8.5 to 16.9 m, n 15: 2.09 (1.14 to 3.76) |
| *Q. rubra* Longview | 0.5 to 11.1 m, n 9: 1.67 (0.52 to 6.00) | 11.5 to 15.7 m, n 9: 4.36 (3.35 to 10.21) | 16.6 to 27.3 m, n 9: 6.52 (4.11 to 8.61) |
| *Q. rubra* Charlotte | 1.8 to 8.5 m, n 12: 0.73 (0.12 to 2.49) | 8.8 to 18.7 m, n 12: 3.44 (1.07 to 9.86) | 19.0 to 27.3 m, n 12: 7.44 (2.52 to 14.97) |
| *Q. rubra* Sacramento | 1.4 to 8.9 m, n 12: 2.25 (0.84 to 5.43) | 9.2 to 16.5 m, n 12: 3.50 (1.48 to 4.93) | 17.1 to 25.6 m, n 14: 4.51 (2.30 to 7.51) |
| *Q. rubra* Boise | 2.6 to 11.6 m, n 17: 2.67 (1.15 to 4.30) | 12.1 to 17.7 m, n 17: 3.77 (2.00 to 5.63) | 17.7 to 25.4 m, n 18: 3.92 (2.47 to 6.52) |

Reading, stated and not interpreted: the quotient is lower in the smallest third than in the middle third in all ten entries; from the middle to the largest third it rises in six, is about level in two (*Q. alba*, Indianapolis) and falls in two (*Q. lobata*, Queens). Within any third it spans a factor of three to ten between trees. The medians of the largest thirds run from 2.1 to 7.4 across entries of one species (*Q. rubra*), so city, pruning or the photograph method moves it as much as species does. A single λ for an oak is therefore not given by this source.

### 3.3 Spruce (*Picea pungens*, not *P. abies*): coefficients [copy]

| Region (city) | Species | Predicts | From | Form | a | b | c, or mse | d | Apps min to max | Data min to max | n | adj R2 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| LoMidW (Indianapolis IN) | Picea pungens | dbh (cm) | age | quad | 2.12167 | 1.60521 | -0.00924 | - | 2.12 to 53.25 | 2.5 to 53.3 | 34 | 0.894 |
| LoMidW (Indianapolis IN) | Picea pungens | crown dia (m) | dbh | cub | 0.16491 | 0.36656 | -0.01183 | 0.00016 | 0.89 to 9.89 | 1 to 8.9 | 35 | 0.944 |
| LoMidW (Indianapolis IN) | Picea pungens | tree ht (m) | dbh | lin | 1.17767 | 0.27639 | - | - | 1.76 to 15.9 | 2 to 15 | 35 | 0.897 |
| LoMidW (Indianapolis IN) | Picea pungens | crown ht (m) | dbh | lin | 0.77002 | 0.25487 | - | - | 1.31 to 14.34 | 1.5 to 14 | 35 | 0.895 |
| LoMidW (Indianapolis IN) | Picea pungens | leaf area (m2) | dbh | loglogw1 | -0.69166 | 4.42282 | 0.23327 | - | 1.37 to 259.79 | 1.3 to 321.1 | 35 | 0.858 |
| LoMidW (Indianapolis IN) | Picea pungens | age (yr) | dbh | lin | 1.33277 | 0.81042 | - | - | 0 to 87 | 0 to 102 | 34 | 0.793 |
| NMtnPr (Fort Collins CO) | Picea pungens | dbh (cm) | age | quad | 2.12167 | 1.60521 | -0.00924 | - | 6.85 to 71.87 | 2.9 to 82.6 | 34 | 0.894 |
| NMtnPr (Fort Collins CO) | Picea pungens | crown dia (m) | dbh | loglogw1 | -0.31203 | 1.76607 | 0.01236 | - | 2.64 to 9.6 | 1.3 to 11.8 | 33 | 0.94 |
| NMtnPr (Fort Collins CO) | Picea pungens | tree ht (m) | dbh | cub | -0.03079 | 0.5545 | -0.01147 | 0.00011 | 3.27 to 22.98 | 1.7 to 26 | 33 | 0.908 |
| NMtnPr (Fort Collins CO) | Picea pungens | crown ht (m) | dbh | lin | 1.44529 | 0.24852 | - | - | 3.15 to 19.31 | 1.7 to 23 | 33 | 0.86 |
| NMtnPr (Fort Collins CO) | Picea pungens | leaf area (m2) | dbh | loglogw1 | -1.447 | 5.34169 | 0.16085 | - | 13.74 to 619.9 | 2.4 to 1090.3 | 31 | 0.919 |
| NMtnPr (Fort Collins CO) | Picea pungens | age (yr) | dbh | lin | 1.33277 | 0.81042 | - | - | 0 to 87 | 0 to 102 | 34 | 0.793 |
| TpIntW (Boise ID) | Picea pungens | dbh (cm) | age | quad | 1.20424 | 1.32915 | -0.00508 | - | 1.2 to 86.89 | 5.6 to 71.6 | 29 | 0.978 |
| TpIntW (Boise ID) | Picea pungens | crown dia (m) | dbh | lin | 1.57481 | 0.13074 | - | - | 1.73 to 12.94 | 2.1 to 12.8 | 29 | 0.93 |
| TpIntW (Boise ID) | Picea pungens | tree ht (m) | dbh | lin | 1.7073 | 0.22767 | - | - | 1.98 to 21.49 | 2 to 22 | 29 | 0.878 |
| TpIntW (Boise ID) | Picea pungens | crown ht (m) | dbh | lin | 1.85077 | 0.19563 | - | - | 2.09 to 18.85 | 1.9 to 19 | 29 | 0.843 |
| TpIntW (Boise ID) | Picea pungens | leaf area (m2) | dbh | loglogw1 | -0.96341 | 4.81143 | 0.18547 | - | 0.21 to 570.45 | 10 to 591 | 29 | 0.883 |
| TpIntW (Boise ID) | Picea pungens | age (yr) | dbh | quad | -0.41693 | 0.73134 | 0.00337 | - | 0 to 115 | 3 to 70 | 29 | 0.973 |

### 3.4 Spruce: what the equations give by age [arithmetic on 3.3]

| Region | Species | Age | dbh cm | Crown diameter m | Height m | Leaf m2 | Leaf / crown ground area | Outside the stated range |
|---|---|---|---|---|---|---|---|---|
| LoMidW | Picea pungens | 5 | 9.9 | 2.8 | 3.9 | 29 | 4.8 | inside |
| LoMidW | Picea pungens | 10 | 17.2 | 3.8 | 5.9 | 67 | 5.9 | inside |
| LoMidW | Picea pungens | 20 | 30.5 | 4.9 | 9.6 | 139 | 7.4 | inside |
| LoMidW | Picea pungens | 40 | 51.5 | 9.5 | 15.4 | 251 | 3.5 | inside |
| LoMidW | Picea pungens | 80 | 71.4 | 24.3 | 20.9 | 351 | 0.8 | dbh, crown, height, leaf |
| LoMidW | Picea pungens | 87 (Apps max) | 71.8 | 24.8 | 21.0 | 353 | 0.7 | dbh, crown, height, leaf |
| LoMidW | Picea pungens | 102 (oldest tree) | 69.7 | 22.4 | 20.4 | 343 | 0.9 | age past Apps, dbh, crown, height, leaf |
| LoMidW | Picea pungens | 120 | 61.7 | 15.3 | 18.2 | 303 | 1.6 | age past data, age past Apps, dbh, crown, height, leaf |
| NMtnPr | Picea pungens | 5 | 9.9 | 3.4 | 4.4 | 30 | 3.2 | inside |
| NMtnPr | Picea pungens | 10 | 17.2 | 4.8 | 6.7 | 81 | 4.4 | inside |
| NMtnPr | Picea pungens | 20 | 30.5 | 6.5 | 9.3 | 199 | 5.9 | inside |
| NMtnPr | Picea pungens | 40 | 51.5 | 8.3 | 13.1 | 409 | 7.5 | inside |
| NMtnPr | Picea pungens | 80 | 71.4 | 9.6 | 21.1 | 615 | 8.5 | inside |
| NMtnPr | Picea pungens | 87 (Apps max) | 71.8 | 9.6 | 21.4 | 620 | 8.6 | inside |
| NMtnPr | Picea pungens | 102 (oldest tree) | 69.7 | 9.5 | 20.2 | 598 | 8.5 | age past Apps |
| NMtnPr | Picea pungens | 120 | 61.7 | 9.0 | 16.4 | 514 | 8.1 | age past data, age past Apps |
| TpIntW | Picea pungens | 5 | 7.7 | 2.6 | 3.5 | 19 | 3.7 | inside |
| TpIntW | Picea pungens | 10 | 14.0 | 3.4 | 4.9 | 54 | 5.9 | inside |
| TpIntW | Picea pungens | 20 | 25.8 | 4.9 | 7.6 | 134 | 7.0 | inside |
| TpIntW | Picea pungens | 40 | 46.2 | 7.6 | 12.2 | 283 | 6.2 | inside |
| TpIntW | Picea pungens | 70 (oldest tree) | 69.4 | 10.6 | 17.5 | 449 | 5.0 | inside |
| TpIntW | Picea pungens | 80 | 75.0 | 11.4 | 18.8 | 488 | 4.8 | age past data |
| TpIntW | Picea pungens | 115 (Apps max) | 86.9 | 12.9 | 21.5 | 570 | 4.3 | age past data |
| TpIntW | Picea pungens | 120 | 87.6 | 13.0 | 21.6 | 575 | 4.3 | age past data, age past Apps, dbh, crown, height, leaf |

Notes on the spruce rows.

- LoMidW (Indianapolis) uses the same two age rows as NMtnPr (Fort Collins), coefficient for coefficient, and its raw trees carry no ages. Its trees reach only 53.3 cm and 8.9 m of crown, so the Fort Collins age curve drives its crown and height equations out of range by age 80: the 24.3 m crown there is an artefact. Indianapolis is usable to about age 40.
- The Fort Collins and Boise age rows are quadratics; Fort Collins turns over at 87 years (71.8 cm).
- Raw trees [copy]: Fort Collins, 34 trees, ages 0 to 102, oldest (102, 74.3 cm, crown 10.3 m, height 25.0 m, leaf 690 m²), widest crown 11.8 m at 72 years (82.6 cm, 26.0 m tall). Boise, 29 trees, ages 3 to 70, oldest (70, 71.6 cm, 9.8 m, 13.5 m, 452 m²), widest 12.8 m at 65 years. Indianapolis, 35 trees, widest 8.9 m.
- So the widest blue spruce crown radius measured is 6.4 m, at 65 years; the 102-year tree has 5.2 m. Blue spruce is a different species from Norway spruce, planted here as an ornamental in dry continental cities; whether its crown width transfers is unknown.

**Leaf per crown ground area on the raw spruces** [arithmetic on TS3, as for the oaks; leaf is one-sided]:

| Entry | Smallest third | Middle third | Largest third |
|---|---|---|---|
| Indianapolis | 1.0 to 3.3 m, n 11: 3.48 (0.84 to 9.76) | 3.3 to 5.1 m, n 11: 6.09 (1.37 to 14.47) | 5.1 to 8.9 m, n 13: 5.42 (2.93 to 10.74) |
| Fort Collins | 1.3 to 5.9 m, n 10: 2.50 (1.08 to 6.16) | 5.9 to 8.4 m, n 10: 6.78 (2.36 to 10.57) | 8.4 to 11.8 m, n 11: 8.29 (3.39 to 14.75) |
| Boise | 2.1 to 4.3 m, n 9: 3.10 (1.42 to 7.76) | 5.1 to 8.1 m, n 9: 5.34 (3.12 to 10.19) | 8.2 to 12.8 m, n 11: 5.99 (2.49 to 8.52) |

The quotient rises from the smallest third to the middle third in all three, and from the middle to the largest in two.

## 4. λ, leaf per ground the crown covers: other sources

| Source | What it gives | Seen |
|---|---|---|
| Urban Tree Database (sections 2 and 3) | One-sided leaf area from dbh per species and region, photographic estimate, ±25 % by the authors' own statement; crown diameter from the same dbh. λ follows by division only | source (report), copy (tables) |
| Karlik and McKay 2002, in USDA Gen. Tech. Rep. PSW-GTR-184. Table 2 | 14 harvested blue oaks (*Quercus douglasii*), Sierra Nevada foothills, savanna stand. Per-tree leaf area over crown projection taken as a circle: 2.5 to 7.7, mean 4.4 m² m⁻². Crown projections 3.5 to 40 m², dbh 12 to 64 cm. The tree with the largest crown (40 m², 177 m² leaf) has 4.5; the four smallest crowns (3.5 to 4.0 m²) have 7.7, 5.9, 3.7 and 2.8. No trend with crown size is stated by the authors. Leaf mass against crown projection: linear, r² 0.95 | source (already held for the definition; the table is new here) |
| Nowak 1996, For. Sci. 42 | Held in SURVEY.md: leaf area from crown height, crown diameter and a shading factor; deciduous only, crown width 1 to 14 m, no oak sampled | held |
| Peper and McPherson 2003, Urban For. Urban Green. 2: 19-29 | Method test on 50 destructively sampled trees, 25 *Platanus × acerifolia* and 25 *P. racemosa*. No oak, spruce or pine. It is the origin of the database's photographic leaf-area method | source (abstract and methods read; results tables not transcribed) |
| Peper and McPherson 1998, J. Arboric. 24(2): "Comparison of five methods for estimating leaf area index of open-grown deciduous trees" | Eight trees (*Morus alba*, *Prunus serotina* named in the 2003 paper). Not opened | not opened |
| Konarska et al. 2016, Int. J. Biometeorol., doi 10.1007/s00484-015-1014-x; Klingberg et al. 2017, Urban For. Urban Green. 26: 31-40 | Single urban trees in Gothenburg measured with an LAI-2200; said to derive leaf area density and convert it to LAI by crown volume and projected crown area. Whether *Q. robur* or *P. sylvestris* values are tabulated is unknown | not opened (publisher page did not serve the text); snippet |
| Sjöman et al. 2021, Arboric. Urban For.: plant and wood area index of solitary trees, Nordic cities | 63 deciduous broadleaved species, plant area index of solitary trees. Whether *Q. robur* is among them is unknown | snippet; the repository page did not serve the PDF |
| Laubhann et al., Eur. J. For. Res. (Norway spruce leaf area from crown projection and crown surface area, 156 felled trees, eight stands) | Stand trees, not isolated | snippet |
| Simonovic 1991; Stadt and Lieffers | Not searched to a result | unknown |

**Does λ change with crown size or age?** No source opened states a law. The evidence held is: (a) the database's raw trees, where the quotient is lower on small crowns than on middle-sized ones in every oak and spruce entry and is mixed above that (section 3); (b) the database's fitted equations, where the quotient at ages 20, 40 and 80 runs 3.1, 3.2, 3.2 (Queens red oak), 3.5, 3.3, 3.3 (valley oak), 4.2, 5.6, 7.4 (bur oak), 7.0, 8.4, then out of range (white oak), 5.9, 7.5, 8.5 (Fort Collins spruce) and 7.0, 6.2, 4.8 (Boise spruce, where 80 is past the oldest tree); (c) Karlik and McKay's 14 blue oaks, with no visible trend over crown projections of 3.5 to 40 m². These do not agree with each other. Unknown.

## 5. Crown width by age and R_max: other sources

| Source | What it gives | Seen |
|---|---|---|
| Hasenauer 1997, For. Ecol. Manage. 96: 197-206, doi 10.1016/S0378-1127(97)00057-1 | "435 open-grown trees including 11 different tree species from an Austria-wide open-grown tree study"; equations for crown width, dbh, height to crown base and taper. Coefficients, species list and ranges: unknown | not opened (publisher paywall). Abstract as snippet. Vospernik's 2020 paper that cites it (Forests 11: 114) returned HTTP 403 |
| Pretzsch et al. 2015, Urban For. Urban Green. 14: 466-479 | Held: 95 % quantile crown radius against dbh, *Q. robur* and *P. abies*; *Q. robur* data reach crown radius 13.8 m, ages 16 to 220. Against dbh, not age; mostly stand data. The PDF address found today served an HTML page, not the paper | held, not reopened |
| Vaz Monteiro, Doick and Handley 2016, Urban For. Urban Green. 19: 223-236 | More than 2,000 urban trees, seven species, eight British towns; height against dbh, crown width against dbh, crown width against height. Whether *Q. robur* is one of the seven, and whether age enters, is unknown | snippet (Forest Research summary page); full text not opened |
| Coombes, Martin and Slater 2019, Urban For. Urban Green. ("Defining the allometry of stem and crown diameter of urban trees") | 400 urban trees, Norwich and Peterborough, including *Q. robur*; crown diameter to dbh ratio "24 to 27"; age examined as a factor | snippet. The repository copy answered with a bot check and was left closed |
| Hemery, Savill and Pryor 2005, For. Ecol. Manage. 215: 285-294 | Crown diameter against dbh for nine British broadleaves including oak (*Q. robur* and *Q. petraea*); the ratio falls with dbh and steadies near 30 cm. Oak coefficients: unknown | not opened (paywall). Author's summary page read at source: it prints only the walnut example (dbh 0.60 m, crown 13.27 m, ratio 22.12) |
| Lukaszkiewicz and Kosmala 2008, Arboric. Urban For. 34(3): 137-143 | Age from dbh and height for street trees in Warsaw: *Tilia cordata*, *Fraxinus excelsior*, *Aesculus hippocastanum* only. No oak. It names crown radius by age as future work | source |
| Annals of Forest Research 64(1): 5-12, 2021 | Oak crown diameter dc = 0.20 + 0.209 × d1.3 − 0.015 × a (a = age), R² 0.77, 1,300 oaks of mostly 40 to 120 years in managed stands. Stand trees, not open-grown | snippet |
| Spiecker, "Produktion von Eichenwertholz" (Freiburg) | A figure of crown width against dbh in one 56-year-old oak stand, "enger linearer Zusammenhang"; no equation printed. Stand trees | source |
| Paine and Hann 1982, OSU Res. Pap. 46 | Held: maximum crown width of Oregon white oak against dbh | held |
| Uhl, Metzger and Seifert 2006, solitary beeches and oaks (Bavaria) | Named as a lead; not found by search | unknown |
| Stoffberg et al.; Troxel et al. 2013; Dahlhausen et al. 2016 | Named as leads. Not searched to a result | unknown |
| Champion and veteran crown spreads | The UK lists found give girth and height, not spread; one champion-tree database entry for an English oak lists crown spread as "(no data)". One figure: an International Oak Society article on a *Q. robur* at La Porteña al Sur, Argentina, "average 34.3 m" crown spread, with 28 m also quoted in the same passage | snippet only; unverified and internally inconsistent |

What this leaves for R_max. Measured and seen: 13.8 m as the largest *Q. robur* crown radius in Pretzsch's data (held); 19.8 m on one 80-year white oak and 11.4 to 14.4 m on 220-year valley oaks in the database (copy); 6.4 m as the widest blue spruce. For *Picea abies* in the open: unknown. No source seen states the crown radius at which an open-grown oak or spruce stops widening, or shows one that has.

## 6. r_0, yearly outward extension of a young limb, and branch against leader

- **Oak: unknown.** No measured lateral shoot extension of open-grown young oaks was found, and no branch-to-leader ratio.
- **Spruce: unknown.** Search summaries name Deleuze et al. 1996 (Can. J. For. Res. 26, crown shape of *Picea abies* under spacing) as holding that "annual distal growth is a decreasing function of age" and that "lower-branch growth is reduced even without inter-tree competition" [tool, at second hand through a Swedish thesis]. A 2004 paper is summarised as fitting spruce branch length = a·x / (x + b) with x the distance from the tree top [tool]. Neither was opened; no coefficient was seen. A 2022 Forests paper on juvenile trees reports an "apical dominance ratio (the terminal length to the branch length)" [snippet], values not seen.
- **Scots pine:** one equation, from a closed stand, is in `pine-traits.md`.
- **What the database gives instead** [arithmetic on 3.1, inside range]: crown diameter at ages 5, 10 and 20. Oaks: 2.7 to 4.9 m at 5, 4.3 to 8.4 m at 10, 6.6 to 13.4 m at 20. Blue spruce: 2.6 to 3.4 m at 5, 3.4 to 4.8 m at 10, 4.9 to 6.5 m at 20. Age is years since planting, and a planted street tree already has a crown, so the value at 5 is not growth from nothing. These are crown edges, not the extension of one limb, and are not offered as r_0.

## 7. Not found: unknown, not guessed

1. Crown width by age for an open-grown *Quercus robur* or *Picea abies*, anywhere.
2. Any open-grown crown measurement for *Picea abies* at first hand (Hasenauer not opened).
3. The crown radius of an old open-grown tree stated as such, for any of the three species; veteran or champion crown spreads from a register.
4. A measured yearly lateral extension of a young open-grown limb, or a branch-to-leader ratio, for oak or spruce.
5. λ for an isolated *Q. robur*, *P. abies* or *P. sylvestris* measured by harvest. The database's leaf is a photographic estimate; Karlik and McKay's harvest is *Q. douglasii*.
6. Whether λ changes with crown size: the three bodies of evidence disagree (section 4).
7. Which version of the database the copy read is (2016 or the 2020 correction), and which printed form of `loglogw2` is right.
8. Trunk by age for an open-grown *P. abies*: the database's spruce is *P. pungens*.

## 8. Sources opened

- McPherson, van Doorn and Peper 2016, PSW-GTR-253. https://research.fs.usda.gov/treesearch/52933 (PDF read)
- Data tables of doi 10.2737/RDS-2016-0005, read in a copy: https://github.com/reitsmairis/tree_root_model (data/RDS-2016-0005/Data). The archive's own download returned 403.
- Karlik and McKay 2002. https://research.fs.usda.gov/treesearch/26168
- Peper and McPherson 2003. https://research.fs.usda.gov/treesearch/45959
- Lukaszkiewicz and Kosmala 2008. https://auf.isa-arbor.com/content/isa/34/3/137.full.pdf
- Spiecker, Produktion von Eichenwertholz. https://www.iww.uni-freiburg.de/publik/pdf/Spiecker%20Eiche
- Hemery, summary page. https://gabrielhemery.com/estimating-tree-crown-size

Not opened: Hasenauer 1997; Hemery et al. 2005; Vaz Monteiro et al. 2016; Coombes et al. 2019; Vospernik 2020 (Forests 11: 114); Konarska et al. 2016; Klingberg et al. 2017; Sjöman et al. 2021; Deleuze et al. 1996; Peper and McPherson 1998. The search service's page reader was out of credit for the day, so searches ran on the ordinary web search and pages were fetched directly; nothing behind a paywall or a bot check was worked around.
