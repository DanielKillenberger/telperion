# Repairs after the quality check

What was changed, by cause, and where the value comes from. `changes.json` has every row.

## Batch 1, 2026-12-23

**Autumn on the wrong day.** Six species (98, 105, 106, 118, 119, 123) had their autumn colour written into the summer leaf, so they stood gold or red on 22 June. The summer leaf is green again, the old colour is what the leaf turns to, and each has its own date. The engine makes the turning.

| # | Species | Colour stands on | Source for the time |
|--:|---|---|---|
| 119 | Quaking aspen | 26 Sep | Peak in the last days of September, Rocky Mountain National Park: nps.gov/romo/planyourvisit/aspen.htm |
| 106 | Red maple | 5 Oct | Turns first: climatology.nelson.wisc.edu/wisconsin-fall-colors |
| 105 | Sugar maple | 9 Oct | After red maple (same page); early to mid October: massaudubon.org/news/latest/the-timing-of-fall-foliage |
| 98 | Red oak | 31 Oct | Oaks turn last (Wisconsin page); "develops late": plantdatabase.uconn.edu/detail.php?pid=378. No exact day found, so the day is mine |
| 123 | Ginkgo | 31 Oct | Leaf fall 24 Oct to 9 Nov, New Hampshire: slate.com/technology/2018/11/gingko-trees-climate-change-leaves-fall.html |
| 118 | Sweetgum | 7 Nov | Holds its colour into late November: botanicalgarden.ubc.ca/?p=3582 |

**Leaf of the wrong kind.** 89 Horse chestnut has seven separate leaflets from one point; 45 Bramble has compound leaves (it was drawn with simple ones); 8 Mountain pine has needles in pairs.

**Leaf too small or large in its own rows.** Among others 21, 72, 75: the rows held a young leaf's length, and the engine already makes young leaves small, so the adult length stands there now. 169: leaflets were 74 cm. 190 Neem: more leaflets, further apart. 56, 58, 59: size back to 1.

**Arrangement and flowering month** agree with the sources in all 200. 8 and 132 are the same species, *Pinus mugo*.

## Batch 2, 2026-12-23

**The measure was wrong, not the leaf.** The still open point of batch 1 is settled: 89's leaflets are the right size on the tree. The measure read a leaning blade too short (pull request 330). Small-leaved shrubs really are drawn short; the generator is being changed for them.

**Flowers and fruit on old wood.** 121 Rowan and 43 Sea buckthorn no longer flower on the trunk; sea buckthorn bears its berries along last year's shoots.

**Flowers without their centre or petals.** 15 Camellia: broad overlapping petals in red-pink, yellow stamens. 46 Tea and 24 Dog rose: yellow stamens. 32 Gum rockrose: the plain white form with golden stamens, because a flower has one colour for its spots and its stamens. 78 Saucer magnolia: upright cups of separate petals.

**Leaf edges.** 34 Holly: wavy with spines. 109, 110, 111, 113, 190: teeth that can be seen. 42 Guelder rose: pointed lobes with teeth. 37 Rose of Sharon: at most three lobes, toothed.

**Crown.** 121 Rowan: upright and 9.3 m tall instead of 7.3 m by 8.6 m; berries in flat hanging clusters.

**Causes in the generator, not mended here.** A shaded shoot flowers as often as a sunny one, so 18, 29 and 78 keep single flowers at the trunk foot. A bush that cannot pay for one year's upkeep dies whole instead of dropping shaded shoots, so 3, 8, 132 and others come out bare at some seeds.

## Batch 3, 2026-12-23

| # | Species | Now |
|--:|---|---|
| 167 | Kauri | Rounded, wide head on a clean trunk instead of a spire: 33 m tall, 22 m wide |
| 173 | Mexican fan palm | A skirt of 70 dead fronds, straw brown |
| 174 | Windmill palm | Trunk wrapped in overlapping brown fibre sheaths; dead leaves straw brown |
| 177 | Dwarf fan palm | Dead leaves straw brown |
| 179 | Screwpine | Forks earlier, so the third seed is a branched tree of 5.2 m; it was one tuft |
| 181 | Sacred fig | Long drip tips |
| 182 | Kapok | Broad crown on level limbs from 9 m up, separate leaflets, flat buttresses without loose shards |
| 185 | Teak | Leaf 34 cm (sources: 30 cm and more), few stout shoots |
| 186 | Mahogany | Round dome instead of a point |
| 195 | Cacao | Pods only on trunk and limbs, none from this year's twigs |
| 200 | Pomegranate | Red fleshy calyx, separate notched petals. The crinkle needs a row that does not exist |

## Batch 4, 2026-12-23

All looked at on the first seed and on seed +200.

| # | Species | Now |
|--:|---|---|
| 5 | Heather | Leaves 4 mm instead of 19 mm; the bush is mostly flower spikes and green stems |
| 29 | Staghorn sumac | Fewer, coarser shoots with the red cones at their ends |
| 33 | Strawberry tree | Fewer fruits on longer stalks, redder bark that peels |
| 45 | Blackberry | Five leaflets of even size. Prickles have no row |
| 47 | Arabica coffee | Berries tight in the leaf axils |
| 61 | Socotra dragon blood tree | Forks again and again before the tufts |
| 62 | Socotra cucumber tree | A small drooping crown on top of the trunk |
| 88 | Empress tree | Few stout shoots with the flowers at their ends |
| 90 | Red frangipani | Few stout shoots with the flowers at their ends |
| 89 | Horse chestnut | Rounder crown, fewer and larger flower candles on rising shoots |
| 98 | Red oak | Toothed, deeper lobes. Bristles at the lobe tips have no row |
| 111 | Small-leaved lime | Rounded leaf base, finely toothed, denser oval crown, hanging flowers in late June |
| 119 | Quaking aspen | Rounder leaves, dark marks across the bark |
| 122 | Black locust | Upright, open and irregular, about 10 m |
| 133 | Moreton Bay fig | A broad dome |
| 152 | Hinoki cypress | Dense flat fans of scales |
| 153 | Sugi | Single awl needles spiralling round cord-like shoots; 27 m instead of 28 to 33 m |
| 164 | Yew | Broad at the foot, needles in two flat ranks, smaller trunk base |
| 166 | Wollemi pine | Long unbranched shoots with flat ranks of strap leaves |
| 178 | Traveller's palm | Stout leaf stalks, ring scars, trunk 0.30 m. A crown of fronds cannot flower |
| 182 | Kapok | Fewer, stouter shoots. Batch 3 had made the wood too large for the graphics card at seed +200 |
| 193 | Blue gum | Leaf 15 cm, thick and pointed |

Five of the sealed 30 changed as well.

**Not reached.** 116 Shagbark hickory: the bark rows give strips but not the loose plates that stand off the trunk. 123 Ginkgo: every blade has a midrib with side veins, so veins that fan from the stalk are missing.

## Batch 5: the doubles

| Was | Now | Why |
|---|---|---|
| 8 Mountain mugo pine | 201 Norway maple, *Acer platanoides* | *Pinus mugo* was in twice. 132 stays: it has cones and the low mat form, and keeps its needles at seed +200, where 8 is bare |
| 100 Copper beech | 202 Wild cherry, *Prunus avium* | Copper beech is a form of *Fagus sylvatica*, which is built in |

Both are looked at on seeds +0, +100 and +200. Their first rows come from 105 and 72 (`added.json`, `add.py`), their own rows are in `changes.json`. Only `rhoDry` of the wood rows is their own, with its source.
The cherry's leaves are still unfolding in April, so they are short and yellow-green on that day.

## Batch 6: new species

| New | Why it is here |
|---|---|
| 203 Japanese zelkova, *Zelkova serrata* | In reserve: a well-known tree with good sources. Marked `out` in `verdicts.txt` until it is called |
| 204 Common pear, *Pyrus communis* | Takes the place of 183, the silk floss tree, which is not itself without spines on the trunk and comes back when they exist |

Age 80, 17 m tall and 14 m across, leaves 5.3 cm in the median (5 cm in the sources), trunk 0.86 m (0.6 to 1 m). Looked at on seeds +0, +100 and +200: a vase of rising limbs each time. Its first rows come from 109, its own rows are in `changes.json`. Of the wood rows only `rhoDry` is its own, 550 kg/m³, The Wood Database (keyaki).

The pear is 13 to 15 m tall on three seeds, leaves 7 cm in the median (5 to 12 cm in the source), white in April with the young leaves opening, on a trunk cracked into small squares. First rows from 72, own rows in `changes.json`, `rhoDry` 520 kg/m³, The Wood Database.

## Batch 7: bark

One cause: these species started from the Yoshino cherry's rows and kept its horizontal dashes and its peel, and a peel switches the bark plates off.

| # | Species | Bark now |
|---|---|---|
| 74 | Orchard apple | Grey-brown, scaly |
| 75 | Japanese flowering crabapple | As 74 |
| 76 | Sweet almond | Dark grey, cracked lengthwise |
| 77 | Peach | Grey-brown and cracked, was dark red with dashes |
| 78 | Saucer magnolia | Smooth grey, no dashes |
| 80 | Eastern redbud | Dark grey, fine scaly strips |
| 86 | Crape myrtle | Smooth, mottled in cream, tan and grey-brown patches |
| 90 | Red frangipani | Smooth grey, no dashes |

74, 76, 80 and 86 came from the quality check; the other four show the same cause.

## Batch 8: leaves at their own length

Fitted on the leaf-length branch (`ce98bb2aa`), with the lean year and the shade rule merged in. Until that branch is on master these plants look too bare.

The branch draws each leaf at the length its row gives. Eight rows had been set too long, to make up for the shrinking, and now hold the plant's real leaf.

| # | Species | Leaf now, cm (median on the plant) | Before the branch | Leaf area per ground |
|---|---|--:|--:|--:|
| 4 | Common thyme | 0.9 | 0.7 | 1.0 |
| 6 | Common boxwood | 2.3 | 1.4 | 5.3 |
| 7 | Common juniper | 1.5 | 2.3 | 0.1 |
| 14 | Satsuki azalea | 2.9 | 0.6 | 2.9 |
| 44 | Highbush blueberry | 4.8 | 2.7 | 2.3 |
| 46 | Tea shrub | 8.3 | 7.1 | 4.6 |
| 51 | Big sagebrush | 2.5 | 0.2 | 1.8 |
| 52 | Common manzanita | 3.7 | 1.1 | 2.9 |

Juniper also has more, smaller sprays. Its area counts one needle of each spray, so the figure is far too low; the picture is dense.

Good as they stand, looked at: 31 myrtle, 32 rockrose, 50 creosote bush, 132 mugo pine, 200 pomegranate, 3 sage, 11, 15, 16, 17, 27, 35, 38, 41, and 169 date palm, which does not change. The eight and 2, 3 and 132 were also looked at on seeds +100 and +200. The whole set was measured before and after, without 64, 173, 174, 176 and 177, which the measure refuses: the only leaves whose length changes by more than 15 % are the ones named here.

Still open on that branch: 148 dawn redwood keeps 2,464,569 placements and needles of 1.1 cm where its row says 2.9.

## Batch 9: bushes that lost inner flowers

Counted on master 705bbb494 against the code without the lean-year and shade rules: 127 species stand in flower or fruit, 60 of them lost more than a tenth of their florets. The 14 broad bushes with the largest losses were drawn before and after. For forsythia, strawberry tree, blackthorn, sea buckthorn and oleander a photograph shows the whole plant; the photographs of the others show a part, or the plant out of flower.

- **Good as they are:** 10 forsythia keeps 56 % and is still yellow all over; the photograph shows the same bare foot. 16, 20, 21, 22, 33, 34, 38, 40 and 43 lost flowers inside and low down, and their outside still reads as full.
- **Mended, too few were left on the outside:**

| # | Species | Florets, with the shade rule | Now |
|---|---|--:|--:|
| 13 | Pontic rhododendron | 10,583 | 20,007, a little lighter purple |
| 15 | Japanese camellia | 158 | 825, over the whole crown |
| 30 | Bay laurel | 3,325 | 97,602, yellow clusters in the leaf axils; they could not be seen before |
| 52 | Common manzanita | 1,610 | 39,956, hanging white bells all over |

13, 15 and 30 were looked at on two seeds, 52 on three. The laurel's narrow shape is unchanged.
