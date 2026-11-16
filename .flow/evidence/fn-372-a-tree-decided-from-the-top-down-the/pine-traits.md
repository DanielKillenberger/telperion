# Scots pine (Pinus sylvestris) traits from published sources, 16 Nov 2026

Out-of-sample species for the trait table in DESIGN.md section 3. Traits only: no height, diameter or crown size by age is recorded here, and `pine-measured.md` was not opened. No value was chosen for the tree it would give; each is what the source says. Nothing here is a design reading: which value the probe takes, and how a range becomes one number, is the host's call.

"Seen" column: **source** = I read the passage or table in the cited document; **tool** = a reader tool extracted it from the full text and I did not see the page myself; **snippet** = only a search-result or abstract summary; **secondary** = the cited document reports another author's value.

## Trait table

| Trait | Value | Unit | Source | Growing condition | Seen |
|---|---|---|---|---|---|
| Potential height H_max | "reaches 23-27 m in height on average but can attain over 40 m" | m | Houston Durrant, de Rigo and Caudullo 2016, European Atlas of Forest Tree Species, p. 132, citing Praciak et al. 2013 (CABI encyclopedia of forest trees) | Species-wide statement across Europe. A **reported maximum**, not a site potential; no site attached | source (atlas); the 40 m is secondary |
| Leader extension, young stand | 0.44 to 0.70 a year over ten calendar years; largest yearly mean 0.70 (1991) | m per year | Zawieja and Kaźmierczak 2014, Folia Forestalia Polonica A 56(4): 179-184, data table printed with Figure 1, column "24" | Mean annual height increment of 25 sample trees (Draudt selection, so the stand's range of trees, not dominants only) in a closed stand, trees aged 15 to 24 during the record; fresh mixed coniferous forest site, Zielonka, Poland (52.55 N). The authors say this stand left its vigour phase at age 22. **Not open-grown and not stated to be the best site class**; the true culmination may lie before age 15, outside the record | source |
| Leaf area per sapwood area, whole tree | A_L:A_SW = 0.774 - 0.0123 x H (fit without one outlier; R2 0.657, P 0.004); with the outlier 0.700 - 0.0087 x H (R2 0.339, P 0.06). Prior range taken from literature: 3,000 to 6,500 m2 per m2 (young), 2,500 to 6,000 (old) | m2 per cm2, **all-sided** needle area, sapwood at breast height; H = tree height in m | Liu, Hölttä, Tian, Berninger and Mäkelä 2020, Frontiers in Plant Science 11: 579319, Figure 6 and Table 2 | Hyytiälä, southern Finland (61.8 N); 5 young trees on a sub-xeric site, 6 old trees on a mesic site. Values are model estimates (Bayesian fit to sap flow), not harvested leaf areas | tool (full-text passages) |
| Sapwood per leaf (inverse of the row above) | 1.29 at H = 0 by the fit's intercept; the prior range inverts to 1.5 to 3.3 (young) and 1.7 to 4.0 (old) | cm2 per m2 all-sided | My arithmetic on Liu et al. 2020; the paper states only the leaf-per-sapwood form | as above | arithmetic, not a source statement |
| Change of leaf per sapwood with tree height | Slope -0.0123 m2 cm-2 per m of tree height; standardised slope d(ratio/max)/d(H/Hmax) = -0.70; they cite -0.67 "in the same species in a similar environment" (Vanninen et al. 1996; McDowell et al. 2002) | as stated | Liu et al. 2020, Results and Discussion | as above. This is the ratio falling with **whole-tree height**, sapwood at breast height. It is not a within-tree profile by limb height | tool; the -0.67 is secondary |
| Leaf area per sapwood area, branch level | Unit confirmed as m2 cm-2 (Table 3); among-site coefficient of variation 34.29 % (Table 4); negatively related to climate dryness (r2 0.38, P 0.032); "declined with stand development". Site values read off Figure 2a by the tool span about 0.09 to 0.33 | m2 per cm2 (branch sapwood) | Martínez-Vilalta et al. 2009, New Phytologist 184: 353-364 | 12 populations across Europe, Spain to Finland | tool. The Figure 2a numbers are a tool's reading of a figure (it returned 13 values for 12 populations): **treat the 0.09 to 0.33 span as unverified** |
| Leaf per sapwood and climate | Trees at a warmer, drier site (eastern England) "produced less leaf area per unit of conducting sapwood area both at a stem height of 1.3 m and at the base of the live crown" than at a cooler, wetter site (western Scotland), same provenance | qualitative | Mencuccini and Grace 1995, Tree Physiology 15(1): 1-10, abstract | Two UK plantations | snippet (abstract only; the full text is behind a paywall and was not opened) |
| Heartwood rings against cambial age (gives sapwood rings by subtraction) | HW rings = -4.8297 + 0.3232 x CA + 0.0021 x CA^2 (R2 0.88, RMSE 7.1, n 503). Heartwood forms at 0.5 rings a year at cambial age 45, 0.7 at 90, 0.8 at 115; start "at a cambial age of about 15 years" (by extrapolation) | rings; CA in years | Björklund 1999, Silva Fennica 33(2): 119-129, Figure 3, p. 125-127 | 198 stems, 33 stands across Sweden (57 to 66 N), stand age 70 to 153, site index 16 to 28 m; sections from stump to 15 m | source |
| Sapwood rings (derived) | 31 at cambial age 45, 49 at 90, 55 at 115 | rings | My arithmetic, CA minus Björklund's fitted heartwood rings. The paper does not state a sapwood ring count | as above; the fit has no data below a cambial age of about 30 | arithmetic, not a source statement |
| Heartwood age rule (second source) | heartwood age = (sqrt(cambial age) - 3)^2, 93 % of variance, "irrespective of environmental factors and location within the tree"; transition 0.6 rings a year at 50 years, 0.8 at 200. By subtraction that is 33 sapwood rings at 50, 51 at 100 (my arithmetic) | rings | Gjerdrum 2003, Scandinavian Journal of Forest Research (abstract) | 1,656 Scandinavian trees and sawlogs | snippet |
| Sapwood width | mean 46 (stems 22 to 90; stand means 34 to 68) | mm | Björklund 1999, Table 2 | at 3.5 to 4.5 m stem height, same sample | source |
| Green modulus of elasticity E | 7.31 (air-dried: 10) | GPa | Lavers 2002 (The strength properties of timber, BRE), as given in McLean 2019, Wood properties and uses of Scots pine in Britain, Forestry Commission Research Report FCRP029, Table 2.4 | British-grown, small clear specimens | secondary (McLean seen at source; Lavers not opened) |
| Green density | 625 "at 50% moisture content" (Lavers 2002); 1,020 "when freshly felled" (Matthews and Mackie 2006) | kg per m3 | McLean 2019, section "Density" | British-grown. The two values are different definitions; the freshly felled one is the weight a living stem carries | secondary |
| Other densities, for the record | air-dry (12 %) 510 (Lavers 2002); basic 418 (Macdonald, Gardiner and Mason 2009) | kg per m3 | McLean 2019, section "Density" | British-grown | secondary |
| Shade tolerance | 1.67 ± 0.33 (drought 4.34 ± 0.47; waterlogging 2.63 ± 0.08) | score | Niinemets and Valladares 2006, Ecological Monographs 76: 521-547, Appendix A (Ecological Archives M076-020-A1) | Europe data set. The appendix states the scale as "0 (no tolerance) to 5 (maximal tolerance)". Same appendix: Picea abies 4.45 ± 0.5, Quercus robur 2.45 ± 0.28 | source (appendix page, read through a fetch tool) |
| Light extinction k | not found | - | - | - | unknown, see below |
| Whorls per annual shoot | One: "typically uninodal, which means it normally produces one distinct whorl in a growing season that is free of inter-whorl branches" | whorls per year | McLean 2019, section "Knots", citing Auty 2011 | Britain | secondary |
| Branches per whorl | "On average, four branches were produced per year"; the number is "proportional to the nodal length (i.e. the annual height increment): more branches were produced on longer nodes" | branches per year | McLean 2019, section "Knots", reporting Auty 2011 | Plantation Scots pine, northern Scotland (57 N); "almost identical" to southern Finland (Pukkala et al. 1992) at similar age, diameter and spacing | secondary |
| Branches per whorl (second source) | "Their number is usually 5 and decreases with age" | branches per whorl | Kaźmierczak and Zawieja 2008, Biometrical Letters 45(1): 81-92, p. 82, citing Tomanek 1997 and Bruchwald et al. 2005 | Poland, general statement | secondary |
| Branch number and shoot length | "The number of new branches was closely connected to the height increment of the current year", adjusted slightly by the height to breast-height-diameter ratio | qualitative | Mäkinen and Colin 1999, Canadian Journal of Forest Research 29(8): 1225-1236, abstract | 229 trees, 19 thinning experiments, southern and central Finland | snippet (abstract) |
| Limbs per metre of leader (derived) | 1 whorl per annual shoot, so whorls per metre = 1 / annual shoot length. At the 0.44 to 0.70 m shoots above: 1.4 to 2.3 whorls per metre, and with 4 to 5 branches a whorl, 5.7 to 11 limbs per metre | per metre | My arithmetic on the rows above; no source states limbs per metre | mixes a Polish shoot length with Scottish and Polish branch counts | arithmetic, not a source statement |
| Branch insertion angle | Live crown, upper half: mean 63.37 (min 20.80, max 78.95). Live crown, lower half: mean 61.95. Dead crown, upper half 64.37; lower half 67.23; below the dead-branch height 69.51 | degrees **from vertical** (angle between the vertical axis and the branch axis, so 90 is horizontal) | Pyörälä et al. 2018, IEEE Journal of Selected Topics in Applied Earth Observations and Remote Sensing, Table 3 | 158 Scots pines measured by terrestrial laser scanning, Finland; **mature timber trees, not young ones**, and the live upper crown is where the scanner sees least | tool |
| Branch angle and crown position | "the angle increased rapidly in the upper part of the crown, but the increase levelled off in the lower part of the stem" | qualitative | Mäkinen and Colin 1998, Canadian Journal of Forest Research 28: 1686-1696, abstract | 19 thinning experiments, southern and central Finland. The angle convention is not given in the abstract | snippet (abstract; full text behind a paywall, not opened) |
| Leader habit | "a tree species with the monopodial type of growth. The main shoot develops from the terminal bud and constitutes an extension of the tree axis" | qualitative | Kaźmierczak and Zawieja 2008, p. 82, citing Tomanek 1997 and Bruchwald et al. 2005 | general statement | source for the sentence; its basis is secondary |
| Needle lifespan | "They stay on the tree for at least 2, and in some cases up to 6 years" | years | Houston Durrant et al. 2016, p. 132, citing Praciak et al. 2013 | species-wide | source (atlas); basis secondary |
| Needle lifespan with latitude | about 2 to 3 years at 50 N to about 7 years at 70 N | years | Oecologia 2003, doi 10.1007/s00442-003-1265-9 (authors not confirmed) | European populations | snippet |
| Light demand, for the record | "a light-demanding pioneer species"; "does not retain a deep, living crown, and its branches die quickly" | qualitative | Houston Durrant et al. 2016, p. 132; McLean 2019, section "Knots" | - | source |

## Not found: unknown, not guessed

1. **Light extinction coefficient k for the species.** No published stand value was found. Stenberg et al. 1994 and Lintunen et al. 2013 (snippets only) say Beer's law misfits pine because needles are clumped on shoots, and that pine passes more light per unit leaf area than birch. One lead, not a k: Molchanov 2000 (Tree Physiology 20: 1137, abstract) reports a Scots pine canopy of leaf area index 8.9 absorbing 90 % of incoming light; the leaf-area basis is not stated in the abstract, so no k is derived here.
2. **Unconstrained (open-grown) leader extension, and peak increment on a good site.** The one value found is a closed-stand mean on a middling site. No open-grown or best-site-class culmination figure was seen at a source.
3. **A site potential height.** Only a species-wide reported maximum ("over 40 m") was found, and that at second hand.
4. **Sapwood per leaf as a within-tree profile by height.** Found only the decline with whole-tree height. Mencuccini and Grace 1995 measured at 1.3 m and at the crown base, but the values are behind a paywall.
5. **Measured whole-tree leaf-per-sapwood values from harvested trees** (Mencuccini and Bonosi 2001; Vanninen et al. 1996; McDowell et al. 2002; Poyatos et al. 2007). Named by the sources above; none could be opened. The whole-tree row rests on model estimates, and its leaf area is all-sided, which may not match the basis of the oak and spruce values in DESIGN.md.
6. **Sapwood ring count stated as such.** Both sources give heartwood rings; sapwood rings here are subtraction. Nothing found for cambial ages under about 30.
7. **Branch insertion angle in the young upper crown.** The only numbers are from mature trees. Mäkinen and Colin 1998 and Auty 2011 hold models of angle by crown position; neither could be opened.
8. **Whether and when the leader gives way with age.** One sentence calls the species monopodial. No source was found for a fork rate, or for the flat-topped old crown and the age at which the leader stops dominating.
9. **Lavers's tables at first hand.** E and density come through McLean 2019. Niklas and Spatz 2010 was not opened; the Wood Handbook's tables were not checked for the species.

## Sources opened

- Houston Durrant, T., de Rigo, D., Caudullo, G. 2016. Pinus sylvestris in Europe: distribution, habitat, usage and threats. European Atlas of Forest Tree Species, pp. 132-133. https://forest.jrc.ec.europa.eu/media/atlas/Pinus_sylvestris.pdf
- Björklund, L. 1999. Silva Fennica 33(2): 119-129. https://silvafennica.fi/pdf/662
- McLean, P. 2019. Forestry Commission Research Report FCRP029. https://cdn.forestresearch.gov.uk/2019/03/fcrp029_yfdfino.pdf
- Niinemets, Ü., Valladares, F. 2006. Appendix A. https://esapubs.org/archive/mono/M076/020/appendix-A.htm
- Zawieja, B., Kaźmierczak, K. 2014. Folia Forestalia Polonica A 56(4): 179-184. doi 10.2478/ffp-2014-0020
- Kaźmierczak, K., Zawieja, B. 2008. Biometrical Letters 45(1): 81-92.
- Liu, C. et al. 2020. Frontiers in Plant Science 11: 579319. doi 10.3389/fpls.2020.579319
- Martínez-Vilalta, J. et al. 2009. New Phytologist 184: 353-364. doi 10.1111/j.1469-8137.2009.02954.x
- Pyörälä, J. et al. 2018. IEEE JSTARS. https://core.ac.uk/download/286389376.pdf

Abstract or snippet only: Mencuccini and Grace 1995; Gjerdrum 2003; Mäkinen and Colin 1998, 1999; Molchanov 2000; the Oecologia 2003 needle paper. Paywalled full texts were left closed.

## Crown traits, 16 Nov 2026

Added for DESIGN-2.md section 5: crown width by age, lateral extension and leaf per ground the crown covers (λ) for an open-grown Scots pine. Only those three. The trunk-by-age and height equations of the same source were appended to `pine-measured.md` without reading that file, and are not repeated here; the source's crown and leaf equations take trunk diameter as their argument, so they sit there too and only their values by age are given below. Nothing here is fitted or chosen: each value is what the source's equations give at that age. The general findings, the source's method and the oak and spruce material are in `CROWN-SOURCES.md`.

"Seen" as above, plus **copy** = read in a third-party copy of the source's data files.

### Crown diameter by age, open-grown

Source: McPherson, van Doorn and Peper 2016, Urban Tree Database and Allometric Equations, USDA Forest Service Gen. Tech. Rep. PSW-GTR-253 [report read at source], with its data tables (doi 10.2737/RDS-2016-0005) read in a public GitHub copy because the archive refused a direct download [copy]. Street and park trees, planted, in two dry continental US cities. Age is years since planting. Crown diameter is the mean of two measurements at right angles. *Pinus sylvestris* is held for two regions only: InterW (Albuquerque, New Mexico, measured 2005; 30 trees aged 11 to 55) and TpIntW (Boise, Idaho, measured 2005; 29 trees aged 10 to 57). Crown diameter follows from age through two chained equations. The crown-diameter equation's stated application range is 1.74 to 10.29 m (Albuquerque; data 1.6 to 10.8 m; n 30; adjusted R² 0.944) and 0.91 to 16.22 m (Boise; data 1.9 to 15.9 m; n 29; adjusted R² 0.943).

| Age, years since planting | Albuquerque: crown diameter m | Boise: crown diameter m | Inside the stated range? |
|---|---|---|---|
| 5 | 2.9 | 1.1 | below the youngest tree measured in both (11 and 10 years); inside the equations' application range |
| 10 | 4.0 | 2.2 | as above for Albuquerque; Boise's youngest tree |
| 20 | 5.7 | 5.0 | inside |
| 40 | 8.5 | 11.2 | inside |
| 55 (Albuquerque's oldest tree) | 10.2 | - | inside |
| 56 (Albuquerque's application limit) | 10.3 | - | at the limit |
| 57 (Boise's oldest tree and application limit) | - | 16.2 | at the limit |
| 80 | 12.5 | 22.7 | **past the range**: no tree older than 55 or 57 was measured; every equation in the chain is outside its range |
| 120 | 15.5 | 33.1 | **past the range**, as above |

Raw trees [copy]: widest crown 10.8 m in Albuquerque (age 55) and 15.9 m in Boise (age 53). So the largest crown radius measured on a Scots pine in this source is 8.0 m, on a tree of 53 years, and the crown is still widening at the oldest age held in both cities. Nothing here shows the crown radius of an old tree. At 55 to 57 years Boise's crown is 1.6 times Albuquerque's; at 20 years the two are within 15 % of each other.

Other sources for an open-grown Scots pine's crown:

- Hasenauer 1997, For. Ecol. Manage. 96: 197-206, "Dimensional relationships of open-grown trees in Austria": 435 open-grown trees of 11 species; crown width against trunk diameter. Whether Scots pine is among the 11, and its coefficients: unknown. **Not opened** (paywall); abstract as snippet.
- Champion or veteran crown spreads: none found.
- Crown width by age for an open-grown Scots pine in Europe: none found.

### Lateral extension of a limb

- **Open-grown young trees: unknown.** No measured yearly lateral shoot extension, and no branch-to-leader ratio, was found for open-grown Scots pine.
- **Closed stand, one equation** [source]: Kaźmierczak and Zawieja 2008, Biometrical Letters 45(1): 81-92. 25 sample trees of a 24-year-old stand in Poland; the five-year length increment of the main shoot (Zh5) against the length of the live branches of the fifth whorl from the top, which is those branches' own five years of extension. Printed: "Zh5 = 0.70 * GbW + 1.73" for west-facing branches (18 trees, coefficient of determination 0.61), and "Zh5 = 0.53(GbW) + 2.11" from the 12 trees that also had an east-facing branch (0.54). Units are not printed beside the equations; the intercepts (1.73 and 2.11) fit metres over five years, given the 0.44 to 0.70 m yearly leader shoots of the same authors' stand in the trait table above. Correlation of Zh5 with the mean branch length of the whorl: 0.748. The paper prints no mean branch length and no ratio. It is a regression of leader on branch in a closed stand whose lower branches are dying ("in a forest the trees grow upwards and the lower lateral branches wither"), not an open-grown extension rate.
- What the database gives instead: the crown diameters at ages 5, 10 and 20 in the table above. They are the crown's edge on a planted tree, not one limb's extension.

### λ, leaf per square metre of ground the crown covers

Same source. Leaf is "leaf surface area (one side)", estimated from photographs of each tree by a digital image method the report gives as ±25 % of true leaf area on open-grown trees; that method was tested on *Platanus* only (Peper and McPherson 2003), not on a conifer. The quotient below is my arithmetic: the leaf-area equation's value over π × (crown diameter / 2)², both at the same age.

| Age | Albuquerque: leaf m² | λ | Boise: leaf m² | λ | Inside the stated range? |
|---|---|---|---|---|---|
| 10 | 7 | 0.6 | 14 | 3.8 | Albuquerque below its youngest tree |
| 20 | 24 | 0.9 | 100 | 5.0 | inside |
| 40 | 88 | 1.5 | 363 | 3.7 | inside |
| 55 / 57 (oldest trees) | 158 | 1.9 | 598 | 2.9 | at the limit (leaf-area application range to 163 and 598 m²) |
| 80 | 310 | 2.5 | 903 | 2.2 | **past the range** |
| 120 | 625 | 3.3 | 1,378 | 1.6 | **past the range** |

Raw trees [copy], each tree's leaf over its own crown ground area, trees split into thirds by crown diameter, median (min to max):

| City | Smallest third | Middle third | Largest third |
|---|---|---|---|
| Albuquerque | 1.6 to 6.1 m, n 10: 0.26 (0.04 to 0.89) | 6.3 to 8.5 m, n 10: 0.82 (0.59 to 1.60) | 8.8 to 10.8 m, n 10: 0.99 (0.68 to 1.77) |
| Boise | 1.9 to 3.4 m, n 9: 3.00 (1.39 to 6.17) | 3.6 to 8.4 m, n 9: 3.89 (1.93 to 4.67) | 9.4 to 15.9 m, n 9: 3.34 (2.08 to 5.45) |

The two cities' medians disagree by a factor of three to eleven across the thirds, and in opposite directions with age in the fitted equations (Albuquerque rises, Boise falls after 20). The largest leaf area on any Albuquerque tree is 147 m²; on a Boise tree, 827 m². Whether that is climate (Albuquerque is the drier), needle retention, pruning or the photograph method is unknown. **No single λ for an isolated Scots pine is given by this source, and whether λ changes with crown size is unknown.** No harvested, isolated Scots pine with leaf area and crown projection was found. The leaf area here is one-sided; the leaf-per-sapwood row in the trait table above is all-sided, so the two are not on one basis.
