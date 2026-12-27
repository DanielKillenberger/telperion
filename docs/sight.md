# Line of sight

`telperion/sight` answers one question for a game: how much of a target does a tree hide from an eye? 0 is hidden, 1 is in the open. It reads a built tree's own arrays, loads no Wasm and needs no Three.js, so the same call works in a page, a worker or a server.

```ts
import { Matrix4, Quaternion, Vector3 } from "three";
import { TreeEngine, presetById } from "telperion";
import { ThreeForest } from "telperion/forest";
import { createSight, PlacedSight, SightForest } from "telperion/sight";

const engine = await TreeEngine.create();
const family = presetById("silver-birch");
const output = engine.build(family, { surface: "limbs", foliage: true, steps: true, structure: true }); // `structure` is for the sight
engine.dispose();

// The forest you draw: scene.add(forest), and forest.update(...) every frame.
const forest = new ThreeForest([{ family, output }]);
const trees = [[0, 0], [9, 4]].map(([x, z]) => forest.plant(0, new Matrix4().makeRotationY(x).setPosition(x, 0, z)));

// The same trees to ask: one sight a model, one placed sight a tree.
const sights = [createSight(output)];
const placed = trees.map(({ model, matrix }) => {
  const position = new Vector3(), turn = new Quaternion(), size = new Vector3();
  matrix.decompose(position, turn, size);
  return new PlacedSight(sights[model], position, turn, size);
});
const stand = new SightForest(placed); // make it again when a tree is planted, moved or felled

const guard = new Vector3(-15, 6, 0), player = new Vector3(15, 1.2, 1);
const seen = stand.visible(guard, player, 0.4); // 0 to 1, for a ball of 0.4 m
```

Build the tree with `structure` and `foliage`; the `surface` and the `steps` are only for drawing. A point is anything with `x`, `y` and `z`, a rotation anything with `w` too, so Three.js vectors and quaternions go in as they are. Without `ThreeForest`, give `PlacedSight` the position, the rotation and the scale of your own object.

The scale is a number, or a vector when a tree's height and width are scaled apart. It is read as `Object3D` reads it: the tree is scaled along its own axes first, then turned. `ThreeForest` is made for even scales, so draw trees scaled apart with [your own instancing](../packages/three/README.md#your-own-instancing).

| Call | What it answers |
|---|---|
| `createSight(tree, cells = 64)` | One model's sight object. Every instance shares it. |
| `sight.visible(eye, target, radius)` | The share in view, in the tree's own space. |
| `new PlacedSight(sight, position, rotation, scale)` | The same, in the world's space. `set(...)` moves it. |
| `visibleThrough(trees, eye, target, radius)` | A short list of placed trees, their answers multiplied. |
| `placed.bounds()` | An upright cylinder about the placed tree: its axis' x and z, its foot, its top and its radius. |
| `new SightForest(placed)` | A whole stand: `visible(...)` asks only the trees the line meets. |
| `forest.each(eye, target, radius, visit)` | Calls `visit(tree)` for each tree the line meets, until it returns `false`. |

If your engine already finds the trees near a line, skip `SightForest` and ask each `PlacedSight`.

## Rocks and walls of your own

A `SightForest` takes anything with `visible` and `bounds()`, the type `SightBlocker`. It asks a thing only about lines that meet its bounds, and `each` hands back what you put in, with its own type:

```ts
import { SightForest, type SightBlocker } from "telperion/sight";

const rock = {
  name: "rock",
  bounds: () => [12, -4, 0, 2.5, 3], // axis x and z, foot, top, radius, in metres
  visible: (eye, target, radius) => 0, // the share it leaves in view; here it hides all behind its bounds
} satisfies SightBlocker & { name: string };

const stand = new SightForest([...placed, rock]);
stand.each(guard, player, 0.4, thing => { if ("name" in thing) console.log(thing.name); });
```

The bounds are read once, when the forest is made.

## What it counts

- Leaves, flowers and fruit as the build returned them. A tree built in winter hides with its wood alone. Each mesh hides by its real mean silhouette, taken from its shape and outline, so keep the leaf's `mask` (do not build with `mask: false`).
- Limbs of 5 cm radius and up one by one, thinner wood by how much of it stands in each part of the crown.

It does not count:

- **Wind.** The answer is for the tree at rest, also while `telperion/three` moves it.
- **Changes.** A tree that is cut, or built again at another age or season, needs a new sight object.
- **Roots and the stalks of flowers.** Roots lie at the ground, and a stalk is a millimetre or two wide.
- **The ground**, buildings, or anything else that is not a tree, unless you [add it](#rocks-and-walls-of-your-own).

Bad input is refused by name: a tree without `structure` or `foliage`, a point that is not finite, a negative radius, a scale with a part that is zero, negative or not finite, bounds of your own that are not finite. A sheared tree cannot be placed: `Matrix4.decompose` drops the shear without a word.

## What it costs

Measured in Node on a desktop that was also running other builds, 64 cells, a 0.4 m target:

| | |
|---|---|
| One query, one tree | 0.25 to 0.5 us by species, 1.8 us for a date palm; 0.04 us when the line misses the tree |
| The same with a tree scaled unevenly | 8 to 16 % more |
| One question among 4,000 spruces, a line of 30 to 200 m | 2.2 to 3.3 us with 8 m from tree to tree, 3.3 to 3.8 us with 5 m |
| 32 lines of 100 or 200 m in one tick, the same trees | 0.2 ms; 0.3 to 0.5 ms at the 99th percentile |
| What one viewer sees within 60 m, 709 cells of 4 m | 1.0 to 1.5 ms, about 2 us a cell |
| Making a sight object | 60 to 180 ms, once a model, about 300 KB; 0.35 s and 1.7 MB for a date palm |
| A placed tree in a `SightForest` | about 450 bytes |
| Making a `SightForest` | 2.2 ms for 4,000 trees, 10 ms for 10,000 |

What counts is how many trees stand near the line, not how many there are: about 0.8 us with one, 1.9 us with 5, 2.6 us with 11 and 3 us with 32, since the forest stops once the target is as good as hidden.

A query allocates no object. `createSight` takes long enough to belong in a loading step or a worker, which needs only the tree's `structure`, `foliage` and `organ`.

Trees in a `SightForest` stand still. When one is planted, moved or felled, make a new forest from the placed trees, once for all the changes of a frame. If that is too dear in the middle of a fight, leave the felled trees out as you ask, and make the forest later:

```ts
let seen = 1; // `felled` is your own Set of placed trees
stand.each(guard, player, 0.4, tree => {
  if (!felled.has(tree)) seen *= tree.visible(guard, player, 0.4);
  return seen > 0.001; // false ends it: as good as hidden
});
```

## How right it is

For a 0.4 m target the answer and the truth agree on "at least half in view" for 93 to 99 % of lines, and the share in view is off by 0.01 to 0.08 on average; Norway spruce is the hardest. That holds for grown trees at their own size; [small ones with a low crown](#trees-scaled-unevenly) are harder. A crown is counted as if its leaves were spread evenly within a cell of the grid, so a single narrow gap can be missed or invented.

### Trees scaled unevenly

A tree stretched to 0.8 to 1.25 times its height is answered about as well as an even one. **A birch or an oak squashed to half its height is not: with a target ball of 0.6 to 1 m, about one line in eight is answered wrongly.** A spruce keeps about 98 % there.

The figures are how often answer and truth agree on "at least half in view", and the mean error of the share in view, by the height a tree of width 1 is given. Bold is worse than the range above, under 93 % or over 0.08. In brackets stands the same tree unscaled, asked along the same lines through it for a round ball: what it misses too is not the scale's doing.

| Tree | Target | Height 0.8 | 1.25 | 1 | 0.7 | 0.5 | 1.4 | 2 |
|---|---|---|---|---|---|---|---|---|
| Silver birch | 0 m | **91.3 % / 0.114** | **92.3 % / 0.100** | **91.7 % / 0.103** | **92 % / 0.118** | **84.2 % / 0.198** | **93.5 % / 0.093** | **92.7 % / 0.094** |
| Silver birch | 0.3 m | 95.8 % / 0.043 | 97 % / 0.036 | 95.7 % / 0.039 | 95.3 % / 0.051 | **90.8 % / 0.088** (91.5 % / 0.089) | 97.8 % / 0.038 | 97.7 % / 0.031 |
| Silver birch | 0.6 m | 95.3 % / 0.056 | 96 % / 0.043 | 95.5 % / 0.051 | 94 % / 0.066 | **87.7 % / 0.114** (86.2 % / 0.111) | 96.3 % / 0.047 | 96.7 % / 0.039 |
| Silver birch | 1 m | **92.8 % / 0.072** (93.3 % / 0.074) | 95.2 % / 0.054 | 94.3 % / 0.062 | **90.8 % / 0.088** (89.8 % / 0.088) | **83.7 % / 0.144** (83.8 % / 0.139) | 95.8 % / 0.056 | 95.3 % / 0.053 |
| Oregon white oak | 0 m | 94 % / 0.072 | 95.2 % / 0.061 | 95.8 % / 0.064 | 94.2 % / 0.067 | **93.2 % / 0.091** | 95.7 % / 0.059 | 95.3 % / 0.063 |
| Oregon white oak | 0.3 m | 95.5 % / 0.042 | 98 % / 0.033 | 97.2 % / 0.035 | 96.5 % / 0.047 | 93.5 % / 0.069 | 98.3 % / 0.032 | 97 % / 0.031 |
| Oregon white oak | 0.6 m | 93.8 % / 0.059 | 95.8 % / 0.047 | 94.8 % / 0.048 | **92.3 % / 0.065** (92.5 % / 0.066) | **88.2 % / 0.099** (89.2 % / 0.089) | 94.8 % / 0.048 | 94.8 % / 0.041 |
| Oregon white oak | 1 m | 93.8 % / 0.078 | 95.8 % / 0.062 | 95.2 % / 0.059 | **92.3 % / 0.083** (92.5 % / 0.082) | **87.5 % / 0.130** (90.2 % / 0.120) | 95.2 % / 0.064 | 95.7 % / 0.054 |
| Norway spruce | 0 m | 94.2 % / 0.072 | 96.2 % / 0.065 | 95 % / 0.071 | **93.2 % / 0.083** | **93.2 % / 0.092** | **94.7 % / 0.082** | **89 % / 0.153** |
| Norway spruce | 0.3 m | 98.8 % / 0.029 | 99 % / 0.032 | 99.2 % / 0.028 | 99 % / 0.032 | 98 % / 0.041 | 98.5 % / 0.037 | 95.8 % / 0.050 |
| Norway spruce | 0.6 m | 99.7 % / 0.039 | 99.2 % / 0.042 | 99.2 % / 0.035 | 98.7 % / 0.043 | 98 % / 0.057 | 99 % / 0.049 | 96.2 % / 0.064 |
| Norway spruce | 1 m | 99.5 % / 0.052 | 98.8 % / 0.058 | 99.5 % / 0.048 | 98.7 % / 0.055 | 97.5 % / 0.071 | 98.5 % / 0.070 | **92.5 % / 0.083** (93.7 % / 0.086) |

(600 lines a figure, 192 true rays a line and one for a target of 0 m, 26 Dec 2026. The rays are drawn anew for the brackets, so differences of a point or 0.005 say nothing.)

- **What the scale adds** is small: at most 0.01 of error and 3 points of agreement, both for an oak of half height. The ball is compared with each limb by its true width across that limb.
- **What is left** is the low crown's doing, at any scale. A birch made half as large evenly is answered no better: 82 % / 0.131 for a ball of 0.6 m, against 94 % / 0.052 at full size. The eye then looks through the crown and not under it, and the grid is weakest there. Expect the same of a small birch or oak in a game.
- **A target of 0 m** gets the same answer as on the unscaled tree, right or wrong, so it has no brackets. One line is either open or not, so an honest "half" is always 0.5 off: read the agreement there, not the error.

`scripts/sight-truth.mjs` compares the answers with true rays through every drawn wood triangle and the outline of every drawn leaf, flower and fruit. Run it after `npm run build`; `--stand` measures overlapping trees and whole forests, `--load` a strategy game's questions among 4,000 trees, `--phase` another season, `--uneven` the table above. `npm run bench:sight` prints one short table to compare two builds with: the time of a query among 3,788 spruces, and the error, for even and uneven scale. Name the other build's `dist` folder as in `npm run bench:sight -- ../other/dist`. A smaller run is in the ordinary tests (`src/sight/sight.test.ts`).
