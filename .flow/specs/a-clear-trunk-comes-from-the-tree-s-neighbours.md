---
id: a-clear-trunk-comes-from-the-tree-s-neighbours
title: A clear trunk comes from the tree's neighbours
after: [trees-lose-their-hidden-waves-and-walls]
---

## Goal

A trunk is bare today because a rule makes every limb below a set height dearer to keep. That height is the outcome itself, entered as two parameters. In nature the cause is light: trees standing around take it, and low limbs that no longer earn their keep die. The growth law already kills such limbs; a tree drawn alone simply never stood in shade. This change gives it the wood it grew up in, by one parameter, and takes the height rule away. The owner decided it on 27 Dec 2026: "Yes, build it, and show me all twelve first."

## Acceptance Criteria

- **R1:** `/traits/form/neighbourCloseness`, 0 to 1, replaces `crownClearFrac` and `crownClearStrength`. The multiplier on a limb's upkeep below a height, its sharpening under an arrested crown and its extra by seed are gone from the code. At 0 the tree grows as in the open.
- **R2:** The parameter acts only through the light of each year: the tree stands in a gap of an even wood (Decision Context, "The wood"). A dense wood leaves every shipped species that has limbs barer than the open, over seeds, and no step in between jumps. It need not rise at every step: a wood also draws a tree up, and the oak grows taller before it grows barer. Below about 0.15 the gap is wide enough that almost nothing changes.
- **R3:** Where something really stands outside the tree, neighbours' crowns or solid obstacles, each direction of the sky is darkened by the darker of that and the parameter's wood, never by both. In a planted wood as close as the parameter's own, a tree is hardly barer than the same tree there at 0: under 8 points of bare share at the mean of nine trees.
- **R4:** The parameter's wood never darkens the drawn tree: it says how the tree grew, not where it stands.
- **R5:** A tree saved with the old pair opens, its pair turned into the nearest closeness. The largest and the median change of bare trunk over the library are recorded here, with pictures of the three worst.
- **R6:** Studio has one slider where the clear trunk was, "Grown among neighbours", from "in the open" to "in a dense wood". An untouched species keeps its own value.
- **R7:** A tree in a wood keeps its height by two causes and not by a height entered per species: the leader answers side light it lost, and the wind reaches a sheltered crown less (Decision Context, "Height"). The remainder against the open is recorded here.
- **R9:** No tuft is left alone at the foot of a clear trunk more often than before this change. A tuft stands alone where the trunk bears no leafy limb over a tenth of the height while under a tenth of the leaf hangs below that stretch.
- **R10:** A seedling lives in the closest wood, in every shipped species.
- **R8:** The owner sees all twelve species before any merge: today, new and in the open, two seeds each, same age and camera, one large picture at a time, with height, crown radius, trunk thickness and bare share, and a plain word where the new tree is worse.

## Boundaries

- The spruce's wall and the crown ceiling stay (owner).
- Limb posture is another piece of work.
- **Known gap:** a trunk swollen along its whole length and bare to the top, as the Madagascar baobab's. Seven to thirteen weak shoots stay alive below half its height even in the densest wood. Bud stock and its decay, shoot length, photosynthesis, the light a shoot needs, leaf darkness and respiration were each tried, and none clears them.
- **Known gap:** a broad crown on a high bare trunk, as an old pine in a park has it. Its cause is a youth in a wood and an old age in the open, which needs a second value. Not built. Should several species stay visibly narrower than their photographs, that one value is measured on pine, oak and cherry in throwaway code and shown before the owner's page (host).

## Decision Context

**The wood.** The tree stands in the middle of a round gap in a level wood. The gap's radius is 0.1 × the tree's height ÷ closeness. The wood is half as tall as the tree, because the tree we draw is the one that got ahead of its neighbours; its leaves fill the upper half of that evenly, five layers deep, and take light as the tree's own do. For each of the nine sky directions a ray leaves the gap at some height and pays for the leaf above it along its slant.

A wood lower than a cell of the light lattice (0.5 m) shades the share of the cell it fills. Without that a seedling of 6 to 10 cm stood wholly in the shade of a wood 4 cm tall, and every Scots pine died of it at a closeness of 0.3 or more.

0.1, the height's one half, the leaves' one half and 5 are chosen, not sourced. The gap was 0.15 until the wood became lower: pine and cherry then stood at the end of the range, and 0.1 leaves room for a closer wood. **Every table and closeness below was measured with 0.15 and 0.7 and on the limb law of that day, unless it says otherwise; two thirds of a closeness there is the same gap now.** They are measured anew once the limb law is final. Tried for the height: 1.0, 0.85 and 0.7 of the tree, and 0.6 to 0.3 later (next heading). At 1.0 the neighbours shade the top as well: the pine at 80 years stood 9.5 to 10.2 m tall instead of 12.8 (one seed). Leaves from 0.3 of the wood's height up instead of 0.5 gave nearly the same trees. Also tried and dropped: rings of copies of the tree at touching distance. They clear the trunk only once they starve the whole tree (pine at 80: trunk 0.26 m instead of 0.47).

**The tuft alone at the foot.** With a wood 0.7 as tall as the tree, cherry, beech, Laurelin and Telperion often kept one limb near the ground under a long bare stretch. The cause, measured on 27 Dec 2026 on the law that lets limbs hang by their load: such a wood keeps the trunk equally dark up to 0.6 of the height, so every common limb there starves. A limb of the first two or three years is no common limb. Its foot is low, but it climbed with the tree and its leaves stand in light: on one cherry of 40 years the lowest limb, born in year 2, gets 0.26 of the light and earns 0.32 against a cost of 0.27, while the next one, 2.6 m higher, gets 0.11 and loses. In a wood half as tall the light begins lower, the limbs between live, and no stretch opens.

Trees with a tuft alone, of 16 in each case, at 40 and at 80 years:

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

**The species' own values.** The repository has photographs of beech, spruce, oak, birch and palm (`.flow/references/`), nearly all of trees that grew in the open with low crowns. Pine, cherry, maple and willow have none, so those follow the written dossiers (`docs/demo/rehearsal-dossiers/`) and are the less certain ones.

| Species | Closeness | Why |
|---|---|---|
| Date palm | 0 | no limbs; unchanged |
| Oregon white oak | 0 | field oaks carry limbs from a fifth to a quarter up |
| Weeping willow | 0 | the dossier asks for no clear bole |
| Norway spruce | 0.15 | skirts to the ground; keeps the figure the owner accepted |
| Ordinary | 0.15 | the default: a tree with room |
| European beech | 0.3 | field beeches are bare for about a tenth; at 0.2 leaves hid the foot of the trunk |
| Laurelin, Telperion | 0.3 | their broad crowns matter most; at 0.2 a limb of Laurelin lay on the ground |
| Japanese maple | 0.25 | |
| Yoshino cherry | 0.5 | planted trees show a short clear trunk; at 0.3 blossom hung to its foot |
| Silver birch | 0.35 | bare for .15 to .22 in the photographs |
| Scots pine | 0.5 | the dossier asks for a clear bole of half to two thirds; more would make it a pole |

**Saved trees.** An old pair becomes the closeness `bare² × (0.45 + 0.05 × strength)`, fitted to bare trunk, crown width and trunk thickness alike. It gives the cherry, pine, Laurelin and Telperion of today what was chosen for them by eye. Fitted to bare trunk alone, crowns shrank to about two thirds of their width; with bare trunk counting twice, a saved cherry's crown still fell from 3.6 to 2.2 m.

**Forks.** The old rule also raised the height at which an axis may fork. That term went with it. Over 20 seeds the cherry forks in 17 instead of 16, at 3.0 m instead of 4.5 m in the median, which is right for a planted one; the beech in 9 instead of 14; willow, oak and the ordinary tree hardly change; pine and birch do not fork.

**Checks that rested on one tree (27 Dec 2026).** Each tree changed, so checks of a single seed turned red or green by chance. They were counted over seeds, on this branch and on the limb law alone without this change. The limit of every check is as it was.

| Check | Without this change | With it | What was done |
|---|---|---|---|
| Rosemary 0.95 to 1.2 m tall | 21 of 24 | 20 of 24 | chance; held at 18 of 24 |
| Root crests and forks reach beyond the flare, seven species | 42 of 56 | 41 of 56 | chance; held at 36 of 56, so a rate as before turns red one time in twenty |
| River birch has a stem from the foot | 16 of 16 | not all: seed 10 had none | a real effect: the test tree inherited the silver birch's neighbours. A clump stands in the open now, as the hazel and olive of the same test do; 16 of 16 |
| Acacia crowns flatten step by step | one tree | mean of eight | two steps of one tree tied |
| Buttress ribs of an old oak | read at 5 mm | at 5 mm or a hundredth of the trunk's radius | the thicker trunk needed a finer ring than the mesh has |
| Pine twigs without shoots turn 3° under a stroke | 12 of 12 trees; no twig of 205 | 7 of 12; 8 twigs of 283 turn 1.8 to 2.9° | open. All eight are about 30 cm long, the shortest the check looks at, and the pine has twice as many of these now, in the open as in a wood |
