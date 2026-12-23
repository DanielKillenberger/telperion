# Line of sight

`telperion/sight` answers one question for a game: how much of a target does a tree hide from an eye? 0 is hidden, 1 is in the open. It reads a built tree's own arrays, loads no Wasm and needs no Three.js, so the same call works in a page, a worker or a server.

```ts
import * as THREE from "three";
import { TreeEngine, presetById } from "telperion";
import { createSight, PlacedSight, SightForest } from "telperion/sight";

const engine = await TreeEngine.create();
const birch = engine.build(presetById("silver-birch"), { surface: true, foliage: true, structure: true });
engine.dispose();

const sight = createSight(birch); // once a model
const stand = [new THREE.Vector3(0, 0, 0), new THREE.Vector3(9, 0, 4)].map(position => {
  const turn = new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0, 1, 0), position.x);
  return new PlacedSight(sight, position, turn, 0.9); // once an instance
});
const forest = new SightForest(stand);

const guard = new THREE.Vector3(-15, 9, 0), player = new THREE.Vector3(15, 1.2, 1);
const seen = forest.visible(guard, player, 0.4); // 0 to 1, for a ball of 0.4 m
```

Build the tree with `structure` and `foliage`; the wood's `surface` is only for drawing. A point is anything with `x`, `y` and `z`, a rotation anything with `w` too, so Three.js vectors and quaternions go in as they are.

| Call | What it answers |
|---|---|
| `createSight(tree, cells = 64)` | One model's sight object. Every instance shares it. |
| `sight.visible(eye, target, radius)` | The share in view, in the tree's own space. |
| `new PlacedSight(sight, position, rotation, scale)` | The same, in the world's space. `set(...)` moves it. |
| `visibleThrough(trees, eye, target, radius)` | A short list of placed trees, their answers multiplied. |
| `new SightForest(placed)` | A whole stand: `visible(...)` asks only the trees the line meets. |
| `forest.each(eye, target, radius, visit)` | Calls `visit(tree)` for each tree the line meets, until it returns `false`. |

If your engine already finds the trees near a line, skip `SightForest` and ask each `PlacedSight`.

## What it counts

- Leaves, flowers and fruit as the build returned them. A tree built in winter hides with its wood alone. Each mesh hides by its real mean silhouette, taken from its shape and outline, so keep the leaf's `mask` (do not build with `mask: false`).
- Limbs of 5 cm radius and up one by one, thinner wood by how much of it stands in each part of the crown.

It does not count:

- **Wind.** The answer is for the tree at rest, also while `telperion/three` moves it.
- **Changes.** A tree that is cut, or built again at another age or season, needs a new sight object.
- **The ground**, buildings, or anything else that is not a tree.

Bad input is refused by name: a tree without `structure` or `foliage`, a point that is not finite, a negative radius, a scale that is not the same along every axis.

## What it costs

Measured in Node on a desktop that was also running other builds, 64 cells, a 0.4 m target:

| | |
|---|---|
| One query, one tree | 0.25 to 0.42 us by species, 0.04 us when the line misses the tree |
| Finding the trees of a 100 m line among 10,000 | 1 us |
| The whole answer for that line, about 18 trees met | 3.4 us; 1.7 us for 30 m |
| Making a sight object | 50 to 150 ms, once a model; 150 to 290 KB |
| Making a `SightForest` | 10 ms for 10,000 trees |

A query allocates no object. `createSight` takes long enough to belong in a loading step or a worker.

Trees in a `SightForest` stand still. To add, move or remove one, make a new forest from the placed trees.

## How right it is

For a 0.4 m target the answer and the truth agree on "at least half in view" for 93 to 99 % of lines, and the share in view is off by 0.03 to 0.09 on average; Norway spruce is the hardest. A crown is counted as if its leaves were spread evenly within a cell of the grid, a sixty-fourth of the crown, so a single narrow gap can be missed or invented.

`scripts/sight-truth.mjs` compares the answers with true rays through every drawn wood triangle and the outline of every drawn leaf, flower and fruit. Run it after `npm run build`; `--stand` measures overlapping trees and whole forests, `--phase` another season. A smaller run is in the ordinary tests (`src/sight/sight.test.ts`).
