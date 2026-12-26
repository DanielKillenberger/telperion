# Line of sight

`telperion/sight` answers one question for a game: how much of a target does a tree hide from an eye? 0 is hidden, 1 is in the open. It reads a built tree's own arrays, loads no Wasm and needs no Three.js, so the same call works in a page, a worker or a server.

```ts
import { Matrix4, Quaternion, Vector3 } from "three";
import { TreeEngine, presetById } from "telperion";
import { ThreeForest } from "telperion/forest";
import { createSight, PlacedSight, SightForest } from "telperion/sight";

const engine = await TreeEngine.create();
const family = presetById("silver-birch");
const output = engine.build(family, { surface: true, foliage: true, steps: true, structure: true }); // `structure` is for the sight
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

The scale is a number, or a vector when a tree's height and width are scaled apart. It is read as `Object3D` reads it: the tree is scaled along its own axes first, then turned.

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

For a 0.4 m target the answer and the truth agree on "at least half in view" for 93 to 99 % of lines, and the share in view is off by 0.01 to 0.08 on average; Norway spruce is the hardest. A crown is counted as if its leaves were spread evenly within a cell of the grid, so a single narrow gap can be missed or invented.

`scripts/sight-truth.mjs` compares the answers with true rays through every drawn wood triangle and the outline of every drawn leaf, flower and fruit. Run it after `npm run build`; `--stand` measures overlapping trees and whole forests, `--load` a strategy game's questions among 4,000 trees, `--phase` another season. A smaller run is in the ordinary tests (`src/sight/sight.test.ts`).
