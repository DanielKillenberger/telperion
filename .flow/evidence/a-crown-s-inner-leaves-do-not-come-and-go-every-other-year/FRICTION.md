# Friction

- 2026-12-26, library measurement (R5): the first run failed on every family, because the stored families still name `/canopy/divergence`, a retired row. They had to go through `library/hydrate.ts` first. Cost: one wasted run. A core example that reads stored families the way the site does would remove it.
