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

## Open Questions

- None.
