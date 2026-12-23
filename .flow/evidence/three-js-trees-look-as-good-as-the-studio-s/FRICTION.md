# Friction

- 2026-12-23. Drawing the picture pairs for R1. The graphics card and the heavy queue are shared with three other
  checkouts; each pass of under three minutes waited up to ten for its turn. What would remove it: the queue printing
  who holds the card and how many wait, so that a waiting run is not mistaken for a stuck one.
- 2026-12-23. The first three.js still came out blank: Vite found `three` while the page ran, optimised it and reloaded
  the page, which lost the context. Cost one whole pass (about 15 minutes with the wait). Removed by naming the
  dependencies up front in `tests/browser/three-looks.mjs`.
- 2026-12-23. The Studio's still did not say which camera it drew from, so nothing else could stand in the same place.
  Removed: `headless` prints its camera.
