---
id: the-library-opens-with-over-two-hundred-species
title: The library opens with over two hundred species
---

## Goal

Whoever opens the library finds a rich botanical collection, and the launch film's line about it is true. Owner, 23 Dec 2026: "Publish the other species first". 200 species were written in December and exist only on the owner's computer; the live library has 11.

## Acceptance Criteria

- **R1:** The 200 local entries (`/home/daniel/Videos/telperion-200-cinema/all200`, texts and sources in `/home/daniel/Videos/telperion-200-qa-db`) are compared with the 11 built-in ones. The nine that are the same species are left out, which leaves 191. Two scientific names appear twice (Pinus mugo, Fagus sylvatica); a cultivar or a growth form may stay when its name says so.
- **R2:** Every one of the 191 is grown on current master and drawn at its own age, from one view that fits it. Each still is looked at against what the species really looks like, and marked: good, needs a small change, or not good enough. The reasons are written in one line each.
- **R3:** Small changes are made with `tune` in form, canopy, leaf, material and surface rows; `/traits/wood` rows move only with a cited source. What cannot be made good is left out and listed, never published because the number is needed.
- **R4:** Texts and sources are checked for each: the names are right, no claim goes beyond its source, a value taken from a related species says so, and the maker and licence are stated truthfully.
- **R5:** The owner sees contact sheets of everything that would be published, with the doubtful ones named first, and approves before anything goes live.
- **R6:** Portraits are drawn with the final code, after the pine, bark and stalk colour changes are on master.
- **R7:** After the owner's approval, the entries are published to the live library in one run that can be repeated without doubles and undone as a whole. The live library is then read back: count, a sample of twenty opened in the Studio, and every portrait loads.
- **R8:** The number the film and the site state is the number the live library shows on that day.

## Boundaries

- No new species under this spec. The owner once wanted 500; more come from people first, and in later batches if wanted.
- No limits, validation or human check of the live service are changed for this.
- Old birches with a spruce's shape are `old-silver-birches-keep-a-birch-s-crown`.

## Decision Context

- Checked on 23 Dec 2026: 200 entries with 200 different common names and 198 scientific names; all by "Astra 6.3" under CC BY 4.0, written against an older parameter revision (50684d316464c391), each with sources. Nine are built-in species: Oregon white oak, European beech, silver birch, weeping willow, Japanese maple, Scots pine, Yoshino cherry, Norway spruce and date palm.
- 11 built in and 191 more make 202 at most, 203 with the film's Sargent cherry. The film's line follows the true number.
- Not checked: how many of the 191 still look right on today's code.

## Open Questions

None.
