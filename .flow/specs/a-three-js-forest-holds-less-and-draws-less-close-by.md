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
- **R8** `ThreeForest` has one option `quality`: `"ultra"`, `"high"`, `"medium"` or `"low"`. The owner, 25 Dec 2026: "can we not have performance settings for this? if you want higher perf we reduce fidelity earlier." Each name stands for a pair of the existing limits `group` and `leaf` and nothing else; a `group` or `leaf` the game gives stays. It changes in the running game without making the forest again, from the next `update`. An unknown name is refused by name. `"high"` looks like `"ultra"` to somebody playing; `"low"` is visibly simpler, but the same trees, with no gaps in the crown. The README has one table of the settings with times, memory and loading, says which `finest` suits each, and what a forest built with a coarse `finest` does at `"ultra"`.

## Boundaries

- `buildThreeSteps` and `buildThreeTree` keep their outputs: games instance those themselves.
- No stand-ins, no pictures of trees, no species branch.
- Not hiding trees behind others: that stays with `a-three-js-forest-is-fast-from-the-ground-and-as-bright-as`.

## Decision Context

- 25 Dec 2026, host: built in the 0.6.0 release's own branch (#381). 0.6.0 is published as a version for cameras that look from above, and the README and the changelog say so plainly with the ground time beside it. Speed work beyond this spec goes into Telperion's own WebGPU renderer, not into `ThreeForest`. The bars stay: 600 MB for the 11 models, 35 ms from the ground, views from above no slower. This replaces both earlier limits (an hour and a half; 16.7 ms).
- 25 Dec 2026, host, after looking at all nine pictures at full size: a near tree draws its own wood from 1 cm radius up, and all thinner wood gathered in groups of 2.5 cm. This replaces cells of wood, each at a detail of its own.
- 25 Dec 2026, host: at today's drawing (`"ultra"`) the ground takes 40 to 42 ms against the bar of 35. Accepted for 0.6.0 and recorded as missed.
- 25 Dec 2026, host: accepted as named limits: a lost WebGL context (the README has the lines that bring the trees back), `WebGPURenderer` keeping the page's copy, twigs seen from 30 to 40 cm, and the smooth trunks of trees drawn as steps.
- 25 Dec 2026, host: the pairs are 6 and 1, 9 and 1, 12 and 2, 16 and 3. The shadows get no value of their own: they are four times `group` already. 24 and 3 was tried and not taken, because a spruce then looks like strips.

- 25 Dec 2026, the owner, after seeing the pictures: "Settings are right, start with High". So `"high"` is the default.

## Open Questions

None.
