---
id: a-three-js-forest-holds-less-and-draws-less-close-by
title: A three.js forest holds less and draws less close by
---

## Goal

A `ThreeForest` takes much less memory, and the view from the ground is clearly faster, in 0.6.0. The owner on 25 Dec 2026, on 1.2 GB for 11 spruces and 23 pictures a second from the ground: "performance is way too slow and also the high memory usage".

## Background, measured 25 Dec 2026 for the 0.6.0 release

4,450 spruces of 3 to 60 years from 11 models, WebGL, 2560x1440, RTX 3080, timed until the card is done, `{ finest: 0.07 }`:

- From 90 m up 17 ms, from 60 m up 19 to 20 ms, from the ground 53 to 55 ms.
- The ground view draws 205 million triangles: 102 the trees' own wood, 51 their own leaves, 37 steps, 15 shadows.
- With `wood: 0.025` beside it the ground view takes 44 ms, for more memory: the tree's own wood is kept as well.
- A 60-year spruce takes 363 MB; 11 models take 1.2 GB of the page's memory after the outputs are let go, 13 s to load.

Read in the code, sizes not measured: three.js keeps the page's copy of every buffer after the card has its own. A forest keeps the tree's own wood in full, and near trees draw all of it, however thin a twig is on the picture. Positions are three 4-byte numbers a vertex.

## Acceptance Criteria

- **R1** First a table for the 25, 40 and 60-year spruce: where the bytes go (own wood, own leaves, each step's leaves and wood, shadows), in the page and on the card.
- **R2** A near tree's wood is drawn only as fine as the picture shows, as its leaves already are, without asking the game for an option. The full wood is neither kept nor drawn where a lighter one looks the same.
- **R3** The page lets go of what the card holds, where nothing reads it again. A lost WebGL context is either survived or named as a limit.
- **R4** The 11 models take at most 600 MB of the page's memory, and the card's share falls too. The ground view takes at most 35 ms in the same scene and set-up. Both are the host's bars; where one cannot be met without a visible loss, the host gets the number.
- **R5** The views from above are no slower, and loading is no slower.
- **R6** Large pictures before and after at 2, 5, 10 and 20 m from a trunk, spruce and oak, show no loss a person notices. The host looks at them.
- **R7** The README's table, its advice on models and its limits carry the new numbers.

## Boundaries

- `buildThreeSteps` and `buildThreeTree` keep their outputs: games instance those themselves.
- No stand-ins, no pictures of trees, no species branch.
- Not hiding trees behind others: that stays with `a-three-js-forest-is-fast-from-the-ground-and-as-bright-as`.

## Decision Context

- 25 Dec 2026, host: built in the 0.6.0 release's own branch (#381), because the release waits for the spruce's light anyway and its builder has the test scene. If it is not ready within about an hour and a half of the two spruce changes landing, the parts that are done and reviewed ship, and the rest follows in 0.6.1.

## Open Questions

None.
