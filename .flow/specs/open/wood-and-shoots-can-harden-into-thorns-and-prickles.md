---
id: wood-and-shoots-can-harden-into-thorns-and-prickles
title: Wood and shoots can harden into thorns and prickles
---

## Goal

A plant can be armed: prickles that grow from bark, and shoots, stipules or leaves that harden to a point. Eleven species of the series wait for it.

Who asked: the owner wants 200 species in 1.0 (29 Dec 2026).

Prickles from bark: silk floss tree, kapok, cockspur coral tree, dog rose, blackberry. Hardened organs: blackthorn, sea buckthorn, argan, bougainvillea, African fever tree, Japanese barberry.

## Background

- The engine hardens leaflets of a frond already. Whether that same law can act on a short shoot, a stipule or a leaf is not checked: unknown, and the first thing to find out.
- The parked spec `a-trunk-can-carry-spines` speaks of a trunk only. This spec takes its place; its content is read and carried over where it still holds.

## Acceptance Criteria

- **R1** (first pull request) Hardening is a propensity of the shoots a tree already lays, moving by degree: a short shoot stops, tapers to a point and loses its leaves at the end as the value rises. It adds no run of wood, and at most a quarter to the tree's memory or its near triangles. At nought the plant is the same to the byte as before.
- **R2** (second pull request) Prickles stand on young bark of trunk and limb as wood, straight or hooked, of the size and density a source gives; they move apart as the axis thickens, never slide or float, and are shed or outgrown with the bark's age. The same quarter holds. The quarter counts against all the tree holds on the card, its drawn wood included (host, 29 Dec 2026): measured at 0.7 to 2.6 %.
- **R3** (third pull request) Thorns on twigs, stalks and canes are small instances, in a set that exists already if its laws allow it. Past the distance where one is thinner than a pixel it is not drawn, by the rule small organs have.
- **R4** Blackthorn, sea buckthorn and argan (first), silk floss and kapok (second), fever tree, barberry, bougainvillea, coral tree, dog rose and blackberry (third) each grow from parameters alone; blackthorn twig, silk floss trunk, dog rose cane and fever tree twig are shown close beside photographs. Studio, three.js and Unreal draw them near, and far away they leave nothing that floats or flickers. The cost of a silk floss trunk filling the screen is measured.
- **R5** A cut, a bend in the wind and an export carry them.
- **R6** `dist/telperion.wasm` stays under its 2,000,000 bytes.

## Boundaries

- No branch on species, no count of thorns set by hand, no new drawing path if a leaf's or the bark's can carry them.
- If hardening and prickles are best built one after the other, each gets its own pull request, hardening first, since it frees six.

## Decision Context

- 29 Dec 2026, checked in the code: the law that hardens a frond's leaflets acts on leaflets alone and reaches no shoot, stipule or leaf. A thorn that is a shoot is best the shoot's own wood.
- 29 Dec 2026, host: three pull requests in place of two, and R1 to R4 corrected to them. A pair of thorns at every node of a fever tree, as wood, would multiply its wood on the card by six to nine (`.flow/evidence/wood-and-shoots-can-harden-into-thorns-and-prickles/MEMORY.md`), so thorns on twigs, stalks and canes become small instances, and only shoots that are laid anyway harden as wood.
- 29 Dec 2026, host: a thorn takes the bark's colour; a colour row comes only where a photograph shows that fails.
- 29 Dec 2026, how a thorn ages: a hardened shoot is its twig's wood and stays with it. It goes when the limb is too old or thick to bear twigs, so no thick trunk is thorny by this row.
- 29 Dec 2026, host, a known limit: the living tip of a limb that grows on next year is drawn as a thorn this year. On the plant a hardened tip has lost its bud, and growth goes on from a side bud below it. That is not built here.
- 29 Dec 2026: flowers may stand on a thorn's shoot. Most thorns of a blackthorn bear buds.
- 29 Dec 2026: this spec takes the place of `a-trunk-can-carry-spines`. Its R2 (prickles move apart and never slide) and R3 (seeds differ, never a grid) hold for the second pull request; its note on thin canes and hooks for the third.

- 29 Dec 2026, host: bark prickles are small instances too, not wood. Computed for a 20-year tree with 3,200 of them, before they were built: as wood they add 137 % to the memory its wood takes on the card, as instances about 14 %. Measured since, on a beech of 25 years in silk floss bark at 800 a square metre: 9,580 prickles, 1.26 million triangles more if every one were drawn at its finest, and 3.14 ms a frame against 3.03 with the trunk filling 1920 by 1080 (bare tree, busy machine). Their memory on the card was measured later (R2). R2's "as wood" is replaced by this. The foot is sunk, widened into a low cone and takes the bark's colour, running to cork grey above.
- 29 Dec 2026, how a prickle ages: it is laid on bark a year has added, keeps its place on the axis and round it while the limb's own rings carry it outward and apart, adds cork every year at a pace of its own, so old ones stand large among young ones, and wears down and drops when its life (`prickleLife`) is over. Places are random, as the source on cork spines found, so some stand in pairs. New ones come where the bark has widened, fewer each year as the ring's share of the girth falls. So a trunk of 15 years is dense and one of 60 nearly bare low down, while its young limbs are armed.
- 29 Dec 2026: prickles fade with distance by being fewer and smaller, and none is left past about 36 m.
- 29 Dec 2026: three.js and glTF files carry prickles. Unreal does not draw them yet: its interface needs a read of the prickle's shape and of their places with limbs, its cuts must share them out, and the plugin needs one instanced component with a material that reads vertex colour.
- 29 Dec 2026, seen in Unreal beside our own renderer: hardened shoots are drawn right there; prickles are missing, on bark as on twigs and canes. The plugin's work named above covers both.
- 29 Dec 2026: a limb that dies and stays standing (`deadWoodYearsPerCm`) loses its prickles the year it dies. Not built here: dead bark that keeps them for a while.
- 29 Dec 2026, review round 1 of the second pull request, four of the six faults seen red in a test first; the endless one was not run, since it would not end, and the card's was added with its cure. A prickle ages by the calendar, not by how far the year's shoots are out, so none loses a year at midwinter or a birthday. It leaves with the bark that is drawn, not with a round limb. All that may stand are asked of the machine at once, and those too old for any life are passed over by arithmetic. It fades by its size alone, so a growing one does not flicker. Its length is held under 0.8 of its limb's radius, its foot reaches 0.7 of its length into the wood, and it stands square on the bark under it, so no rim shows. The card is asked for flowers and prickles together.
- 29 Dec 2026, host: new package fields that say null or 0 where a tree has no prickles stay, as every row before came in. "Nothing at nought" means the tree, its wood and its draws.
- 29 Dec 2026, measured with the card's own allocation report on a bare beech: 31,964 prickles (60 years, 800 a square metre) take 856 KB, 15.5 % of what its wood stores (points, clusters and sections, 5.5 MB). 24,335 (20 years, 3,200) take 641 KB, 31.8 % of 2.0 MB. 6,095 (20 years, 800) take 161 KB, 8.0 %. That is about 27 bytes each, not the 20 computed before. Against all the wood holds on the card, its drawn triangles included, they are 1.7 %, 2.6 % and 0.7 %.
- 29 Dec 2026, left as it is: after a slanted cut is laid anew, the bark above the middle of its face bears none, since it belonged to shoots the saw took; a prickle just under a face may reach over its edge; the fantasy tree Telperion lays its trunk anew when it is cut, and its prickles with it.
- 30 Dec 2026, host: the third pull request is two. The first puts prickles on young shoots (coral tree, dog rose, blackberry), the second spines at the joints of twigs (fever tree, barberry, bougainvillea), after the pull request that shares out a twig's joints.
- 30 Dec 2026, measured: a rose's canes of 3 to 10 mm are leafy shoots, which the grower lays after its limbs, so the law of the second pull request reached none of them: 19 m of cane bore no prickle. So a leafy shoot bears them too, each by the shoot's own key.
- 30 Dec 2026, one row more, `prickleEarly` (wire 536): how much of a prickle is the young shoot's own skin, which comes with the shoot and is full grown in its first season, and how much is cork added every year. At 1 a cane keeps what it came with and later rings bring none; at 0 only limbs bear prickles, as before.
- 30 Dec 2026, host: the wood limits a prickle's foot and leaves its length free. Its foot narrows across the limb where the wood is thinner than it, as a rose's does, and its length nears three limb radii at the most. Past that its foot, which is straight, comes out of thin wood on the far side or at a bend. The silk floss trunk's prickles change by this a little: their foot reaches less deep.
- 30 Dec 2026: no row for colour. The grey-tan cork agrees with photographs of *Rosa canina*.

## Sources

Read as search extracts, not on the pages, on 29 Dec 2026.

- Argan: spines about 1 cm on average, at the ends of twigs (GJE-6-144, agriscigroup).
- Sea buckthorn: thorns 3 to 9 cm, at the ends and in the axils of twigs (AgroAtlas).
- Blackthorn: short side shoots at right angles lose their leaves and stay as spines (treegrowing.tcv.org.uk). No length was found; 2.5 cm in the stills is an assumption.
- Blackthorn: most thorns bear buds (University College Cork tree explorers, *Prunus spinosa*); leaf buds stand along the spines (Woodland Trust).
- Fever tree: spines in pairs, 0.9 to 8.5 cm, fewer and smaller on old trees (JSTOR Global Plants).
- Kapok: thorns of 1 to 1.5 cm on trunk and larger branches while young (Llifle); "covered with sharp conical prickles when young and gradually become thorn-less as it matures" (NParks); old trunks lose them and young high branches keep them (FLAAR, maya-archaeology.org).
- Silk floss: prickles "abundant in the first years of the tree's life and become more dispersed as it gets older" (Google Arts & Culture); fewer with age (World Agroforestry, *Ceiba speciosa*); the bark is green when young and turns grey (NParks, UF/IFAS ST162).
- Cork spines of a related trunk: 2.2 cm long on average, placed at random and not in rows (Lefebvre and others, Annals of Botany 2022, 10.1093/aob/mcac025).
- Prickle density, 230 to 300 a square metre: counted from photographs with a guessed scale. The most heavily armed trunks look like 500 to 800, counting the small ones. No source gives how long a prickle lasts; 25 years is fitted by eye to the ages above.

Read on the pages themselves on 30 Dec 2026.

- Dog rose: "broad-based, hooked thorns, 3-8mm long" (climbers.lsa.umich.edu/rosa-canina); "strong, curved prickles, on a base 15 mm long" (saps.org.uk/trees/rosacan.htm).
- Blackberry: canes 4 to 10 mm thick with 3 to 10 prickles on every 5 cm, 5 to 11 mm long and on a base 5 to 13 mm wide, straight or curved (Beek 2021, zenodo.org/records/8066992). On a cane 7 mm thick that is 2,700 to 9,100 a square metre.
- Coral tree: no size was found. Its prickles in the stills are guessed from photographs.
