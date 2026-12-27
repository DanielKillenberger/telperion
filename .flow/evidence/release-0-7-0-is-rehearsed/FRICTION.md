# Friction

- 28 Dec 2026: `npm run release:check` runs its parts one after another in one process and takes no lock on the card, so a shared machine cannot run it as it is. I wrote three scripts outside the repository to split it: about 25 minutes. A flag that holds a lock for each part and each measured tree would remove it.
- 28 Dec 2026: `test:three -- --newest` stops at the first red suite, so `three-versions` and `three-steps` had not run on the newest three.js when it failed. I ran them by hand: 3 minutes. Running all four and naming every red one would remove it.
- 28 Dec 2026: a headless page that draws with `WebGPURenderer` in a loop is white in a screenshot, also without a tree. Reading the canvas right after a drawing works. Cost: 15 minutes. A line in `docs/gpu-tests.md` would remove it.
