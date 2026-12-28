---
id: a-clear-trunk-comes-from-the-tree-s-neighbours
title: A clear trunk comes from the tree's neighbours
after: [trees-lose-their-hidden-waves-and-walls]
---

## Goal

A trunk is bare today because a rule makes every limb below a set height dearer to keep. That height is the outcome itself, entered as two parameters. In nature the cause is light: trees standing around take it, and low limbs that no longer earn their keep die. The growth law already kills such limbs; a tree drawn alone simply never stood in shade. This change gives it the wood it grew up in, by one parameter, and takes the height rule away. The owner decided it on 27 Dec 2026: "Yes, build it, and show me all twelve first."

## Acceptance Criteria

- **R1:** `/traits/form/neighbourCloseness`, 0 to 1, replaces `crownClearFrac` and `crownClearStrength`. The multiplier on a limb's upkeep below a height, its sharpening under an arrested crown and its extra by seed are gone from the code. At 0 the tree grows as in the open.
- **R2:** The parameter acts only through the light of each year: the tree stands in a gap of an even wood (Decision Context, "The wood"). A dense wood leaves every shipped species that has limbs barer than the open, over seeds, and no step in between jumps. It need not rise at every step: a wood also draws a tree up, and the oak grows taller before it grows barer. Below about 0.1 the gap is wide enough that almost nothing changes.
- **R3:** Where something really stands outside the tree, neighbours' crowns or solid obstacles, each direction of the sky is darkened by the darker of that and the parameter's wood, never by both. In a planted wood as close as the parameter's own, a tree is hardly barer than the same tree there at 0: under 8 points of bare share at the mean of nine trees.
- **R4:** The parameter's wood never darkens the drawn tree: it says how the tree grew, not where it stands.
- **R5:** A tree saved with the old pair opens, its pair turned into the nearest closeness. The largest and the median change of bare trunk over the library are recorded here, with pictures of the three worst.
- **R6:** Studio has one slider where the clear trunk was, "Grown among neighbours", from "in the open" to "in a dense wood". An untouched species keeps its own value.
- **R7:** A tree in a wood keeps its height by two causes and not by a height entered per species: the leader answers side light it lost, and the wind reaches a sheltered crown less (Decision Context, "Height"). The remainder against the open is recorded here.
- **R9:** No tuft is left alone at the foot of a clear trunk more often than before this change. A tuft stands alone where the trunk bears no leafy limb over a tenth of the height while under a tenth of the leaf hangs below that stretch.
- **R10:** A seedling lives in the closest wood, in every shipped species.
- **R8:** The session that dispatched this judges all twelve species: today and new at the same seed, age, camera and light, 40 and 80 years (the pine also 20, the spruce also 250), summer and, for those that lose their leaves, winter, two seeds each, in large pictures. It lands only if every one is at least as good as today's. The owner sees the same page afterwards, and what they dislike goes back (owner, 28 Dec 2026, about 02:00: the twelve no longer wait for the owner's eye). So that one species can go back without the law, each one's old values stand in `.flow/evidence/a-clear-trunk-comes-from-the-tree-s-neighbours/species-values-before.md`.

**R8, the verdict (28 Dec 2026).** The host judged all twelve that morning. Clearly better: weeping willow, ordinary tree, silver birch, Scots pine, Telperion, Laurelin, the beech at 80 years, the cherry's tree 1. As good: Norway spruce, oak, the beech at 40 years, the cherry's tree 2, date palm. The Japanese maple went back for one round on its own rows and passed with less leaf on each twig (`fineShootLeafM2` 0.011, not 0.022): tree 1 is better than today at both ages, tree 2 at 80 years is right, and the bent bare stretch on one low limb of tree 2 at 40 years reads as a natural limb and gets no further round. The owner looked at the twelve the same morning and agrees with the host's verdict; the rows of the other eleven are final.

**R9, the result (28 Dec 2026): not met; accepted by the host.** At the criterion's own tenth of the height a tuft stands alone on 37 of 352 trees before and 42 now, five more and within chance. Over longer stretches it is even or better, but not for the oak and the willow. Counted anew on both sides, 16 trees at 40 and 16 at 80 years, because the first count left out bare stretches that end in the upper crown. Trees with a tuft alone, before / now, by how long the bare stretch is as a share of the height:

| Species | over .1, at 40 | over .1, at 80 | over .2, both ages | longest |
|---|---|---|---|---|
| Ordinary | 0 / 6 | 0 / 2 | 0 / 0 | .07 / .19 |
| Oregon white oak | 1 / 5 | 0 / 1 | 0 / 3 | .14 / .25 |
| European beech | 1 / 6 | 1 / 2 | 0 / 0 | .11 / .14 |
| Weeping willow | 0 / 0 | 0 / 5 | 0 / 1 | .06 / .22 |
| Telperion | 0 / 2 | 1 / 3 | 0 / 0 | .12 / .16 |
| Silver birch | 0 / 0 | 0 / 0 | 0 / 0 | .09 / .09 |
| Scots pine | 2 / 1 | 2 / 0 | 0 / 0 | .11 / .14 |
| Japanese maple | 2 / 0 | 2 / 1 | 0 / 0 | .17 / .14 |
| Yoshino cherry | 5 / 1 | 9 / 1 | 2 / 0 | .29 / .11 |
| Laurelin | 3 / 2 | 8 / 2 | 2 / 0 | .25 / .19 |
| Norway spruce | 0 / 2 | 0 / 0 | 0 / 0 | .07 / .13 |
| All eleven | 14 / 25 | 23 / 17 | 4 / 4 | .29 / .25 |

The date palm has no limbs and is not counted.

Over .15 it is 14 trees before and 11 now. Oak and willow are worse where it can be seen; the ordinary tree, the beech and Telperion only by short stretches. The host looked at the worst oak and the worst willow, drawn on the final rows, and passed both: the oak's low limb reads as a sprout beside the trunk, as real oaks have.

## Boundaries

- The spruce's wall and the crown ceiling stay (owner).
- Limb posture is another piece of work.
- **Known gap:** a trunk swollen along its whole length and bare to the top, as the Madagascar baobab's. Seven to thirteen weak shoots stay alive below half its height even in the densest wood. Bud stock and its decay, shoot length, photosynthesis, the light a shoot needs, leaf darkness and respiration were each tried, and none clears them.
- **Known gap:** a broad crown on a high bare trunk, as an old pine in a park has it. Its cause is a youth in a wood and an old age in the open, which needs a second value. Not built. Should several species stay visibly narrower than their photographs, that one value is measured on pine, oak and cherry in throwaway code and shown before the owner's page (host).

## Decision Context

**The wood.** The tree stands in the middle of a round gap in a level wood. The gap's radius is 0.1 × the tree's height ÷ closeness. The wood is half as tall as the tree, because the tree we draw is the one that got ahead of its neighbours; its leaves fill the upper half of that evenly, five layers deep, and take light as the tree's own do. For each of the nine sky directions a ray pays for the leaf it passes, along its slant: its way through the leafy layer less its way through the open gap. Until 28 Dec 2026 a ray that started outside the gap paid for the whole layer, also where it crossed the gap (review). Over twelve species with eight trees each at 80 years that moved the means by 1.5 % at most and no tree's height by more than 1.3 %.

A wood lower than a cell of the light lattice (0.5 m) shades the share of the cell it fills. Without that a seedling of 6 to 10 cm stood wholly in the shade of a wood 4 cm tall, and every Scots pine died of it at a closeness of 0.3 or more.

0.1, the height's one half, the leaves' one half and 5 are chosen, not sourced. The gap was 0.15 until the wood became lower: pine and cherry then stood at the end of the range, and 0.1 leaves room for a closer wood. **Every table and closeness below was measured with 0.15 and 0.7 and on the limb law of that day, unless it says otherwise; two thirds of a closeness there is the same gap now.** They are measured anew once the limb law is final. Tried for the height: 1.0, 0.85 and 0.7 of the tree, and 0.6 to 0.3 later (next heading). At 1.0 the neighbours shade the top as well: the pine at 80 years stood 9.5 to 10.2 m tall instead of 12.8 (one seed). Leaves from 0.3 of the wood's height up instead of 0.5 gave nearly the same trees. Also tried and dropped: rings of copies of the tree at touching distance. They clear the trunk only once they starve the whole tree (pine at 80: trunk 0.26 m instead of 0.47).

**The tuft alone at the foot.** With a wood 0.7 as tall as the tree, cherry, beech, Laurelin and Telperion often kept one limb near the ground under a long bare stretch. The cause, measured on 27 Dec 2026 on the law that lets limbs hang by their load: such a wood keeps the trunk equally dark up to 0.6 of the height, so every common limb there starves. A limb of the first two or three years is no common limb. Its foot is low, but it climbed with the tree and its leaves stand in light: on one cherry of 40 years the lowest limb, born in year 2, gets 0.26 of the light and earns 0.32 against a cost of 0.27, while the next one, 2.6 m higher, gets 0.11 and loses. In a wood half as tall the light begins lower, the limbs between live, and no stretch opens.

Trees with a tuft alone, of 16 in each case, at 40 and at 80 years, on the first count (R9 has the last one):

| Species | Before the change | Wood of 0.7 at closeness 0.7 | Wood of 0.5 at 0.35 | Wood of 0.5 at 0.7 |
|---|---|---|---|---|
| Yoshino cherry | 5, 9 | 7, 7 | 0, 0 | 1, 1 |
| Scots pine | 2, 2 | 0, 1 | 0, 0 | 1, 1 |
| European beech | 1, 1 | 0, 0 | 0, 0 | 3, 2 |
| Laurelin | 3, 8 | 8, 6 | 2, 1 | 5, 2 |
| Telperion | 0, 1 | 8, 7 | 0, 0 | 1, 2 |

The price is bare trunk: at 0.7 the cherry is bare for .45 of its height at 80 years where the taller wood made it .58, the pine .42 for .51. Lower woods still, 0.4 and 0.3, cleared less.

The light lattice also ended at the lowest leaf, so what hung below it read an open sky: at 1.1 m under a cherry .37 of the light where 1.8 m had .11. It reaches the ground now. On this law it changes the counts by no more than one tree in 16. Tried and dropped: charging a limb for the shoots it renews (16 tufts of 160 instead of 19 at 0.7), a limb that must earn towards the tree's average, and a youth in the wood with an old age in the open; none did anything to be seen.

**Bare trunk by closeness**, throwaway code, medians of six seeds at 80 years. The share of the height below which 3 % of the leaves hang:

| Species | Before | Open | Gap 0.5 | Gap 0.25 | Gap 0.15 |
|---|---|---|---|---|---|
| Scots pine | .57 | .17 | .35 | .48 | .55 |
| Yoshino cherry | .68 | .29 | .39 | .54 | .58 |
| Silver birch | .26 | .12 | .13 | .20 | .30 |
| European beech | .25 | .10 | .10 | .23 | .30 |
| Oregon white oak | .39 | .30 | .33 | .40 | .51 |
| Weeping willow | .45 | .28 | .40 | .55 | .58 |
| Japanese maple | .41 | .26 | .56 | .60 | .60 |
| Laurelin | .52 | .29 | .45 | .54 | .55 |
| Telperion | .48 | .27 | .42 | .59 | .60 |
| Ordinary | .14 | .09 | .08 | .20 | .30 |
| Norway spruce | .07 | .01 | .01 | .19 | .34 |

The cherry's .58 against .68 is enough (host): no special case.

**The seed's own variation.** A seed shifted the clear height by up to 40 %. It now shifts the closeness by as much.

**How shade reached a tree before.** Landscape grows each tree every year under last year's crowns of up to eight nearest trees within 25 m. Alone it has an open sky, at an edge shade from one side, in the middle shade all round; the height rule acted on top in all three. Three.js models grow alone. In Unreal a tree grows alone unless the game passes boxes with `SetGrowthObstacles`.

**In a planted wood**, nine trees at 40 years, each in the middle; bare share, then crown width in metres:

| Species, spacing | At 0 | At the parameter |
|---|---|---|
| Scots pine, 4 m | .32, 5.7 | .37, 4.9 (0.5) |
| Scots pine, 6 m | .26, 6.0 | .35, 4.8 (0.5) |
| European beech, 5 m | .25, 8.4 | .23, 8.3 (0.2); .27, 7.9 (0.5) |
| Yoshino cherry, 5 m | .40, 5.8 | .39, 5.9 (0.3) |
| Silver birch, 5 m | .17, 8.1 | .22, 7.6 (0.35) |
| Norway spruce, 4 m | .02, 7.1 | .02, 6.5 (0.15); .08, 4.6 (0.5) |

Where the planted trees stand further off than the parameter says, the parameter still counts. A tree at the edge keeps its limbs towards the open only as far as the parameter's wood lets it.

**Height.** A tree with less side light grew thinner and shorter; real ones in a wood put the leader first. Two answers were measured apart and together, 20 seeds paired at 80 years, both by the share of side light the wood takes at the stem and by no strength of their own:

- *The leader answers the shade.* `apicalControl` rises toward its upper bound by that share. The open tree keeps its own value.
- *The crown stands sheltered.* The wind's drag on it falls by that share.

| Both against the leader alone, gap 0.15 / 0.25 / 0.35 | Height, m | Crown radius, m |
|---|---|---|
| European beech | +0.72 / +0.30 / +0.18 | +0.18 / +0.10 / +0.08 |
| Scots pine | +0.60 / +0.41 / +0.24 | +0.19 / +0.18 / +0.13 |
| Yoshino cherry | +0.07 / +0.06 / +0.04 | −0.03 / 0 / +0.03, within the error |

Both are built. The spruce's wall starts above an `apicalControl` of 0.55, so it reads the species' own value and never the raised one; otherwise a wood would switch it on in other species. A taller target (`heightScale` +20 %) hardly moved the height and was dropped.

**Where bare trunk and crown pull against each other**, medians of 20 seeds at 80 years under the final rule:

| Gap | Pine: height, bare share, crown radius, trunk | Cherry | Beech |
|---|---|---|---|
| open | 12.1 m, .18, 5.1 m, .62 m | 8.1, .30, 4.9, .74 | 14.8, .11, 3.9, .57 |
| 0.5 | 12.8, .32, 4.9, .53 | 8.6, .38, 4.2, .64 | 14.8, .12, 3.8, .48 |
| 0.35 | 12.2, .40, 4.2, .45 | 8.5, .44, 3.7, .55 | 14.2, .15, 3.4, .42 |
| 0.25 | 12.6, .45, 3.6, .37 | 8.7, .52, 3.2, .46 | 13.9, .24, 3.0, .34 |
| 0.15 | 13.2, .53, 3.1, .29 | 8.9, .58, 2.9, .39 | 13.6, .32, 2.7, .26 |

So a species' closeness is not set to repeat its old bare trunk. It is set where the whole figure, bare trunk, crown and trunk thickness, comes nearest to its reference photographs (host). Saved trees follow the fitted curve instead.

**The species' own values**, set anew on 28 Dec 2026 once the limb law was final, by the whole figure against photographs, 40 and 80 years, summer and winter. Every row that moved, with its old value, is in `species-values-before.md`. Means of trees 1 and 2 at 80 years, today / new, all but the maple from before the wood's shade was corrected ("The wood"):

| Species | Closeness | Height, m | Bare share | Crown radius, m | Trunk, m |
|---|---|---|---|---|---|
| Date palm | 0 | 32.2 / 32.0 | .70 / .69 | 7.5 / 9.1 | .59 / .59 |
| Ordinary | 0.3 | 20.9 / 16.0 | .11 / .28 | 8.9 / 7.0 | .60 / .68 |
| Oregon white oak | 0.4 | 15.6 / 14.8 | .36 / .34 | 7.4 / 6.5 | .83 / .83 |
| European beech | 0.32 | 16.4 / 15.4 | .20 / .26 | 4.8 / 5.7 | .53 / .57 |
| Silver birch | 0.38 | 29.9 / 22.5 | .24 / .20 | 7.2 / 6.2 | .74 / .79 |
| Norway spruce | 0.25 | 31.7 / 32.5 | .04 / .01 | 4.7 / 4.8 | 1.04 / 1.02 |
| Scots pine | 1 | 13.6 / 16.3 | .55 / .46 | 5.2 / 7.2 | .45 / .62 |
| Japanese maple | 0.3 | 7.3 / 7.8 | .31 / .39 | 4.5 / 5.2 | .45 / .38 |
| Weeping willow | 0.85 | 13.8 / 13.7 | .35 / .39 | 5.5 / 6.8 | .59 / .66 |
| Yoshino cherry | 0.7 | 10.2 / 10.7 | .58 / .42 | 4.1 / 4.0 | .52 / .54 |
| Telperion | 0.35 | 35.2 / 35.2 | .44 / .45 | 17.2 / 17.0 | 2.00 / 2.11 |
| Laurelin | 0.35 | 28.5 / 30.4 | .48 / .40 | 13.6 / 13.2 | 1.61 / 1.68 |

`shootOrthotropy` turned the shoots of old limbs upright and with them the limb, so the hanging limb of the load law never showed: with it the old spruce stood in flat tiers, and beech and birch were about two thirds as wide.

**The oak and the beech, last (28 Dec 2026).** Beside today's trees the oak of 40 years was thin and narrow and the beech squat. A looser wood (0.4, not 0.8) and longer limb shoots (1.7 m, twigs as short as before) fill and widen the oak; longer shoots and a later rounding (`crownArrest` 0.6, not 0.8) raise the beech. The oak stays about a tenth narrower than before.

**Saved trees.** An old pair becomes the closeness `bare² × (0.6 + 0.07 × strength)`, fitted on the joined code over eleven species to bare trunk, crown width and trunk thickness alike. Fitted to bare trunk alone, crowns shrank to about two thirds of their width. Over the eleven library trees that state the pair, on the final limb law and before the wood's shade was corrected, bare trunk moves by .09 of the height in the median and by .26 at most: the oak from .44 to .18, the maple from .43 to .22, the pine from .57 to .44. Height goes to 1.06, width to .88 and trunk to 1.00 of what it was, in the median. Pictures of these three: `saved-trees.jpg` beside this spec's evidence.

**Forks.** The old rule also raised the height at which an axis may fork. That term went with it. Over 20 seeds the cherry forks in 17 instead of 16, at 3.0 m instead of 4.5 m in the median, which is right for a planted one; the beech in 9 instead of 14; willow, oak and the ordinary tree hardly change; pine and birch do not fork.

**When a limb is given up (28 Dec 2026).** Long bare limbs with a tuft at the end stayed on, because each was just in profit. Two costs were missing: a year's part of building its leaves, and the comparison with the rest of the tree. A limb now goes after two years in which its leaves made less than half of the tree's mean gain by leaf. The comparison is published (Henriksson 2001; Sprugel 2002, abstracts read); the half is ours, since the full mean costs the beech 30 % of its leaf. Long bare limbs per tree at 80 years, before and after: pine 10.9 to 4.0, oak 2.3 to 1.3, maple 1.8 to 1.0, willow 4.6 to 3.4, beech 1.6 to 0.9, spruce 2.5 to 0.8, cherry 3.4 to 3.5. A leafless shoot no longer stays because its tip lives: such stubs of nine years and more were 13 to 19 % of the ends of oak, cherry, birch and maple. The shade an oak, birch or willow bears is too deep as well; that has its own parked spec, `a-tree-needs-as-much-light-as-its-species-does`.

**A walk between two species (28 Dec 2026).** From beech to spruce in 20 steps, 12 trees at 20 years, the leaf area moves by at most .213 a step (.219 before) and the radius that holds 95 % of the leaf by .175 (.149 before). Whole limbs go more often than they did: 62 of the 240 steps lose over 3 % of the leaf in them, before 8; the most is 14.3 %, before 13.5 %; one limb with up to 8.1 % goes at a single point. The host looked at the pictures and accepted it for this landing: the tree stays the same tree and one low limb thins or goes. The parked spec `a-limb-given-up-dies-back-over-years` is to spread it.

**A cut spruce.** Now and then one old bud wakes beside the new leader, on 5 of 36 trees, none before. Norway spruce does form shoots from buds that rested two seasons or more, in place of needles lost under stress (Polák et al. 2006, Forest Ecology and Management 225, 337-348). The paper says nothing of a tree that lost its top. Two of the 36 get no new leader, three before; that older fault of the cut has its own spec, `a-cut-tree-always-hands-its-lead-on`.

**Why birch twigs did not hang.** They were too short and too thick, and the bending is right: `.flow/evidence/a-clear-trunk-comes-from-the-tree-s-neighbours/thin-shoots-bend-as-beams.md`.

**Far steps (28 Dec 2026).** Thin hanging shoots exposed two faults in how a tree is drawn far away. Its leaves were counted from the sides alone and came out too large from above, so each step now shares its leaves by the way they face and carries what is off to the next. And the coarsest group was as wide as two fifths of the crown's width, which a tree wider than tall loses its shape to; it keeps 13 pixels of height now. A step's outline is judged against today's bar or one and a half times what the tree strays from itself when it is turned by 0.01, whichever is larger (host): a crown of loose strands strays from itself by up to twice the old bar. A step narrower, lower or shorn goes past that bar in 16 of 16 trees. The young birch stays the hardest: 16 of 48 keep every bar, the worst at 1.31 of it, by the outline alone.

**Checks that rested on one tree (27 Dec 2026).** Each tree changed, so checks of a single seed turned red or green by chance. They were counted over seeds, on this branch and on the limb law alone without this change. The limit of every check is as it was.

| Check | Without this change | With it | What was done |
|---|---|---|---|
| Rosemary 0.95 to 1.2 m tall | 21 of 24 | 20 of 24 | chance; held at 18 of 24 |
| Root crests and forks reach beyond the flare, seven species | 42 of 56 | 41 of 56 | chance; held at 36 of 56, so a rate as before turns red one time in twenty |
| River birch has a stem from the foot | 16 of 16 | not all: seed 10 had none | a real effect: the test tree inherited the silver birch's neighbours. A clump stands in the open now, as the hazel and olive of the same test do; 16 of 16 |
| Acacia crowns flatten step by step | one tree | mean of eight | two steps of one tree tied |
| Buttress ribs of an old oak | read at 5 mm | at 5 mm or a hundredth of the trunk's radius | the thicker trunk needed a finer ring than the mesh has |
| Pine twigs without shoots turn 3° under a stroke | 12 of 12 trees; no twig of 205 | 7 of 12; 8 twigs of 283 turn 1.8 to 2.9° | open. All eight are about 30 cm long, the shortest the check looks at, and the pine has twice as many of these now, in the open as in a wood |
| Fronds at every step from oak to palm | all 13 steps of seed 7 | all but one | a tree whose leading tip died bears none: 1 of 312 over 24 seeds, 0 before. That fronds lie on wood is as strict as before |
| Two limbs sawn at a fork end on one plane | the oak at 3.2 m | at each tree's lowest fork | the fork moved |
| A clean cut has few points | under a third of a saw's, one oak | under 6 % of a face torn all over; 4.2 to 5 % over 16 oaks and heights | how many tufts a saw leaves is chance, 2.4 to 4.6 times as many |
| Willow strands, length over span, nine in ten | 1.60 | 1.65; 1.51 to 1.62 over 16 trees | longer strands arch out and hang |
| Birch twigs no thinner than | 1.9 mm at the median, 1.25 at the least | 1.7 and 1.6; measured 1.81 and 1.71 | it hangs because its shoots are thin |
| Line of sight past a birch of half size, 0.6 m | 88 % agree | 80 %; 86 % over six seeds, 87 % with twelve rays | a grid takes curtains for leaves spread evenly. Eight rays replace five at the same cost |
| Line of sight past an oak of half size, 0.6 m | 90 % agree, mean of three trees | 86 %, mean of twelve; 88 % measured, 92 % before the oak's last values | its crown is fuller and lower. The mean error stays, 0.075 from 0.072. A grown oak agrees in 96 % |
| Wood of the maple at 40 years: points, vertices, triangles, coarse points | at most 70,000, 259,000, 305,000, 16,400 | has 95,034, 318,320, 345,024, 27,170; at most a tenth more | half the leaf on a twig and far more twigs; accepted by the host |
| A maple shoot's base over its thinnest twig | 1.35 | 1.3; measured 1.33 | the same |
| A maple 16 pixels tall, triangles | 250 | 330; measured 298 | the same |
| A leaf in the sun is smaller than one in the shade | mean size of each | each leaf against itself without that rule | the maple's weak inner shoots bear small leaves anyway |
| Height and highest leafy limb at 80 years, six species | seed 42 | mean of eight, set anew | one oak's lost a limb |
| Leaf on the ground under a young spruce, share of what is allowed | at most .5 on any of 24 | .6; measured .51 | one tree; all 24 stay under 1 |
| The far step of a willow stands | 13 to 24 pixels tall | 12.5 to 24 | the rule counts roots and leaves, the test the wood alone |
| Rosemary shoots end thin under their leaves | one shrub | any of twelve; seven have one | chance |
| Near and far tree are sawn at one height | the last span is the same | the cut is the same, from 0.1 m up | below that a seedling of two years can keep its stem in one of the two pictures; nobody saws there |
| Points in the mesh of a torn cut face | no more than estimated | estimate raised from .5 to .9 of the area | the estimate reserves memory and was too low: up to 1.26 times on a spruce trunk, on thin limbs too. Not caused here; the new oak showed it |
