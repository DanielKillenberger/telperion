# Friction

- 2026-12-26, library measurement (R5): the first run failed on every family, because the stored families still name `/canopy/divergence`, a retired row. They had to go through `library/hydrate.ts` first. Cost: one wasted run. A core example that reads stored families the way the site does would remove it.
- 2026-12-26, specimen tests: eleven tests in the core judge one tree on one or a few seeds. A change of the growth law moved each of them, and each took a hand-written survey over 24 seeds, on both laws, to tell chance from harm. Cost: about two hours. A shared helper that runs such a check over seeds and prints how many pass would remove it.
- 2026-12-26, pinned digests: the pins sit in four test files in three number styles, and no command takes them anew. Cost: a script and two runs, about 25 minutes with the queue. A flag on `scripts/check-pins.mjs` that writes them would remove it.
- 2026-12-26, `wood_geometry_footprint_stays_bounded_across_all_six_species` stops at its first cap over. Six were over; each would have cost one round. Listing all of them at once would remove it.
