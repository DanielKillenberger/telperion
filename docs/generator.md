# Using the generator

## Get it

| | Install | What it draws |
|---|---|---|
| **JavaScript** | `npm install telperion` | You get meshes and data. `telperion/three` turns them into a moving Three.js group (0.187 or 0.188) with the bark relief, leaf veins and crown light of Tree Studio. It draws peeling bark, the pores of smooth bark and flower stalks too. `telperion/forest` draws thousands of trees, and `telperion/sight` tells a game what they hide. |
| **Unreal Engine 5.9**, beta, Linux only | Not on npm. [Download the Linux zip](https://github.com/DanielKillenberger/telperion/blob/master/docs/unreal-plugin.md#install-the-zip-linux-from-070-on), from 0.7.0 on. | Trees that grow, sway, get cut and fall, with the bark and leaf materials of Tree Studio. |

Coming from 0.5.0? The same seed grows a different tree, and saved families need a small change: [move to 0.6.0](https://github.com/DanielKillenberger/telperion/blob/master/docs/migration-0.6.0.md). Coming from 0.6.x? Open the trees you saved with `engine.open`; the rest of most games stays as it is: [move to 0.7.0](https://github.com/DanielKillenberger/telperion/blob/master/docs/migration-0.7.0.md). Coming from 0.7.0? In three.js `tree.cut` now returns a list, and saved trees go through `engine.open`: [move to 0.8.0](https://github.com/DanielKillenberger/telperion/blob/master/docs/migration-0.8.0.md). Each seed grows a different tree of the same character.

## An oak with shadows and a meadow

You need Node.js 20.19 or later. In an empty folder:

```sh
npm init -y
npm install telperion three@0.188
npm install --save-dev vite@6
```

Save this as `vite.config.mjs` to keep the engine next to its WebAssembly file.

```js
export default { optimizeDeps: { exclude: ["telperion"] } };
```

Save this as `index.html`.

```html
<!doctype html>
<body style="margin: 0">
<script type="module" src="main.js"></script>
```

Save this as `main.js`:

```js
import * as THREE from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { TreeEngine, presetById } from "telperion";
import { buildThreeTree } from "telperion/three";

const renderer = new THREE.WebGLRenderer({ antialias: true });
renderer.setSize(innerWidth, innerHeight);
renderer.shadowMap.enabled = true;
renderer.toneMapping = THREE.AgXToneMapping;
document.body.append(renderer.domElement);

const scene = new THREE.Scene();
scene.background = new THREE.Color("#bcd3e6");
const sun = new THREE.DirectionalLight("#fff1dc", 4);
sun.position.set(20, 30, 15);
sun.castShadow = true;
sun.shadow.mapSize.set(4096, 4096);
sun.shadow.normalBias = 0.05;
Object.assign(sun.shadow.camera, { left: -30, right: 30, top: 30, bottom: -30, far: 100 });
const sky = new THREE.HemisphereLight("#cfe4ff", "#6b6350", 2);
const ground = new THREE.Mesh(new THREE.CircleGeometry(200), new THREE.MeshStandardMaterial({ color: "#66733f" }));
ground.rotation.x = -Math.PI / 2;
ground.receiveShadow = true;
scene.add(sun, sky, ground);

const engine = await TreeEngine.create();
function plant(id, seed, x, z) {
  const family = presetById(id); // a fresh copy: change what you like
  family.skeleton.seed = seed;
  const tree = buildThreeTree(engine.build(family, { surface: true, foliage: true }), family);
  tree.traverse(part => { part.castShadow = part.receiveShadow = true; });
  tree.position.set(x, 0, z);
  scene.add(tree);
}
plant("oregon-white-oak", 7, 0, 0);

const camera = new THREE.PerspectiveCamera(40, innerWidth / innerHeight, 0.1, 500);
camera.position.set(0, 4, 23);
const controls = new OrbitControls(camera, renderer.domElement);
controls.target.set(0, 5, 0);
renderer.setAnimationLoop(() => {
  controls.update();
  renderer.render(scene, camera);
});
```

Run `npx vite` and open the address it prints. An oak stands on a meadow; drag to walk round it. Wait for the bark and leaf patterns to fill in.

**A small forest.** `ThreeForest` draws many trees and gives the far ones less detail. It is made for a camera above the trees. Add this import at the top:

```js
import { ThreeForest } from "telperion/forest";
```

Put this in place of the line `plant("oregon-white-oak", 7, 0, 0);`:

```js
// Three grown spruces are the models; every tree in the forest is one of them.
const models = [12, 25, 40].map(age => {
  const family = presetById("norway-spruce");
  family.age = age; // in years
  return { family, output: engine.build(family, { surface: "limbs", foliage: true, steps: { finest: 0.07 } }) };
});
const forest = new ThreeForest(models);
scene.add(forest);
for (let i = 0; i < 300; i++) {
  const x = (i % 20 - 9.5) * 7 + 2 * Math.sin(i * 5), z = -Math.floor(i / 20) * 7 + 2 * Math.cos(i * 3);
  forest.plant(i % 3, new THREE.Matrix4().makeRotationY(i).setPosition(x, 0, z));
}
```

and this line before `renderer.render(scene, camera);`:

```js
  forest.update(camera, renderer.domElement.height);
```

To look down on the trees, raise the camera with `camera.position.set(0, 30, 35)` and aim it with `controls.target.set(0, 0, -20)`.

The page stands still for a few seconds while the models grow. A game grows them in a worker, or before it starts. A faster picture at four levels of quality, and models that take less memory: [packages/three](https://github.com/DanielKillenberger/telperion/blob/master/packages/three/README.md#many-trees).

- Other trees: `PRESETS.map(tree => tree.id)` lists them (`import { PRESETS } from "telperion"`), and `family.age` sets the age in years.
- TypeScript also needs `npm install --save-dev @types/three@0.188`.
- Thousands of trees, their cost and limits, shadows, wind, your own shaders and `WebGPURenderer`: [packages/three](https://github.com/DanielKillenberger/telperion/blob/master/packages/three/README.md#many-trees).
- Cut a tree and let it fall: [cutting a tree](https://github.com/DanielKillenberger/telperion/blob/master/packages/three/README.md#cutting-a-tree).
- What a tree hides from a player: [line of sight](sight.md).
- Only the meshes, without three.js: [below](#the-generator-on-its-own).

## The generator on its own

```ts
import { TreeEngine, TELPERION } from "telperion";

const engine = await TreeEngine.create();
const family = structuredClone(TELPERION);
family.skeleton.seed = 7;
const tree = engine.build(family, { surface: true, foliage: true });
// tree.surface: the wood in chunks of at most 65,536 vertices, and bounds.
// A chunk is Float32 positions, Int16 oct-encoded normals and Uint16 indices
// local to it; draw each on its own. The decode, for a consumer of 0.1.4's
// arrays (fn-291 R4), is in docs/migration-0.2-wood-chunks.md.
// tree.foliage: one leaf mesh, twelve bytes a leaf - three Uint32 words with
// the reference box they decode against - and bounds. `leafTransform` rebuilds
// the sixteen column-major floats for a caller that wants them.
// tree.foliage.mask: the leaf's outline as a texture, where its margin is
// lobed or toothed; packages/three/README.md shows how to draw with it.
// tree.organ: the flowers, where the tree flowers (Yoshino cherry, Telperion, Laurelin) -
// one flower mesh and three Uint32 words a floret, decoded by `leafTransform`
// against their own reference box. When present, organ.development packs
// four bytes per placement, low to high, normalized by 255. Scale petals
// and stamens by byte 0 and skin (coords.x = 2) by byte 1. Byte 2 gives
// ripeness and byte 3 gives the share of stalk growth.
// (docs/migration-0.2-flowers.md).
engine.release(); // returned arrays are owned copies and remain usable
engine.dispose();
```

`ORDINARY`, `TELPERION` and `LAURELIN` come from Rust preset metadata. Parameters define the family; the seed selects a specimen. `PRESETS` contains the species a person chooses from; `ORDINARY` is the engine's neutral baseline, which `presetById("ordinary")` still resolves but no species list shows. `TWO_TREES` contains Telperion and Laurelin. The npm package ships this engine-agnostic generator (`telperion.wasm`, `telperion/presets`, `telperion/field`, `telperion/field/voxelize`, `telperion/sight`) with no runtime dependencies, and beside it two adapters, `telperion/three` and `telperion/forest`, that share an optional three.js peer. The reference WebGPU renderer and apps live in the [repository workspace](development.md). The native core uses pinned `libm` and `slotmap`; its optional `json` feature supplies the wire schema used by the Wasm binding.

A tree you kept as JSON opens with `engine.open`:

```ts
const family = engine.open(JSON.parse(text)); // a family, a Studio download or a library entry
const tree = engine.build(family, { surface: true, foliage: true });
```

Telperion opens trees saved with 0.6.0 or later and every tree in the library. It keeps its character, but not every limb and leaf, because the generator goes on improving. `open` returns all of today's parameters: one that is younger than the tree gets the value that draws the tree as it was, where `build` alone would take the default tree's. A tree that cannot be opened is refused by what stopped it.

For a block-based consumer, request occupancy read out to a grid, without constructing a wood surface or transferring render buffers:

```ts
const engine = await TreeEngine.create();
const tree = engine.build(family, { field: { n: 36 } });
const { n, cell, origin, answer } = tree.field!;
// 36 cells a side over the tree's box, cell i + n * (j + n * k) centred at
// origin + (i + 0.5, j + 0.5, k + 0.5) * cell, in metres.
answer.flags[0]; // wood = 1, foliage = 2, flowers = 4; zero is a valid empty cell
engine.dispose();
```

The grid is `telperion/field/voxelize`'s `grid` over the tree's own box, the one definition the field package reads too; `n` is a whole number from 3 to 256, and `{ n, limbOrder }` names limbs at that lateral order instead of the family's own. Each answer carries the cell's flags, its thickest wood radius, its leaf estimate, its owning limb and its florets (`flowers`, those whose seat lies in the cell, fn-316), as owned copies that outlive the next build, release and disposal. The field reads the leaf plan and resolves spray stations for active axils without returning leaves. A family the plan cannot describe is refused by name. `{ structure: true }` returns six f64 values per node (xyz, distal/proximal/base radius) and three u32 values (parent, branch, kind), and the roots in `roots`: five f64 values a station (xyz, half-height, half-width), run after run, with one past each run's last station in `ends`. The root parent is `0xffffffff`; kinds are structural 0, branch 1 and twig 2. An empty output selection still generates structure for diagnostics. Invalid inputs throw.

For a tree that moves, ask for `motion` beside the meshes. The output then carries the core's wind and contact solver for that tree, the one the reference renderer draws with, and the limb every wood vertex, leaf and floret rides on:

```ts
const tree = engine.build(family, { surface: true, foliage: true, motion: true });
const motion = tree.motion!; // tree.surface.chunks[k].limbIds, tree.foliage.limbIds, tree.organ?.limbIds
motion.setWind(0.6, 45, 0.35); // strength 0..1, direction in degrees, gust 0..1
motion.setContacts([{ centre: [1.2, 3, 0], radius: 0.4, push: [0, -1, 0] }]); // a hand on a branch
const poses = motion.advance(performance.now() / 1000); // 20 floats a limb, the same array every frame
const tip = motion.deformPoint(7, motion.limbs[7].tipRest); // where limb 7's tip stands now
```

A pose is five `vec4`: the limb's rest pivot and inverse length, its moved pivot, the rotation its ancestors hand it, its rest axis, and its own bend as a rotation vector. `deformPoint(poses, limbId, restPoint)` is the cantilever those stand for, on the CPU, so a renderer, a collider and gameplay read one answer; `motion.limbs` gives each limb's rest chord, parent and order. `setWind(0)` is calm: the limbs stand at their exact rest poses and `motion.settled()` is true, unless a contact is still moving them. In Tree Studio a side branch also gets a pose of its own while a hand presses it; here it moves with the limb that bears it. A value outside its range is refused by name (`contact.radius = -1`). The solver lives in the engine that built the tree: building again on that engine, or releasing or disposing it, ends the motion and every call then throws, so a second moving tree takes a second engine. A build without `motion` is byte for byte the build it was.

For Three.js, `telperion/three` draws the tree and moves it ([packages/three](https://github.com/DanielKillenberger/telperion/blob/master/packages/three/README.md)). Three.js 0.187 or 0.188, the versions it is tested on, is its optional peer: a consumer who imports neither `telperion/three` nor `telperion/forest` needs no `three` installed.

```ts
import { buildThreeTree } from "telperion/three";

const group = buildThreeTree(tree, family); // a THREE.Group: bark meshes, instanced leaves and flowers
scene.add(group); // in plain colours; bark and leaf patterns follow in two to three seconds (group.ready)
group.setWind(0.6);
renderer.setAnimationLoop(ms => { group.updateMotion(ms / 1000); renderer.render(scene, camera); });
```

For many trees at once, `ThreeForest` from `telperion/forest` draws thousands and chooses each one's detail every frame. To instance them yourself, build with `steps: true` and take plain meshes from coarse to fine from `buildThreeSteps` ([how](https://github.com/DanielKillenberger/telperion/blob/master/packages/three/README.md#many-trees)).

Migrating from 0.1.4 (for a consumer of the published 0.1.4 package, fn-257 R8b): `{ field: true }` is `{ field: { n } }`, and the field is the grid with its answers. The cube query (`tree.field.query(cells)`), the field's `bounds` and `snapshot()` are gone, and nothing replaces them: a page that queried a regular grid asks for its side, and one that queried its own cubes reads the cells of a grid fine enough for them.

## The field package

`npm install telperion` also ships the slim growth-and-field package: the
`telperion/field` export grows the tree a family's parameters describe and
reads its occupancy out to the grid the call names, and
`telperion/field/voxelize` is an example reading of that grid as cubes; the
tree grows on the CPU, through `telperion.wasm`, as
`TreeEngine.build(family, { field: { n } })` above grows it, in a page, a
worker or Node, with or without WebGPU. `telperion/presets` holds
the shipped presets as plain data with no Wasm: `presetById(id)` gives a
preset's parameters to pass to either entry, which take parameters only, never
an id ([docs/migration-0.2-parameters.md](https://github.com/DanielKillenberger/telperion/blob/master/docs/migration-0.2-parameters.md)). Both are built by
`npm run build` into `dist`; both the main entry `telperion.js` (via
`core.js`) and `field.js` load `telperion.wasm` from beside themselves, so
a site serves that one Wasm file next to the JavaScript. Each
`new URL("./name.wasm", import.meta.url)` in `dist` is a literal, which
Vite, webpack and Rollup read as an asset and emit into a site's own build;
the core binary is also exported as `telperion/telperion.wasm` for a
bundler's `?url` import, passed as `source`. In Node each entry reads its
file from disk. [docs/field-package.md](https://github.com/DanielKillenberger/telperion/blob/master/docs/field-package.md)
describes the entry point, the voxelizer's parameters, and the Node smoke.

## Line of sight

[Ask how much a tree or forest hides](sight.md). The guide includes a three.js example, the cost and the limits of each query.

## Species and reproducible specimens

The viewer's species selector lists Oregon white oak
(`oregon-white-oak`, *Quercus garryana*), Norway spruce (`norway-spruce`,
*Picea abies*), European beech (`european-beech`), silver birch
(`silver-birch`), date palm (`date-palm`), Yoshino cherry
(`yoshino-cherry`, *Prunus × yedoensis*), Scots pine (`scots-pine`,
*Pinus sylvestris*), weeping willow (`weeping-willow`, *Salix babylonica*)
and Japanese maple (`japanese-maple`, *Acer palmatum*), alongside Telperion
and Laurelin. Older links that name `ordinary` still open the engine's
baseline tree, which is no longer listed. Choose species independently of the unsigned
32-bit specimen seed; changing species preserves the seed. Within a stated generator revision and backend, family
parameters and seed identify the specimen; generated output may change as the
engine improves. Cross-revision byte equality is not promised
(see STRATEGY.md, Attributability). Different seeds vary structure and
placement, not species identity. Whole, bare-branch and single-leaf views
support inspection; the leaf view isolates one placed unit at generated scale.
Open `/?species=norway-spruce&seed=1` to load a full-foliage specimen directly.

Browser consumers can use `presetById('oregon-white-oak')` (from the main
entry or `telperion/presets`), set `family.skeleton.seed`, then pass the
family to `TreeEngine.build` or `growField`. In the workspace, the renderer
returned by `createRenderer` from `@telperion/render` takes the same family
in `setTree` and `beginGrowth`. These methods reject a preset id alone. Native
consumers use `Preset::OregonWhiteOak.parameters()` or
`Preset::NorwaySpruce.parameters()`. Unknown identities are rejected. Natural
presets disable the separate supernatural group; Telperion and Laurelin enable
it explicitly. Botanical lean and gravitropism remain independent.

Every leaf a tree grows is drawn, on the limb that grew it ([how](https://github.com/DanielKillenberger/telperion/blob/master/docs/pipeline.md#every-leaf-grown-is-drawn)).
Leaf and needle placement is a stage of the pipeline and private to it; a
native consumer takes the placed leaves from `pipeline::build`'s `leaves`
output ([docs/native-entry.md](https://github.com/DanielKillenberger/telperion/blob/master/docs/native-entry.md)).

The [frozen botanical profiles](https://github.com/DanielKillenberger/telperion/blob/master/.flow/evidence/fn9/profiles.json) define mature
open-grown contexts, source-backed dimensional gates, contextual estimates and
unknown quantities. [References](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn9/REFERENCES.md) attribute the
photographs and research; [cross-seed QA](https://github.com/DanielKillenberger/telperion/blob/74410f7ad9adb86a3739c7e40de3bf84c5bf8eec/.flow/evidence/fn9/REPORT.md) records
remaining fidelity failures. A numeric pass alone is not botanical approval.

The [comparative botanical benchmark](https://github.com/DanielKillenberger/telperion/blob/master/.flow/evidence/fn19/REPORT.md) freezes twelve
mature oak/spruce specimens, structural distributions and matched anatomy views.
Its [record](https://github.com/DanielKillenberger/telperion/blob/master/tests/migration/README.md#comparative-botanical-benchmark-fn19)
separates collection failures, engineering inspection and pending independent
botanical assessment; the rig itself measured the Three.js renderer and is
retired with that renderer.

### Twig joints

On broad-leaved trees, `/skeleton/twigs/twig/internodeLength` sets the
typical distance in metres between joints on a shoot. Joints lie closer
together at the beginning and end of each year's growth. Leaves and their
axillary flowers sit at joints where there is room. On crowded twigs the
remaining leaves spread between joints.
