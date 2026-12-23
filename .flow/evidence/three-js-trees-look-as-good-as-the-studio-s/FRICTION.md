# Friction

- 2026-12-23. Drawing the picture pairs for R1. The graphics card and the heavy queue are shared with three other
  checkouts; each pass of under three minutes waited up to ten for its turn. What would remove it: the queue printing
  who holds the card and how many wait, so that a waiting run is not mistaken for a stuck one.
- 2026-12-23. The first three.js still of two passes came out blank: the graphics process dropped the first page's
  WebGL context. I first blamed a Vite reload and lost a second pass (about 15 minutes each with the wait). Removed:
  `tests/browser/three-looks.page.mjs` draws again after a lost context and fails when nothing was drawn.
- 2026-12-23. The Studio's still did not say which camera it drew from, so nothing else could stand in the same place.
  Removed: `headless` prints its camera.
