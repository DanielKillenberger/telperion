---
id: a-distant-tree-keeps-its-twigs-as-bark-not-as-leaf
title: A distant tree keeps its twigs as bark, not as leaf
---

## Goal
A tree in our forest looks the same from afar as it does near: its thin twigs stay twigs, in the colour of its bark, and its leaves keep their own size. Today a distant tree with many twigs and few leaves turns into a leafy one with large, pale leaves.

## What was measured (27 Dec 2026)
Beyond a certain distance the forest leaves out every twig under 14 mm radius (`thinnest_far`, `crates/telperion-render/src/forest/curve_arena/pack.rs`) and widens the leaves until they hide as much sky as leaves and missing twigs did together (`Bearer::of`, `crates/telperion-render/src/forest/tree/blossom.rs`; `crown_levels`, `crates/telperion-core/src/pipeline/steps/levels.rs`).

- Thin twig area over leaf area, by tree: an old lantern-shaped tree with few leaves 2.63, big sagebrush 0.51, American witch hazel 0.22, hawthorn 0.12, umbrella thorn 0.11.
- The lantern tree at 14 m: twigs 11.1 m2, leaves 4.2 m2, so its leaves are drawn as 12.4 m2.
- A trial that keeps one twig in four, four times as wide and in its own bark, brings back the true picture for the lantern tree and the umbrella thorn. On sagebrush four times is too coarse: the widening needs a limit.
- Two simpler answers were tried and fail: letting the leaves carry only part of the twigs (a share of 0.5 still draws the sagebrush as a leafy bush), and drawing every twig (the lantern tree goes from 421 runs to 21,287, the cypress from 169 to 224,306).
- The Italian cypress at 68 m is this same fault, found from a run: its twigs hide 4,180 of the 4,266 samples the whole tree hides, its leaves stand for them, and no leaf may be drawn more than about 20 times as wide (`solved`, `steps/solve.rs`). At that width its groups of 0.14, 0.27 and 0.54 m hide 4,109, 2,959 and 2,068 samples: the wider the group, the barer the tree. At 68 m the two widest are drawn.

## Acceptance Criteria
- R1: A distant tree's leaves are widened only for leaves that are not drawn. No twig area goes into leaf area anywhere.
- R2: Distant twigs are the tree's own, chosen from what it grew, drawn wider in their own bark so that they hide the sky the left-out ones hid. The widening has a limit; beyond it more twigs are kept.
- R3: Further out the twigs get fewer and wider in steps that do not show while walking.
- R4: The rule is one, for every tree by its own twig and leaf areas. No species and no kind of tree is named.
- R5: A test compares the distant tree with the full tree from the same camera, in covered sky and in colour, for the five trees above, and fails on today's code.
- R6: The Italian cypress at 68 m: the cause is found from a run. It is repaired here when it is the same rule, or gets its own spec when it is not.
- R7: Memory and time per frame for the Landscape page's forest are measured before and after on the same machine. A cost over 5 % is brought to the host before review.
- R8: The live pages are checked in a browser, streaming included.
- R9: Before and after pictures of the five trees and of the forest page are shown to the owner before the merge.

## Boundaries
- No pictures of trees and no stand-ins: distant trees come from the growth itself.
- The steps for Three.js (`buildThreeSteps`) are looked at only where they share the rule.

## Decision Context
### The rule
Two crowns, two sums. Leaves are solved against leaves, twigs against twigs, and neither knows of the other.

1. **Leaves.** Each group of leaves is one leaf, as wide as makes all groups hide what all leaves hide by themselves. No wood enters the sum. `Bearer`, `ClusterSpan::for_twigs` and the `near` width go.
2. **Twigs.** A twig is a run the far tree leaves out (`thinnest_far`, under 14 mm). Twigs are parted into boxes by halving, as leaves are. In each box the longest twig stays where it is and takes the width of all: half its width `h = Σ rᵢ lᵢ / L`, for the box's twigs of radius `rᵢ` and length `lᵢ` and its own length `L`. The core already gathers twigs so for the steps (`steps/wood.rs`), and the forest reads the same code. All sticks of one size are then widened by one factor, until they and the thick wood hide what all the wood hides.
3. **The limit.** A stick may be at most 1/12 of its box in half width. A box is split on screen before it is 11 pixels wide, so a stick is never wider than two pixels there. A box whose stick would be thicker is halved, so more twigs are kept, and twigs in one and the same place are parted by their number. The one factor counts too: where it would widen a stick for many twigs past the limit, that box is halved as well and the factor found again, so more twigs are kept instead. Only a twig alone in its box is held back by the limit, and one that is wider by itself stays as it is.
4. **Steps.** The boxes come in four sizes, each twice the last, the finest 1/32 of the tree's longest side. With `S` the smooth step from 8 to 11 pixels, a stick of box size `s` is drawn `(1 − S(s·p)) · S(2s·p)` as wide at `p` pixels a metre. Because `2s·p ≥ 11` wherever `s·p > 8`, at most two sizes are ever drawn at once and their widths add up to one, so the hidden sky does not change while one hands over to the next. A twig alone in its box is the same one in both sizes, and two strips in one place hide no more than the wider: so the wider size draws the one side of the full width and the finer the other. The finest never splits, the widest never gives way.
5. **Near trees.** A tree among the near ones draws its own twigs as its detail glides in, a stroke of half a pixel wide at least, so wider than they are. Where the full tree draws a twig of the stick's mean radius `r` `D` wide (`ribbon_width`, asked with the same numbers), and the glide has it `d` wide so far, the stick is drawn `(max(r, D) − d) / r` as wide beside it. So the two add up at every point of the glide. A tree too small on screen to be a near one keeps the true width `r`: `D` comes in while the finest boxes grow from 2 to 5 pixels, a tree of 64 to 160 pixels. A near tree's detail begins at 320. No stick is widened past 3 pixels in this way, or the umbrella thorn's fine twigs turn into bars. Without this a birch at 30 m went from 0.83 to 0.99 of the full tree's cover on its way in; with it, it stays between 0.95 and 0.99. It first came in from 4 to 11 pixels, which left a young cherry at 30 m with 0.91 of the full tree's cover. A sapling, whose far wood holds every twig, follows the same line.
6. **Depth.** A stick is drawn further from the eye than it lies, by its box's width times `(L / (L + T))²`, and as much wider as keeps its width on screen. `L` is what the tree's leaves, petals and fruit hide from all sides on the mean, half their area, and `T` what its thin twigs do, a quarter of pi of theirs. A twig has its own leaves all round it, while one stick for a whole box lies before half of theirs; a crown of bare twigs has none to stand behind. None sinks below the tree's foot. Cover does not change. The square is fitted: where leaves are few most twigs have none before them, and the plain share draws the lantern of few leaves, for which it is a half, 0.22 too red at 17 m where 0.20 is allowed; squared, 0.19. A crown full of leaves has a share of 0.85 to 0.94 and loses little. Tried: the share of the sky a twig does not see instead, which left the Yoshino in blossom at 0.89 of the true picture's green at 50 m against the sun, since nearly all its twigs see the sky; and the whole box for every tree, which gives the Yoshino 0.96 but draws the lantern of few leaves a quarter too bright.
7. **Bark.** A stick carries two widths: the mean radius of its twigs, by which its bark's age and colour are read as on any wood, and the half width it is drawn with. Far off no least width is added, so what it hides is what its twigs did.
8. **Shade and reflections.** Both are drawn from the far wood that never changes, not from the picture's own. Until now the leaves cast the twigs' shade; with leaves alone the cypress cast almost none. The sticks of the widest boxes join that wood, as tubes of three sides that turn with a felled crown. A sapling whose far wood already holds every twig gets none.
9. **Needles.** Far off a needle shoot is three crossed strips, six triangles, and each looked square to the shoot, where its needles lean along it. Against a low sun such strips take a third of the sunlight its needles take. Each strip now leans from one end to the other over the range its needles' leans have (`steps/facing.rs`), which is the rule the three.js steps follow already. A leaf whose coarsest mesh is made of its own corners is not touched. Counted over all shoots of a spruce of 30 years, eye level, sun 14 degrees up behind the tree: the needles take 0.050 on the direct term, the strips 0.018 before and 0.065 now; with the sun behind the eye 0.545, 0.615 and 0.555. A Scots pine: 0.040, 0.017 and 0.029. Beech groups were right before, 0.024 for 0.024.

### What it costs
A stick is 16 bytes: two ends in 16 bits an axis within the box of all twigs, its limb, its two widths and its sky. It lies behind the tree's other points, so the card needs no new buffer. At 1/32 of the tree the finest size has about 4,000 sticks on a 20-year tree of the Landscape page, all four about 6,000: under 100 KB a tree. Each size is a job of its own, and a picture asks only for the sizes some part of the tree is drawn in, one or two far off, so the others are not even counted.

### Why not
- **Limit how much twig a leaf may carry:** tried, still draws bark as leaf.
- **Draw every twig:** tried, 50 to 1,300 times the runs.
- **Give the twigs to the leaves' groups and draw them there in bark colour:** shares their selection, but needs a third leaf material and loses the bark's own shading.
- **#428 is not touched:** it cuts the near wood of the Three.js forest from the tree's surface. This change adds a reader of the gathering in `steps/wood.rs` and leaves what the Three.js steps draw as it is.

- Asked for by the host on 27 Dec 2026 from a fault found while filming trees from across the whole tree space.
- A distant tree is never a stand-in (owner, 22 Dec 2026).

## The hawthorn (R5)
The old code passes the hawthorn's test, so four of the five trees are red on it and not five; the host accepted this on 27 Dec 2026. Old code: cover 0.95 to 1.06, green 0.88 to 1.07 of the true picture's, with 0.91 to 1.02 for the full tree from the same camera. Its fault, single leaves too large, is one of shape, which cover and colour do not see.

## A bare oak under a roof (27 Dec 2026)
`volumetric_sky` held one far oak's wood to be 0.015 darker under a roof; it read 0.026 on master and 0.0147 with the twigs. That is the twigs being there. In the studio, which draws all the wood, at eight times the size, the same oak changes 1,205 pixels by 0.021; a far one with its twigs, at that size, 1,298 by 0.018, and master's 613 by 0.026. A pixel a twig half fills darkens half as much. Of 17 oaks 2 are now under the bar by themselves. The bar stays and holds the mean of eight, 0.0205. The test does not see the twigs alone: were they to forget the roof, the limbs would keep the mean at 0.0162.

## Follow-up, not built here
**A near tree keeps its twigs' darkness past 50 m** (proposal; the host asked for it on 27 Dec 2026). A near tree draws its own twigs, and past 50 m it leaves out those thinner than a pixel. A cherry in blossom is then 1.27 to 1.34 times as bright at 79 to 91 m as on the true picture of 400 pixels a metre. A spruce at 50 m is not: there the full tree is close to the truth. The gathered twigs of this change already stand in where a near tree's own twigs go, so first find out whether any near tree on the live pages is still drawn without either. A bare young birch, whose twigs near by are drawn several times as wide as they are, also loses about 60 % of its cover between 28 and 44 m, where that widening ends; the same spec can spread that over a longer way.

## Open Questions
- None. Four sizes of box are enough: the walk in `far_cover/twigs.rs` finds no step.
