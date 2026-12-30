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
| One query, one tree | 0.2 to 0.35 us by species, 0.6 us for a date palm; 0.04 us when the line misses the tree |
| The same with a tree scaled unevenly, a 0.6 m target | 0 to 7 % more |
| The same with a small tree or a target of 1 m | 0.3 to 0.8 us |
| One question among 4,000 spruces, a line of 30 to 200 m | 1.5 to 2.4 us with 8 m from tree to tree, 2.1 to 2.8 us with 5 m |
| 32 lines of 100 or 200 m in one tick, the same trees | 0.2 ms; 0.3 to 0.4 ms at the 99th percentile |
| What one viewer sees within 60 m, 709 cells of 4 m | 1.0 ms, about 1.5 us a cell |
| Making a sight object | 0.1 to 0.25 s, once a model, about 300 KB; 0.2 s and 550 KB for a date palm |
| A placed tree in a `SightForest` | about 450 bytes |
| Making a `SightForest` | 3 to 4 ms for 4,000 trees, 7 ms for 10,000 |

What counts is how many trees stand near the line, not how many there are, and past about five it hardly grows: the forest stops once the target is as good as hidden.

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

For a 0.4 m target the answer and the truth agree on "at least half in view" for 95 to 99 % of lines, and the share in view is off by 0.01 to 0.05 on average. That holds for grown trees at their own size; [small ones](#small-trees-and-shrubs) are harder.

The leaves are a grid of as many cells as a cube of 64 a side holds, laid over the crown's own box. A narrow target is looked at along one line through it. One wider than about three cells where its cone leaves the crown is looked at along eight rays spread over it, in cells twice as large. A cell is filled as eight smaller ones, so leaves that crowd in a part of it let light by the rest; within those they are taken as spread evenly, so a single narrow gap can be missed or invented.

### Small trees and shrubs

Lines at eye height through a tree whose crown stands there:

| Tree | 0 m | 0.3 m | 0.4 m | 0.6 m | 1 m |
|---|---|---|---|---|---|
| Silver birch, half size | **83.2 % / 0.221** | 93.0 % / 0.067 | **90.2 % / 0.070** | **91.7 % / 0.074** | **91.7 % / 0.067** |
| Oregon white oak, half size | **91 % / 0.121** | **91 % / 0.065** | **86.3 % / 0.066** | **89.7 % / 0.072** | 93.5 % / 0.069 |
| Norway spruce, half size | **92.7 % / 0.105** | 97.5 % / 0.056 | 97.5 % / 0.055 | 99.3 % / 0.051 | 99.7 % / 0.055 |
| Hawthorn | **87.7 % / 0.147** | 100 % / 0.056 | 100 % / 0.056 | 99.8 % / 0.055 | 99.8 % / 0.062 |
| Rosemary, 1.1 m | 99.3 % / 0.011 | 100 % / 0.036 | 100 % / 0.048 | 100 % / 0.061 | 100 % / 0.059 |

(How often answer and truth agree on "at least half in view", and the mean error of the share. Bold is under 93 % or over 0.08. 600 lines a figure, 192 true rays a line, one for a target of 0 m; 28 Dec 2026, the hawthorn and the rosemary 27 Dec 2026 with five rays instead of eight. The rosemary is lower than the eye, so it is looked at from above.)

- **The half-size birch and oak are the hardest,** with 86 to 94 % for a ball of the shipped tree. The oak's crown is dense and low: twelve of them at half size came to 88 % with a ball of 0.6 m. The birch's crown is open and its leaves hang in clumps smaller than a cell, and a grid does not know where in a cell they are: more rays through the same cells, or smaller cells, came to hardly more. Its shoots hang in curtains, and six other birches at half size came to 86 % with a ball of 0.6 m: behind most of them about half of the ball is in view, where the answer turns.
- **Bare trees in winter are harder** when small: 91 to 93 % for a half-size birch, oak or willow and a ball of 0.6 m, 85 % for a beech.
- **Behind a small tree expect the share itself to be off** by 0.04 to 0.07, against 0.03 to 0.04 behind a grown one.

### Trees scaled unevenly

A tree stretched to 0.8 to 1.25 times its height is answered about as well as an even one. Squashed to half its height it is a tree with a low crown, and answered like one: behind a birch or an oak 4 to 12 lines in a hundred are answered wrongly.

The figures are how often answer and truth agree on "at least half in view", and the mean error of the share in view, by the height a tree of width 1 is given. Bold is worse than the range above, under 93 % or over 0.08. In brackets stands the same tree unscaled, asked along the same lines through it for a round ball: what it misses too is not the scale's doing.

| Tree | Target | Height 0.8 | 1.25 | 1 | 0.7 | 0.5 | 1.4 | 2 |
|---|---|---|---|---|---|---|---|---|
| Silver birch | 0 m | **90.7 % / 0.114** | **91.5 % / 0.099** | **92.8 % / 0.097** | **91.5 % / 0.113** | **84.3 % / 0.203** | **92.8 % / 0.099** | **92.3 % / 0.100** |
| Silver birch | 0.3 m | 96.3 % / 0.045 | 96.2 % / 0.037 | 96.2 % / 0.038 | 96 % / 0.051 | **91.3 % / 0.066** (89.8 % / 0.091) | 98.3 % / 0.037 | 98 % / 0.033 |
| Silver birch | 0.6 m | 95 % / 0.040 | 96.5 % / 0.032 | 96.5 % / 0.039 | 95.2 % / 0.044 | 93.3 % / 0.061 | 96.7 % / 0.035 | 96.8 % / 0.034 |
| Silver birch | 1 m | 95.8 % / 0.043 | 97.2 % / 0.036 | 96.7 % / 0.039 | 94.2 % / 0.052 | **92.3 % / 0.070** (91.2 % / 0.067) | 96.7 % / 0.036 | 97.3 % / 0.037 |
| Oregon white oak | 0 m | 95.5 % / 0.060 | 96.3 % / 0.049 | 96.3 % / 0.051 | 96.3 % / 0.062 | **91 % / 0.121** | 96 % / 0.055 | 95.7 % / 0.055 |
| Oregon white oak | 0.3 m | 96.8 % / 0.041 | 96.7 % / 0.037 | 97 % / 0.039 | 97.2 % / 0.047 | 94.2 % / 0.064 | 96.3 % / 0.035 | 97.8 % / 0.034 |
| Oregon white oak | 0.6 m | 95 % / 0.049 | 95.7 % / 0.040 | 93.8 % / 0.043 | 95.8 % / 0.053 | **87.8 % / 0.069** (87.7 % / 0.067) | 94.5 % / 0.041 | 96 % / 0.038 |
| Oregon white oak | 1 m | 94.7 % / 0.054 | 96.5 % / 0.041 | 95.3 % / 0.043 | 94.2 % / 0.056 | **89.5 % / 0.073** (91 % / 0.073) | 95.5 % / 0.043 | 97.2 % / 0.041 |
| Norway spruce | 0 m | 94.7 % / 0.070 | 94.5 % / 0.075 | 95.5 % / 0.064 | 95.5 % / 0.065 | **94 % / 0.090** | **92.7 % / 0.095** | **91.3 % / 0.137** |
| Norway spruce | 0.3 m | 99 % / 0.028 | 99.3 % / 0.031 | 99.3 % / 0.025 | 98.8 % / 0.031 | 99.2 % / 0.037 | 98.7 % / 0.035 | 96.8 % / 0.045 |
| Norway spruce | 0.6 m | 99.5 % / 0.035 | 99.5 % / 0.033 | 99.5 % / 0.031 | 99.8 % / 0.035 | 99.2 % / 0.041 | 99.2 % / 0.041 | 95.3 % / 0.052 |
| Norway spruce | 1 m | 99.2 % / 0.033 | 99.5 % / 0.040 | 99.3 % / 0.035 | 99.2 % / 0.037 | 99.8 % / 0.041 | 99.3 % / 0.043 | 97.2 % / 0.055 |

(600 lines a figure, 192 true rays a line and one for a target of 0 m, 27 Dec 2026. The rays are drawn anew for the brackets, so differences of a point or 0.005 say nothing.)

- **What the scale adds** is small. The ball is compared with each limb by its true width across that limb.
- **What is left** at half height is [the low crown's doing](#small-trees-and-shrubs), at any scale.
- **A target of 0 m** gets the same answer as on the unscaled tree, right or wrong, so it has no brackets. One line is either open or not, so an honest "half" is always 0.5 off: read the agreement there, not the error.

`scripts/sight-truth.mjs` compares the answers with true rays through every drawn wood triangle and the outline of every drawn leaf, flower and fruit. Run it after `npm run build`; `--stand` measures overlapping trees and whole forests, `--load` a strategy game's questions among 4,000 trees, `--phase` another season, `--low` and `--uneven` the two tables above. In place of a species it takes a JSON file of parameters. The rays find what they hit through a search tree, so a table takes minutes. `npm run bench:sight` prints one short table to compare two builds with: the time of a query among 3,788 spruces, and the error, for even and uneven scale. Name the other build's `dist` folder as in `npm run bench:sight -- ../other/dist`. A smaller run is in the ordinary tests (`src/sight/sight.test.ts`).
