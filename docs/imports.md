# One whole example for each import

Here is one complete program for each npm row, except line of sight, which has [its own page](sight.md). They are TypeScript; without the few types they are JavaScript. CI compiles every one of them, that of the sight page too, against the package npm gets (`scripts/test-tarball.mjs`).

The examples that draw are the main script of an empty page, set up as in [Your first tree](../README.md#your-first-tree). TypeScript needs `@types/three` beside `three`.

In what a build returns, `surface` is the wood. In a step of detail the same wood is called `wood`. `organ` holds the flowers and the fruit.

[Generator output, saved trees and motion](generator.md) · [Species and seeds](generator.md#species-and-reproducible-specimens) · [Tree Studio](studio.md) · [Build from source](development.md)

## Where to import from

A tree is a family, a seed and an age. The family is a set of named numbers that describes a kind of tree, the seed picks one individual of it, and the age is in whole years. One core grows the tree; everything below asks that core.

| I want to | Import | Example |
|---|---|---|
| grow a tree, pick a species, move a tree in the wind | `telperion` | [grow a tree](https://github.com/DanielKillenberger/telperion/blob/master/docs/imports.md#grow-a-tree) |
| list the species without loading the engine | `telperion/presets` | [list the species](https://github.com/DanielKillenberger/telperion/blob/master/docs/imports.md#list-the-species) |
| draw one tree in three.js | `telperion/three` | [one tree](https://github.com/DanielKillenberger/telperion/blob/master/docs/imports.md#one-tree-in-threejs) |
| draw many trees in three.js | `telperion/forest` | [many trees](https://github.com/DanielKillenberger/telperion/blob/master/docs/imports.md#many-trees-in-threejs) |
| instance the trees myself in three.js | `telperion` with `steps`, then `buildThreeSteps` from `telperion/three` | [own instancing](https://github.com/DanielKillenberger/telperion/blob/master/docs/imports.md#instance-the-trees-yourself) |
| ask how much of a target the trees hide | `telperion/sight` | [line of sight](https://github.com/DanielKillenberger/telperion/blob/master/docs/sight.md) |
| ask what is wood, leaf or air in a place | `telperion/field`, and `telperion/field/voxelize` for cubes | [wood, leaf or air](https://github.com/DanielKillenberger/telperion/blob/master/docs/imports.md#wood-leaf-or-air) |
| use Unreal Engine 5.9 on Linux (beta) | the plugin's `TelperionTreeActor`, from the Linux zip | [Unreal plugin](https://github.com/DanielKillenberger/telperion/blob/master/docs/unreal-plugin.md) |
| use another engine, from C | `telperion.h`, built from this repository | [C and Rust](https://github.com/DanielKillenberger/telperion/blob/master/docs/native-entry.md) |

In what a build returns, `surface` is the wood and `organ` the flowers and fruit. Everything else in this repository may change on any day: the Rust crates, the WebGPU renderer in `packages/render` and the site.

## Grow a tree

Runs in a page, in a worker and in Node.

```ts
import { presetById, TreeEngine } from "telperion";

const engine = await TreeEngine.create();
const family = presetById("yoshino-cherry"); // a fresh copy: change what you like
family.skeleton.seed = 7; // which cherry
family.age = 12; // in whole years

const tree = engine.build(family, { surface: true, foliage: true, motion: true });
for (const chunk of tree.surface!.chunks) console.log("wood:", chunk.positions.length / 3, "corners");
console.log("leaves:", tree.foliage!.leaves.length / 3, tree.organ ? "and flowers or fruit" : "and no flowers");

const motion = tree.motion!;
motion.setWind(0.6, 45, 0.35); // strength 0 to 1, direction in degrees, gust 0 to 1
motion.advance(1.5); // seconds; once a picture
const limb = motion.limbs.length - 1;
console.log("the tip of the last limb stands at", motion.deformPoint(limb, motion.limbs[limb].tipRest));

engine.dispose(); // ends the motion; the meshes are yours to keep
```

## List the species

`telperion/presets` is plain data and loads no engine.

```ts
import { presetById, PRESETS } from "telperion/presets";

for (const { id, name, age } of PRESETS) console.log(`${id}: ${name}, shown at ${age} years`);

const birch = presetById("silver-birch");
console.log(birch.skeleton.seed);
```

## One tree in three.js

```ts
import { Color, HemisphereLight, DirectionalLight, PerspectiveCamera, Scene, WebGLRenderer } from "three";
import { presetById, TreeEngine } from "telperion";
import { buildThreeTree } from "telperion/three";

const renderer = new WebGLRenderer({ antialias: true });
renderer.setSize(innerWidth, innerHeight);
document.body.append(renderer.domElement);
const scene = new Scene();
scene.background = new Color("#bcd3e6");
const sun = new DirectionalLight("#fff1dc", 4);
sun.position.set(20, 30, 15);
scene.add(sun, new HemisphereLight("#cfe4ff", "#6b6350", 2));
const camera = new PerspectiveCamera(40, innerWidth / innerHeight, 0.1, 500);
camera.position.set(0, 6, 26);
camera.lookAt(0, 7, 0);

const engine = await TreeEngine.create();
const family = presetById("silver-birch");
const tree = buildThreeTree(engine.build(family, { surface: true, foliage: true, motion: true }), family);
tree.setWind(0.5);
scene.add(tree);

renderer.setAnimationLoop(ms => {
  tree.updateMotion(ms / 1000);
  renderer.render(scene, camera);
});
```

## Many trees in three.js

```ts
import { Color, HemisphereLight, DirectionalLight, Matrix4, PerspectiveCamera, Scene, WebGLRenderer } from "three";
import { presetById, TreeEngine } from "telperion";
import { ThreeForest } from "telperion/forest";

const renderer = new WebGLRenderer({ antialias: true });
renderer.setSize(innerWidth, innerHeight);
document.body.append(renderer.domElement);
const scene = new Scene();
scene.background = new Color("#bcd3e6");
const sun = new DirectionalLight("#fff1dc", 4);
sun.position.set(20, 30, 15);
scene.add(sun, new HemisphereLight("#cfe4ff", "#6b6350", 2));
const camera = new PerspectiveCamera(40, innerWidth / innerHeight, 0.1, 500);
camera.position.set(0, 35, 45);
camera.lookAt(0, 0, -15);

// Two birches are the models; every tree of the forest is one of them.
const engine = await TreeEngine.create();
const models = [12, 25].map(age => {
  const family = presetById("silver-birch");
  family.age = age;
  return { family, output: engine.build(family, { surface: "limbs", foliage: true, steps: { finest: 0.07 } }) };
});
engine.dispose();

const forest = new ThreeForest(models);
scene.add(forest);
for (let i = 0; i < 200; i++) {
  const x = (i % 20 - 9.5) * 6 + 2 * Math.sin(i * 5), z = -Math.floor(i / 20) * 6 + 2 * Math.cos(i * 3);
  forest.plant(i % 2, new Matrix4().makeRotationY(i).setPosition(x, 0, z));
}

renderer.setAnimationLoop(() => {
  forest.update(camera, renderer.domElement.height);
  renderer.render(scene, camera);
});
```

## Instance the trees yourself

`buildThreeSteps` gives the whole tree as plain meshes, from coarse to fine. Each says in `error` how far it strays, in metres. How to choose between them while the camera moves, and what to draw close by: [your own instancing](../packages/three/README.md#your-own-instancing).

```ts
import { Color, HemisphereLight, DirectionalLight, InstancedMesh, Matrix4, PerspectiveCamera, Scene, WebGLRenderer } from "three";
import { presetById, TreeEngine } from "telperion";
import { buildThreeSteps } from "telperion/three";

const renderer = new WebGLRenderer({ antialias: true });
renderer.setSize(innerWidth, innerHeight);
document.body.append(renderer.domElement);
const scene = new Scene();
scene.background = new Color("#bcd3e6");
const sun = new DirectionalLight("#fff1dc", 4);
sun.position.set(20, 30, 15);
scene.add(sun, new HemisphereLight("#cfe4ff", "#6b6350", 2));
const camera = new PerspectiveCamera(40, innerWidth / innerHeight, 0.1, 500);
camera.position.set(0, 40, 70);
camera.lookAt(0, 0, 0);

const engine = await TreeEngine.create();
const family = presetById("silver-birch");
const { steps, foliage, wood } = buildThreeSteps(engine.build(family, { surface: true, foliage: true, steps: true }), family);
engine.dispose();

// The coarsest step that strays at most 6 pixels at this distance; the finest where none does.
const pixels = innerHeight / (2 * Math.tan(camera.fov * Math.PI / 360)) / camera.position.length();
const step = steps.find(({ error }) => error * pixels <= 6) ?? steps[steps.length - 1];

const trees = Array.from({ length: 100 }, (_, i) => new Matrix4().makeRotationY(i).setPosition((i % 10 - 4.5) * 7, 0, (Math.floor(i / 10) - 4.5) * 7));
for (const mesh of [new InstancedMesh(step.foliage, foliage, trees.length), new InstancedMesh(step.wood, wood, trees.length)]) {
  trees.forEach((matrix, i) => mesh.setMatrixAt(i, matrix));
  mesh.frustumCulled = false;
  scene.add(mesh);
}
renderer.setAnimationLoop(() => renderer.render(scene, camera));
```

## Wood, leaf or air

The tree as a grid of cells, for a game made of blocks. Runs in a page, in a worker and in Node. More: [the field package](field-package.md).

```ts
import { growField } from "telperion/field";
import { centre, voxelize } from "telperion/field/voxelize";
import { presetById } from "telperion/presets";

const tree = await growField(presetById("silver-birch"), 36); // 36 cells a side
const wood = tree.answer.flags.filter(flags => flags & 1).length, leaf = tree.answer.flags.filter(flags => flags & 2).length;
console.log(`cells of ${tree.cell.toFixed(2)} m: ${wood} hold wood, ${leaf} hold leaves`);

// The same grid as cubes to draw: wood from 2 cm of radius, and three tenths of the cells with leaves.
const cubes = voxelize(tree, { woodCutoff: 0.02, thin: { rule: "gap", keep: 0.3 } });
for (const i of cubes.wood) console.log("a wood cube at", centre(tree, i));
```
