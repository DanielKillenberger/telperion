# Do a few shared values make the trees look artificial?

Partly. The trunk line does, on all four trees, and plain parameters repair it. The other three groups help less, and in two of them the cause is code, not a shared value.

Trees: umbrella thorn acacia (66), small-leaved lime (111), teak (185), Para rubber tree (196). Coast redwood (147) was already begun and is kept as a fifth sheet; it is not counted below.

Each sheet shows a photograph, today's tree, one group changed at a time, then all four. Same seed, age and light. Trunk and foot are taken from a fixed distance. Whole tree and crown edge are framed to the tree's size, so after a change of shape the edge picture shows another piece of crown. Changed values: `values.txt`. Drawn at be76e770f.

| Group | Helped visibly | Rest is a matter of |
|---|---|---|
| 1 Leaf light | a little on 1 of 4 (lime), hardly on the others; worse on the redwood | material (shader) |
| 2 Clear trunk | 3 of 4 (lime, teak, rubber); acacia only together with 4 | engine |
| 3 Foot, roots, bark | clearly on 2 of 4 (acacia bark, rubber foot), slightly on lime and teak | material for the green foot, parameters for bark and roots |
| 4 Trunk line | 4 of 4, the largest change on each | parameters |

## 1 Leaf light

- `canopyNormal`, the "60 % of the crown's light", is not why near leaves look flat. The shader cuts it to a tenth once a leaf is large enough in the picture (`canopy_normal_weight`). Setting it to 0 changed nothing I could see near.
- `lightWrap` does change the picture: 0.21 or 0.35 to 0 makes shaded leaves darker, so leaves separate. On the redwood it turns the needles brown and dull.
- Wider brightness (±0.1 or ±0.15 to ±0.3) and less sky shine (`leafSheen` 0.03 to 0.012) add little.
- Missing: sharp shadows of one leaf on the next, and differences of light among leaves in shade. They all take one tone. No parameter gives this.

## 2 Clear trunk

- Lower limbs do not die from shade on these trees. With the rule off (`crownClearFrac` 0) teak, rubber and redwood keep leaves almost to the ground: `no-clear-trunk-rule.jpg`.
- It is not a hard line in the code: below the set share of the height, a limb's upkeep cost rises with the square of the depth. A high share with no extra strength (`crownClearFrac` 0.8, `crownClearStrength` 0) thins the crown base gradually. That looks better on teak and rubber, and gives the redwood short living stubs along the trunk.
- The same setting is wrong for the lime: it leaves long bare poles. An open-grown lime keeps its low limbs, so there I turned the rule off.
- Missing: shade from neighbouring trees. The grower can take it (`set_external_canopies`) and the browser's forest view passes it in, but a tree drawn alone grows in the open. No species value says "grown in a stand", so the height rule stands in for the forest. I did not test whether neighbours alone would clear the trunk. Also missing: dead limbs that break off.

## 3 Foot, roots and bark

- The green foot is not the shared values. It is moss written into the bark shader for every species, up to about 2.6 m above the ground (`bark_weathering_eval`). The acacia has all those values at 0 and still turns green, on the sunny side too. Only `barkRoughness` 0 removes it, and then the bark shines. This needs a parameter.
- Bark: 71 of the 204 entries, the acacia among them, share a bark relief of 2 to 4 mm with no furrows, so the bark is smooth. Many are shrubs, where it may be right. The acacia gained real roughness with `ridgeScale` 0.002 to 0.045, `furrowStrength` 0 to 0.85 and plates switched on.
- Roots: the rubber tree has none (`roots/plate` 0) and stands like a post. `plate` 0.6, `exposure` 0.15, `reach` 4 give it a foot.
- Long, low roots come up again as loose slivers away from the trunk. A wide `flareRadius` on the lime swirled the bark into rings. Both are engine or material faults.

## 4 Trunk line

- Lean: `basalDecumbency` 0 to between 0.12 and 0.35. Without it a seedling starts at most about 2 degrees off vertical. It is 0 on 143 of 204 entries.
- Bend: `wanderRadPerM` to between 0.9 and 3 (teak and rubber had 0.012), with `tropism` down to 0.2 or 0.3.
- Early fork: `apicalRelaxHeightM` down (acacia 6.6 to 3, lime 18.6 to 12, teak and rubber 16 to 8), `sympodialAbort` up to between 0.2 and 0.4 (not on the lime), `crownArrest` down on acacia and lime.
- Side effect: trees get shorter. Acacia 8.8 to 6.5 m, lime 19.1 to 14.8, teak 14.8 to 10.4, rubber 14.7 to 11.5. A real repair must win the height back; I did not try.
- Still missing: trunks taper little between foot and first limb. I did not find what sets it.

## Too regular and clean?

Real irregularity from growth: lean, bend and early fork above, and they differ by seed. `three-more-seeds.jpg` shows acacia and teak with three other seeds: today the trunks are the same pole each time, with the changes each tree is its own. Every tree already gets a brighter side of the sky and good and bad years.

No cause exists for: broken limbs, storm or browsing damage, dead wood that stays, and leaves that are torn, eaten or of clearly different age. A cut can be made by hand, but nothing in growth makes one. Leaf colour and form vary only by a random draw.

## Still artificial with everything on

- Acacia: moss on a savanna tree, leaf clumps that all look alike, crown too full near its base. The photographs show bare limbs under a thin flat roof.
- Lime: leaves near look like maple, not lime; crown looser than the photograph; black limbs in shade.
- Teak: leaves stand every way and overlap, where real ones sit in pairs and hang; bundles of thin black twigs.
- Rubber: leaves do not read as groups of three; too many thin twigs; bark lacks the scales and lichen of the photograph.
- Redwood: bark in small tiles where it should run in long fibres.

## Photographs

All from Wikimedia Commons, reduced and cropped to a square. No age is given for any of these trees and I could not measure height or trunk thickness, so the stage is matched by eye only. The lime trunk, lime foot and teak trunk are clearly older and thicker than our trees. I found no close photograph of acacia bark; its foot row shows a whole tree.

| Label | File | Author | Licence |
|---|---|---|---|
| 66c | Mogwase Vachellia tortilis next to President Avenue 03.jpg | Ymblanter | CC BY-SA 4.0 |
| 66i | Vachellia tortilis (Forssk.) Galasso & Banfi (44910731374).jpg | Dinesh Valke | CC BY-SA 2.0 |
| 66n | 1501200713075 Acacia tortilis.jpg | Bjoertvedt | CC BY-SA 3.0 |
| 66p | Acacia tortilis subsp. raddiana kz06.jpg | Krzysztof Ziarnek, Kenraiz | CC BY-SA 4.0 |
| 111b | Alte Linde am Aidlinger Weg, Gärtringen, von Süden.jpg | Gunnar Arndt | CC BY-SA 4.0 |
| 111k | Atlas roslin pl Lipa drobnolistna 1272 8087.jpg | Joanna Boisse | CC BY-SA 4.0 |
| 111l | Braffe 070314 (9).JPG | Jean-Pol Grandmont | CC BY 3.0 |
| 111m | Winterlinde in Siebenhöf Stamm 2015-05 NDM ZT-063.jpg | Duke of W4 | CC BY-SA 3.0 AT |
| 185i | Cairns Botanic Gardens SF19.jpg | Steve Fitzgerald | CC BY-SA 4.0 |
| 185g | Bénin-Tectona grandis (1).jpg | Ji-Elle | CC BY-SA 4.0 |
| 185e | Kannimara Teak – showing its height".jpg | Thankachan Nellikkunnel | CC BY-SA 4.0 |
| 196c | Rubber tree Singapore.jpg | ProjectManhattan | CC BY-SA 3.0 |
| 196f | Seringueira-ARIE Capetinga Taquara-Annaclara 1123(003).jpg | Annaclara 1123 | CC BY-SA 4.0 |
| 196h | 20251225 Rubber trees in the Xishuangbanna Tropical Botanical Garden, Chinese Academy of Sciences.jpg | Yumeto | CC BY-SA 4.0 |
| 196e | Seringueira-ARIE Capetinga Taquara-Annaclara 1123(001).jpg | Annaclara 1123 | CC BY-SA 4.0 |
| 147g, 147h, 147d | Redwood 7001.jpg, Redwood 7000.jpg, Redwood 6999.jpg | Chris Light | CC BY-SA 4.0 |
| 147c | Coast Redwood near Redwood Deck Loop, Pfeiffer Big Sur State Park, CA - July 2023.jpg | Marty Aligata | CC BY-SA 4.0 |
