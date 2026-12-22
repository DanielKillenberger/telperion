---
id: trees-grow-where-they-belong-on-the-planet
title: Trees grow where they belong on the planet
---

# Trees grow where they belong on the planet

## Goal

On a planet, each place carries the trees that would really grow there. Owner, 22 Dec 2026: "When can we fill the planet realistically with trees where they belong, with the right botanical kind of tree?", and on the host's plan: "yes 3 would be great".

The file is parked because this is a prototype on a branch, so no unattended run picks it up. It was started on 22 Dec 2026. It feeds R4 of `forested-planet-prototype-on-mote`.

## Findings (host, read in mote at 30d4bf3f0, `src/shaders/field.wgsl`)

- A place has height, `relief_at` (mountains or plains, waves of 33 km and more), `arid_at` (dryness, with a belt at a middle latitude), `rockiness` (waves of 8 and 16 m) and `snow_on` (height / 3200 m plus a term towards the poles; more than 1 is all white).
- There is no temperature, rainfall, soil or water. Slope and the direction it faces follow from the ground's shape.
- Our presets of real species: European beech, Oregon white oak, Norway spruce, Scots pine, silver birch, Japanese maple, weeping willow, Yoshino cherry, date palm. No species carries climate data today.
- The public library holds 11 trees, the official presets (checked 22 Dec 2026; an earlier version of this file wrongly said 201). A further 200 species exist only as unpublished local files made for the film. Many are shrubs or herbs, and their botanical quality is unchecked.

## Design (host)

1. **Climate from what is there.** Mean temperature of the year, of the warmest and of the coldest month, and rain through the year, worked out from latitude, height, dryness and distance to mountains, with cited lapse rates. It must agree with mote's own snow line and dry belts, so trees do not stand in its snow.
2. **Site.** Slope, facing, rockiness and hollows give soil depth, moisture and warmth at the scale of single trees.
3. **Each species has a tolerance**, a smooth curve for winter cold, summer warmth, drought, wet feet, shade and soil depth. Every number has a source. No species is named in the rule; only its values differ.
4. **Competition.** At a site the species that tolerate it share the ground by how well they do there, how much shade they bear, and the age of the stand. So shade-bearing trees rule old closed forest, and light-seeking ones take gaps, edges and poor ground.
5. **Spacing and age.** Trees stand apart by the ground each one needs. Density thins out to the tree line and to dry land. Nothing stands on a grid, and there are clearings.
6. **Fixed by the place.** The same spot always has the same tree, seed and age, with nothing stored.
7. **Growth answers the site.** Where the grower already takes light or vigour as an input, the site may set it, so a tree at the tree line is small and slow. If that needs a new input to the grower, name it and leave it for the host.

## Acceptance Criteria

- **R1** A table of tolerances for the wild species among our presets, each number with a source. Planted forms, such as the Yoshino cherry and the weeping willow, are marked and are not sown in the wild.
- **R2** A climate for the whole planet, shown as maps of temperature and rain, that agrees with mote's snow and dry belts.
- **R3** Maps of the planet, of one mountain range and of one square kilometre that show what grows where, with density. An altitude profile up one mountain shows the order of belts, the tree line and bare ground.
- **R4** A check against the real world that was not used for tuning: the same rule fed with real climate values of at least ten known places gives the forest that really grows there, within our species. Misses are listed.
- **R5** One square kilometre as a list of trees (place, species, seed, age), with the time it takes, ready for the renderer, and the same list on every run.
- **R6** The gaps: which climates of the planet have no fitting species among our presets, and which wild trees among the 200 local species would fill them, marked as unchecked.

## Boundaries

- Prototype on a branch; no library default changes, no species branch in code.
- No painted biome map and no list of "this biome has these trees". Belts must come out of the tolerances.
- Processor first. The graphics card only for a final picture.
- Undergrowth, rivers and lakes are out of scope.

## Decision Context

- Owner, 22 Dec 2026: start.
- Host: mote's ground is not changed.
- Host, 22 Dec 2026: the 200 local species files stay out of the repository.

## Results (22 Dec 2026)

Branch `prototype/trees-where-they-belong`, `.flow/evidence/trees-grow-where-they-belong-on-the-planet/RESULT.md` there. No pull request, no review: a prototype.

- **R1 done.** Seven wild species, each number with a source. Five values were not found and are marked. Yoshino cherry and weeping willow are never sown.
- **R2 done.** All-year snow agrees with mote on 94.8 % of the planet, and rain falls from 1,813 mm on ground without sand to 27 mm on full sand. The planet is colder than the Earth: 17 C at the equator.
- **R3 done.** Oak, beech and maple in the lowland, Scots pine from about 1,150 m, spruce to the last trees at 1,690 m, bare ground, snow from 2,960 m.
- **R4 done, with misses.** 20 of 29 real places right, 3 half, 5 wrong, 1 open. Of the 13 asked after the rule was fixed, 10 are right, but only 4 of those name a forest of ours. Scots pine loses where it really rules, because soil and fire are missing.
- **Poor soil tried, left out.** On fourteen new places, with the test fixed beforehand, it gave pine back 2 of 5 poor, sandy places and lost one real beech forest. The bar was that no right place is lost. The 29 old places keep their score.
- **R5 done.** 27,282 trees on one square kilometre in 18 s, the same on every run. This second list replaces the first, which gave birch half its ground. Not yet drawn by a renderer.
- **R6 done.** Trees could grow on 18.6 % of the planet where none of ours fits, mostly winterless land near the equator. Five library trees would fill about 72 % of it, parameters unchecked.

## Open Questions

- **For the owner: does the grower get a new input, site vigour?** It is the share of its yearly growth that a place allows, 0 to 1. Not to be built before the owner answers, because it changes how trees grow.
  - Today the grower takes age, seed and parameters. A spruce at the tree line comes out as large as one in the valley.
  - With it, a tree on poor or cold ground adds less wood and fewer shoots each year. It would be smaller at the same age, not a shrunken copy of a large one.
  - Trees at full vigour, 1, should come out exactly as today, so the presets keep their looks.
  - Sizes by age (`sizes.csv`) would have to be measured at several vigours, and a renderer would need more different trees.
  - The list already carries the number, in the column `thrives`.
- If soil is tried again: which finer soil map, and how is beech on poor ground read? It needs new places again.

Answered by the host, 22 Dec 2026: soil may be a field of our own beside mote's ground (tried, see Results). Fire is left out. mote's snow line stays, and the equator is cool, wet highland for now.
