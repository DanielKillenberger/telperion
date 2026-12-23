# Line of sight

`telperion/sight` answers one question for a game: how much of a target does a tree hide from an eye? 0 is hidden, 1 is in the open. It reads a built tree's own arrays, loads no Wasm and needs no Three.js, so the same call works in a page, a worker or a server.

```ts
import * as THREE from "three";
import { TreeEngine, presetById } from "telperion";
import { createSight, leafPieces, PlacedSight, SightForest } from "telperion/sight";

const engine = await TreeEngine.create();
const oak = engine.build(presetById("oregon-white-oak"), { surface: true, structure: true }); // our wood, none of our leaves
engine.dispose();

// Your own leaves: one card, its alpha map, and a matrix a card in the tree's space. Here a round leaf on every tenth node.
const edge = 32, leaf = new THREE.DataTexture(Uint8Array.from({ length: 4 * edge * edge }, (_, i) =>
  Math.hypot((i >> 2) % edge - 15.5, (i >> 2) / edge - 16) < 15 ? 255 : 0), edge, edge);
const { values } = oak.structure!, count = Math.floor(values.length / 60);
const cards = new THREE.InstancedMesh(new THREE.PlaneGeometry(0.4, 0.4), new THREE.MeshStandardMaterial({ map: leaf, alphaTest: 0.5 }), count);
for (let i = 0; i < count; i++) cards.setMatrixAt(i, new THREE.Matrix4().makeRotationY(i).setPosition(values[60 * i], values[60 * i + 1], values[60 * i + 2]));

const { position, uv } = cards.geometry.attributes, { width, height, data } = leaf.image;
const leaves = leafPieces({ positions: position.array, indices: cards.geometry.index!.array, uv: uv.array, alpha: { width, height, data, flipY: leaf.flipY } }, cards.instanceMatrix.array);
const sight = createSight(oak, { leaves }); // once a model

const forest = new SightForest([new THREE.Vector3(0, 0, 0), new THREE.Vector3(9, 0, 4)].map(at =>
  new PlacedSight(sight, at, new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(0, 1, 0), at.x), 0.9))); // once an instance

const guard = new THREE.Vector3(-15, 6, 0), player = new THREE.Vector3(15, 1.2, 1);
const seen = forest.visible(guard, player, 0.4); // 0 to 1, for a ball of 0.4 m
```

A point is anything with `x`, `y` and `z`, a rotation anything with `w` too, so Three.js vectors and quaternions go in as they are. The wood's `surface` is only for drawing.

## What hides

The wood always does, so build with `structure: true`. Beside it, one of three:

- **Your own leaves**, as above. `leafPieces(mesh, matrices)` measures one leaf or card from its mesh and alpha and places it by its instance matrices; pass an array of them for several meshes. For an image a browser loaded, draw it to a canvas and pass `getImageData(...)` with the texture's `flipY`; for an `alphaMap` add `channel: 1`; `cutoff` is your `alphaTest`. If your leaves are not meshes, fill the arrays yourself: `{ positions, areas, radii }`, three, one and one numbers a leaf, in metres and in the tree's space. The area is the mean silhouette over all directions, half its area for a flat leaf.
- **Our leaves**, with `createSight(tree)` on a build with `foliage: true`. Flowers and fruit count too, and a tree built in winter hides with its wood alone. Do not build with `mask: false`, or a lobed leaf hides as if it were not cut.
- **Nothing**: `createSight(tree, { leaves: "none" })`. A tree with no leaves and no such word is refused, so that none is see-through by accident.

| Call | What it answers |
|---|---|
| `createSight(tree, { leaves, cells })` | One model's sight object. Every instance shares it. |
| `leafPieces(mesh, matrices)` | Your own leaves for `createSight`. |
| `measureLeaf(mesh)` | One leaf's mean silhouette and radius. |
| `sight.visible(eye, target, radius)` | The share in view, in the tree's own space. |
| `new PlacedSight(sight, position, rotation, scale)` | The same, in the world's space. `set(...)` moves it. |
| `visibleThrough(trees, eye, target, radius)` | A short list of placed trees, their answers multiplied. |
| `new SightForest(placed)` | A whole stand: `visible(...)` asks only the trees the line meets. |
| `forest.each(eye, target, radius, visit)` | Calls `visit(tree)` for each tree the line meets, until it returns `false`. |

If your engine already finds the trees near a line, skip `SightForest` and ask each `PlacedSight`.

## What it does not count

- **Wind.** The answer is for the tree at rest, also while `telperion/three` moves it.
- **Changes.** A tree that is cut, built again at another age or season, or given other leaves needs a new sight object.
- **The ground**, buildings, or anything else that is not a tree.

Bad input is refused by name: a tree without `structure`, or without leaves when you pass none, a point that is not finite, a negative radius, a scale that is not the same along every axis.

## What it costs

Measured in Node on a desktop that was also running other builds, 64 cells, a 0.4 m target:

| | |
|---|---|
| One query, one tree | 0.25 to 0.55 us by species, 0.04 us when the line misses the tree |
| Finding the trees of a 100 m line among 10,000 | 1 us |
| The whole answer for that line, about 18 trees met | 5.4 us; 2.0 us for 30 m |
| Making a sight object | 60 to 180 ms, once a model; about 300 KB |
| Making a `SightForest` | 12 ms for 10,000 trees |

A query allocates no object. `createSight` takes long enough to belong in a loading step or a worker.

Trees in a `SightForest` stand still. To add, move or remove one, make a new forest from the placed trees.

## How right it is

For a 0.4 m target the answer and the truth agree on "at least half in view" for 93 to 99 % of lines, and the share in view is off by 0.03 to 0.08 on average; Norway spruce is the hardest. Cards of your own from 0.1 to 2 m do as well, 97 to 98 % and 0.02 to 0.04; at 3 m the error reaches 0.05 to 0.07, since one card is then a wall and not a haze. A crown is counted as if its leaves were spread evenly within a cell of the grid, so a single narrow gap can be missed or invented.

`scripts/sight-truth.mjs` compares the answers with true rays through every drawn wood triangle and the outline of every drawn leaf, flower and fruit. Run it after `npm run build`; `--stand` measures overlapping trees and whole forests, `--cards` an oak with cards of its own, `--phase` another season. A smaller run is in the ordinary tests (`src/sight/sight.test.ts`).
