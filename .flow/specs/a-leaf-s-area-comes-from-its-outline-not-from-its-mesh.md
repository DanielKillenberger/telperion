---
id: a-leaf-s-area-comes-from-its-outline-not-from-its-mesh
title: "A leaf's area comes from its outline, not from its mesh"
after: [a-norway-spruce-is-as-full-as-a-healthy-one-in-the-open]
---

## Goal
How finely a leaf is drawn never changes how many leaves a tree carries.

## What was measured (27 Dec 2026)
A tree divides the leaf area it grew by the area of one leaf, and that area is read off the leaf's mesh. A mesh with fewer sections cuts the outline smaller, so the same tree carries more leaves. On the Norway spruce `/element/axialSegments` going from 5 to 6 changes the needle count by 4.1 % (157,997 to about 151,470). Every other row moved it by at most 0.03 %. In a blend the row jumps by a whole number, so the tree jumps with it one millionth of the way towards any other species. Beech, cherry and others have entries in `apps/studio/tree-space-walk.test.ts` for the same reason.

## Acceptance Criteria
- R1: One leaf's area is computed from its outline and its rows, to a stated accuracy, and does not depend on how many sections or sides its mesh has. A test varies the mesh rows over their range and finds the same leaf count.
- R2: The mesh keeps the outline's area: a coarse leaf covers as much as a fine one, or the difference is measured and stated.
- R3: The entries in the walk test that exist for this reason are removed, and the test passes at its general limit.
- R4: For every shipped tree the change in leaf count, height and width is tabled. Trees that change visibly are shown to the owner before the merge.
- R5: The time to grow a tree is not longer.

## Boundaries
- No new parameter, no species named in the rule.
- Whether the mesh rows belong among a tree's properties at all is decided in `the-engine-s-settings-leave-the-tree-s-properties`.

## Decision Context
- Found by the builder of the fuller spruce; the host split it off on 27 Dec 2026 because it touches every tree.

## Open Questions
- The cherry's leaf count steps by 1.9 % a millionth of the way towards the spruce and the pine. It stepped by 1.4 % before this change; the cause is unknown.

## Result (28 Dec 2026)

One leaf's area is the area inside its own outline, with its lobes, rays and teeth cut away, plus the outline of its stalk. A cupped or curled blade is taken along its surface. A round needle is taken as the outline it shows on a scanner. The mesh no longer says how much leaf a leaf is; it is widened, section by section, by what its straight edges cut off.

**What a leaf mass per area means here.** The pine's `/traits/wood` rows cite 5.3 m2/kg from Błasiak et al. (Forests 2021, 12(4), 396), who scanned 50 fresh needles and divided the scanned area by the dry mass. The paper names no basis; a scan is a plain outline. The spruce's row names no source. For spruce the literature puts the whole surface of a needle at 2.2 to 4.0 times its outline, so the basis matters. Our needles are counted by the outline (host, 28 Dec 2026).

| Criterion | Result |
|---|---|
| R1 | Met. Accuracy 0.6 %. Mesh rows from 2 to 64 sections and 2 to 16 sides give the same leaf count on every kind of leaf, the pine's paired needles too: a compound leaf's area is its blades' own, its stalks' and what of a leaflet's stalk stands out of its blade, and a joined one's is taken on a mesh of its own (review, rounds 1 and 2). So is a leaflet's that divides into small blades and a fan palm's joined frond (rounds 3 and 4); neither sets a leaf count, but the far twigs read both. A plain count of 0.1 mm pixels on five lobed leaves lies within 0.7 % (below). |
| R2 | Measured. A flat leaf of two columns covers up to 2.05 % less than it counts for, the cherry the most; one of more columns stays within 1.2 %. A needle far off is drawn as an open half shaft and shows on average 15 % less than a closed one of its width, by arithmetic on its section, as it did before. |
| R3 | Met for this reason. The spruce's entry towards eight broad trees, and those of the oak, beech and both fantasy trees, are gone, and the pine's towards three broad trees. What stays has other causes: a leaf that becomes a palm's frond, and the cherry towards the two conifers (1.9 %; 1.4 % before). |
| R4 | The table below. No skeleton changed by a bit, so height and width are the same. |
| R5 | Met. All twelve trees in 2.42 s before and after, the faster of two runs each. |

| Tree, at its own age | Leaves or shoots before | After | Change |
|---|--:|--:|--:|
| ordinary | 33,646 | 32,722 | -2.7 % |
| oregon-white-oak | 22,096 | 24,170 | +9.4 % |
| norway-spruce | 139,580 | 123,170 | -11.8 % |
| scots-pine | 45,089 | 41,247 | -8.5 % |
| japanese-maple | 45,642 | 82,311 | +80.3 % |
| european-beech | 80,808 | 83,362 | +3.2 % |
| silver-birch | 193,790 | 214,930 | +10.9 % |
| weeping-willow | 244,995 | 247,760 | +1.1 % |
| date-palm | 14,370 | 14,370 | 0 |
| yoshino-cherry | 3,054 | 2,854 | -6.5 % |
| telperion | 133,903 | 130,562 | -2.5 % |
| laurelin | 193,492 | 187,068 | -3.3 % |

To the eye only the maple changes: its crown is fuller at 8, 20 and 48 years, its form and clear trunk the same. Its leaf had been counted with the gaps between its rays. The spruce's needle is set 2.4 mm wide in place of 2.8, for its mesh used to draw it that much narrower than set: it looks as it did, on 12 % fewer shoots.

| Lobed leaf | Pixels, mm2 | Rule, mm2 | Off |
|---|--:|--:|--:|
| Japanese maple | 2,144 | 2,156 | 0.5 % |
| Oregon white oak | 4,449 | 4,451 | 0.1 % |
| Common hawthorn | 1,016 | 1,023 | 0.7 % |
| seven deep lobes | 6,307 | 6,341 | 0.6 % |
| five lobes | 14,881 | 14,921 | 0.3 % |

## Decisions (28 Dec 2026)
- A leaf that is a trace round or pressed is no longer a needle; from 0.1 it is. The birch's leaf now counts 966 mm2, under the 1,000 below which such a trace turned its shoots into needle shoots and took 97 % of its leaves. Of 200 species and the starts none changes side. At 0.5 the monkey puzzle, the Norfolk Island pine and the kauri would have (host asked for the list).
- `a_step_that_lost_a_part_goes_past_a_bar` asks 14 of 16 birches to pass the bar of 1.0 and their mean to pass 1.1, where it asked all 16 (host). Of 96 birches narrowed by 5 % 2 stay silent, at 0.977 and 0.998, none before with the least at 1.019; the mean is 1.19 both times.
- `a_cut_tree_is_drawn_with_the_leaf_it_grew` is red on this branch alone (host: not changed). An oak's leaves now stand two to a shoot, not one, and a short stub's shoot does not hold all its leaf: 1.3 % is missing where 1 % may be. The rule that lets the leaf set how many shoots there are has to cure it, and both land together.

- The tree, packed and detail wires go up to versions 18, 18 and 6: a leaf carries two numbers more (review, round 1).
- A saved spruce keeps its 2.8 mm needle and now shows it that wide; the migration note says what to set. Saved trees are not rewritten.

## Parked idea
Whether a leaf is a needle is a switch: by area, by roundness, by press and by length over width. The principles ask every parameter to work by degree. A shoot that passes from broad leaves to needles by degree would be a spec of its own.
