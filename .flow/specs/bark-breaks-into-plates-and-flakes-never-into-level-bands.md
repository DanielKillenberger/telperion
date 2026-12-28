---
id: bark-breaks-into-plates-and-flakes-never-into-level-bands
title: Bark breaks into plates and flakes, never into level bands
---

## Goal

Bark is the most common reason a made species is not good enough. In the tree maker's trials of 27 Dec 2026, 11 of 30 species showed bark whose cracks line up in level bands around the trunk, or plates that are too short, and 3 could not show bark that flakes off in patches. By a word count over the 191 species sheets, about 109 speak of plates or ridges and about 42 of flaking or peeling (near, not exact). A hemlock's trunk looks wrapped in rings; a London plane has plain pale bark where it should be a map of patches.

After this, cracked bark breaks the way growing bark does, with cracks that start at different heights and never add up to a ring, and a plane, a sycamore or a lacebark pine sheds flakes with sharp edges that show younger, differently coloured bark beneath.

## Acceptance Criteria

- **R1:** The cause of the level bands is found and shown first: which stage lines the cracks up around the trunk, with a measure of it (how much the crack pattern at one height agrees with itself around the stem) that reads high on today's western hemlock and low on photographs or on bark judged good. The measure becomes a test that is red before the change.
- **R2:** The bands are gone at their cause on every species that has cracked bark, with plate length and width still set by their existing rows. No species or preset branch.
- **R3:** Bark that flakes in patches can be reached by degree from smooth bark, through a cause and not a painted pattern: the outer bark is shed where it has been stretched and has aged, and what lies beneath is younger. Its edges are sharp, its patches differ in size and age, and the colours follow the age of what is exposed. An existing row is used if one can express it once a restriction is lifted; a new row is added only if none can, and the record says why.
- **R4:** Shown beside photographs, trunk filling the picture at noon and in low sun: western hemlock, London plane, English oak, Scots pine, Norway spruce, black walnut, and the redwood the owner praised, before and after. The redwood, the birch and the beech keep their look.
- **R5:** It holds with distance and in motion: no shimmer or jump between near and far bark, in our renderer, in three.js and in what the exported model carries, each named in the result.
- **R6:** Cost on the card at 1440p for a trunk filling the picture is measured before and after; more than 5 % is brought to the host.
- **R7:** The hard-edged dark patches on palm leaf bases (seen on the shipped date palm; the command is in the Decision Context) are explained and mended, as a pull request of its own if that is quicker.

## Boundaries

- The bark's mathematics belong in the core; no images or scanned textures.
- Not here: spines (their own spec), strips that hang free of the trunk in 3D (parked), swollen or hollow trunks, fruit.
- The redwood keeps the look it was merged with; single strips may stand elsewhere (host, 28 Dec 2026).

## Decision Context

- Host, 27 Dec 2026: chosen as the next engine work because it touches the most of the 191 species, by the tree maker's own count.
- To see the dark patches: `target/ci/examples/headless --preset date-palm --seed 1 --no-figure --out boots.png --camera '{"azimuth":205,"elevation":0,"targetHeight":0.15,"distance":4}'`. Reported by the tree maker's builder; the cause was not looked for.
- The three botanical checks: growth and age stretch and shed the bark (a cause, not an outcome); R3 asks for existing rows first; the pattern comes from the tree's own seed, so two trunks differ.
- Builder, 28 Dec 2026 (R7, its own pull request): the patches are the trunk showing through. A low, worn leaf base has flat faces on a round trunk, and on 174 of the date palm's 256 bases they ran up to 6.9 mm under the bark. Near the ground 20 bases were buried up to 78 mm, because the surface widens the trunk there and the bases did not follow. A base now stands out as far as its faces need, up to its unworn length, narrows where that is not enough, and follows the widened trunk.
- Builder, 28 Dec 2026 (R1): three things lined the cracks up. Every column of the map broke at the same share of its height; warps along the stem were a share of a tall map, so they pressed one whole ring of plates to 0.39 of its length; and level noise cells bent all furrows at one height. Columns now start at heights of their own, the warps are a length on the stem, and the noise lattice is turned.
- Host, 28 Dec 2026 (R3): no new row. `exfoliation` is renamed `barkShedding` and alone says how much is shed; `peelCurl` says how far an edge lifts and whether the skin comes off as paper.
- Builder, 28 Dec 2026: the old row showed its value times the curl, so a saved tree opens with that product, which draws the same. Under a curl of 0.08 at most 8 % of a tint is lost and the plates' raised edges, which the old row hid, show again (12 % darker at a rounded edge and 16 % at a chipped one, in the reviewer's examples with the dome and the edge lift at their most and no furrow width): the new row would shed whole flakes there. No tree known to us stands there.
- Owner, 28 Dec 2026, on the London plane: "holy shit that plane tree material is insanely good". That picture is the accepted look: `plateCellScale` 0.09, `ridgeScale` 0.03, `barkShedding` 0.75, `peelCurl` 0. More small patches and calmer old ones were tried and not taken (host): they lose the large calm areas and the grain of the old patches.
- Host, 28 Dec 2026: the shadow triangles on smooth trunks and the tint of plain wood in three.js are pull requests of their own. Ridges as convincing as the plane's flakes are `ridged-bark-is-as-convincing-as-the-plane-s-flakes`. The recook of the Unreal default materials is open for 0.7.0.
- Host, 28 Dec 2026, after the first review: a Studio link to a Library tree that changed only `peelCurl` shows that tree's saved shedding at the new curl. No version mark is added to links for it; the migration page says so.
- Host, 28 Dec 2026: at the foot of the redwood level arcs stand stacked between the root ridges, on master too. They are looked at with `ridged-bark-is-as-convincing-as-the-plane-s-flakes`.

## Open Questions

None.
