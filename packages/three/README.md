# telperion/three

A grown Telperion tree as a Three.js `Group`, built from `telperion`'s public output alone: one mesh per wood chunk on a bark `MeshStandardMaterial`, and one `InstancedMesh` each for the leaves and, where the tree flowers, the flowers. Colours, roughness, each leaf's own hue and brightness, and the way the crown shades and lights itself ([below](#light-in-the-crown)) come from the family's material rows; nothing is species-specific. A lobed or toothed leaf is cut to its outline, in the picture and in its shadow ([below](#the-leafs-outline)). Every material is a `MeshStandardMaterial`, lit by your scene's own lights, shadows, environment, fog and tone mapping, under `WebGLRenderer` and `WebGPURenderer` (`three/webgpu`) alike. `three` is a peer dependency: 0.187 or 0.188, the versions every change is drawn on ([below](#versions-of-threejs)).

Developing flowers use per-instance attributes for petal scale, skin scale and ripeness, with separate cuticle roughness. The same mesh carries the developed shape into shadow passes. WebGL needs no extra setup. `WebGPURenderer` needs the `three/tsl` module, for the light in the crown as well as for fruit, so pass it as an option. Without it a tree with developing fruit raises an error that names the option when it is first drawn, or earlier if you call `await renderer.compileAsync(scene, camera)` before the first picture, and any other tree is lit as Three.js lights a plain material. Cut such a tree and its light stems hang a moment, until the page has fetched `three/tsl` itself to move them. If it cannot be fetched, they hang on and the page gets one error that says so.

```ts
import * as tsl from "three/tsl";
const tree = buildThreeTree(output, family, { tsl }); // `output` is what engine.build returned
```

**Install `three@0.188` or `three@0.187`.** TypeScript also needs `@types/three` of the same version. A complete page to start from is in the [main README](https://github.com/DanielKillenberger/telperion/blob/master/README.md#your-first-tree).

```ts
import { TreeEngine, presetById } from "telperion";
import { buildThreeTree } from "telperion/three";

const engine = await TreeEngine.create();
const family = presetById("silver-birch");
const tree = buildThreeTree(engine.build(family, { surface: true, foliage: true }), family);
engine.dispose(); // the output's arrays are owned copies
scene.add(tree); // any THREE.Scene, drawn by WebGLRenderer or WebGPURenderer; without a light the tree is black
// later: scene.remove(tree); tree.dispose();
```

`buildThreeTree(output, family)` takes the output and the family it was built from. It throws, naming the fault, on an output with neither `surface` nor `foliage`, a malformed chunk or element buffer, placements without a reference box, or a material row that is not a finite number. `tree.dispose()` frees every geometry, material and instance buffer it allocated and empties the group; calling it again does nothing.

## Light in the crown

A plain material lights every leaf as if it stood alone. These materials add what the reference renderer adds, with its own maths:

- the wood's colour by its age, from young shoot to old bark;
- the share of the sky the crown hides from each piece of wood, leaf and flower;
- the light that shines through a leaf or a petal, the paler back of a leaf, and the light its neighbours and the ground send into the shade;
- the coloured eye at the base of a petal;
- the stalks of flowers and fruit, the cups they end in and the rachis a cluster hangs from, in their own two colours.

They read your lights: ambient and hemisphere lights and an environment map are the sky, and so is a `LightProbe` on Three.js 0.187 (0.188 no longer lights anything with one), and directional lights are the sun. Point and spot lights shine through a leaf too. One limit under `WebGPURenderer`: where more than one light casts a shadow, a leaf turned from a light may shade itself a little, as it does in plain Three.js. The shader code for both renderers is written from one source, the reference renderer's WGSL, into `light.generated.ts`.

## Bark and leaves up close

The bark's ridges, furrows, grain and moss, the pores of a smooth bark, bark that curls or is shed, and a leaf's veins, mottle, coloured margin, wax and felt, are drawn by the Studio's own shaders from two small maps each. The maps are baked for the species when the tree is built, in a worker, so the page does not wait: the tree stands in its plain colours until they are ready, about two to three seconds on a desktop, and then turns to them within a quarter of a second.

```ts
const tree = buildThreeTree(output, family, { maps: 512 }); // texels a side, a power of two from 4; false for none
await tree.ready; // only if you want to show the tree once it is complete
```

- Trees of one species share one set of maps, which is freed with the last of them.
- `tree.ready` refuses, naming the reason, where the maps could not be baked. The tree then keeps its plain colours. With `maps: false` or `crownLight: false`, and where no `Worker` exists, only the stalks of flowers are waited for.
- Far away the detail fades to the colour the tree has without it, so a distant tree does not flicker or change its colour.
- A bark with pores or peeling fetches `three-marks.js`, a tree with flowers `three-stalk.js`, and the first cut `three-cut.js` with `three-cut-glsl.js` or, where WebGPU draws, `three-cut-wgsl.js`. Draw a cut tree with a second kind of renderer and its cut faces have the bark's plain colour there until the other of the two has arrived; if it cannot be fetched, they keep it and the page gets one error. Your bundler finds them.
- Bark follows the tree's own size, also when you scale the tree. Under `WebGPURenderer` a tree drawn through a `BatchedMesh` measures its bark from the batch instead of from each tree.

`crownLight: false` leaves the materials as Three.js lights them. Leaves and flowers then show their front colour on both sides, each varied as before, and petals have no coloured eye.

A material of your own receives this from each geometry, with the light on or off:

| Attribute | On | Holds |
|---|---|---|
| `color` | wood, each vertex | the bark's colour at its age, three normalised 16-bit numbers |
| `instanceColor` | leaves and flowers, each placement | the front colour, varied. On flowers that develop into fruit it is the geometry's `aPetal` |
| `aShade` | wood, each vertex; leaves and flowers, each placement | four normalised bytes: the share of the sky the crown hides; what it is (wood 0, rachis 0.38, flower 0.5, leaf 1); and the two random numbers behind its hue and brightness |
| `aAlong` | leaves and flowers, each vertex | how far along the blade or the petal the vertex stands, from 0 at the base to 1 at the tip (2 on a fruit's skin, -1 on a flower's stalk and -2 on a rachis), and how far across it, from -1 to 1 (on a stalk and a rachis instead its ring times six plus its side, a whole number from 0 up); on leaves also which blade of the placement it is on, so that the needles of a spray differ in hue |
| `aBark` | wood, each vertex | where it stands on the bark, four normalised 16-bit numbers: metres along the limb over a range, the turn round the limb, the square root of its radius over the range, and the range over 1,024 m. Add `output.diagnostics.barkPlace`, a share of a turn and metres, and trees of one species carry their marks apart |

If you merge the meshes into one, build the tree with `merged: true`. All its parts then share one double-sided material, and each has a `color` and, where the leaf has an outline, a `uv`. Merge onto that material: multiply each placement's `instanceColor` into its `color`, copy its `aShade` to its vertices, and keep `uv`, `aAlong` (0 on wood) and `aBark` (0 on leaves and flowers). Flowers that develop into fruit keep a material of their own. A merged tree's flowers have no stalks, because a stalk is laid for each placement as it is drawn. With `maps: false`, the bark of a merged tree takes the leaf's gloss.

You can also give any mesh a material of your own. A tree looks a little greyer under Three.js's `AgXToneMapping` than in the Studio, whose AgX keeps more colour. That comes from the tone mapping, not from the material.

## Many trees

`buildThreeTree` draws every needle at every distance: a 40-year-old spruce is 260 million triangles. A game with many trees draws the far ones coarser. `telperion/forest` does that for you. It is made for a camera above the trees; between the trunks a frame takes about three times as long ([the times](#quality)):

```ts
import { ThreeForest } from "telperion/forest";

// A few grown trees are the models; each planted tree is one of them somewhere. A model is a preset with an age and a
// seed: const family = presetById("norway-spruce"); family.age = 25; family.skeleton.seed = 3;
const models = families.map(family => ({ family, output: engine.build(family, { surface: "limbs", foliage: true, steps: { finest: 0.07 } }) }));
const forest = new ThreeForest(models, { shadowLayer: 1 }); // { tsl } for WebGPURenderer
scene.add(forest);
sun.shadow.camera.layers.enable(1);

const tree = forest.plant(0, matrix); // forest.move(tree, matrix), forest.fell(tree)

// Once a frame, before it is rendered:
forest.update(camera, renderer.domElement.height, sun);
```

`update` draws each tree in view as coarsely as the forest's quality allows. A tree close by draws its own limbs and leaves, finest right before the camera. Detail goes by the distance to the tree, so turning the camera changes no tree. Trees of one model share its data, so one more tree costs a matrix. A `matrix` must scale evenly, and the forest itself must stand unmoved in the scene.

### Quality

`quality` says how early the trees get simpler. You can change it at any time, for example from your game's settings; the next `update` draws at the new one, and nothing is made again:

```ts
const forest = new ThreeForest(models, { quality: "medium", shadowLayer: 1 });
forest.quality = "low"; // "ultra", "high" (the default), "medium" or "low"
```

| `quality` | `finest` | 90 m up, looking down | 60 m up, looking across | from the ground | page memory | loaded after |
| --- | --- | --- | --- | --- | --- | --- |
| `"ultra"` | 0.07 | 18 ms | 21 ms | 49 ms | 728 MB | 17 s |
| `"high"` | 0.07 | 13 ms | 16 ms | 41 ms | 728 MB | 17 s |
| `"medium"` | 0.07 | 11 ms | 12 ms | 25 ms | 728 MB | 17 s |
| `"low"` | 0.07 | 10 ms | 10 ms | 18 ms | 728 MB | 17 s |
| `"low"` | 0.2 | 9 ms | 9 ms | 23 ms | 364 MB | 13 s |

`"high"` looks like `"ultra"` to somebody playing. At `"medium"` you find coarser foliage if you look for it. `"low"` is visibly simpler: beyond about 14 m an oak's leaves lose their lobes, but the trees are the same and the crowns have no gaps.

How this was measured: 4,450 spruces of 3 to 60 years from 11 models, grown in four workers, `WebGLRenderer`, 2560×1440, antialiasing, one shadow map of 4096², an RTX 3080, a headless browser, and no snow or wind of a game's own. A time runs until the card is done. What a visible window adds was not measured. `WebGPURenderer` took 13, 15 and 50 ms at `"high"`.

A quality is two limits in pixels, in the middle of the picture: `group`, the most a group of leaves may be wide, and `leaf`, the most a leaf of the tree's own may stray from its finest shape. They are 6 and 1, 9 and 1, 12 and 2, 16 and 3. Give `group` or `leaf` yourself and it stays, whatever the quality.

### Building the models, shadows and memory

- **Shadows.** With `shadowLayer`, a layer your scene does not use, the shadows are drawn from groups four times as wide, which costs far less. The light's shadow camera has to see that layer, as above; without the `enable` line the trees cast no shadow. Pass the light to `update`, and trees its shadow map cannot hold are left out. Without `shadowLayer` every tree casts the shadow of the mesh it is drawn with. For a tree far away that is a very coarse one, and the area of its shadow was within 6 % of what the next finer steps, 0.6.1's coarsest, cast on six trees just past the change to it, the sun 15° high. A tree up to `shadowReach` metres (15) outside the view still casts one.
- **The edge of the shadow map.** Trees beyond the light's shadow map have no shadow in their crowns and look paler, so from a high camera the edge shows as a line across the forest. Where that matters, let the shadow camera hold what is in view, each frame before `update`:

  ```ts
  const reach = 70 + 3 * camera.position.y, look = camera.getWorldDirection(new Vector3());
  sun.target.position.copy(camera.position).addScaledVector(look, reach - 10).setY(0);
  sun.position.set(60, 90, 40).setLength(2 * reach).add(sun.target.position);
  Object.assign(sun.shadow.camera, { left: -reach, right: reach, top: reach, bottom: -reach, near: 1, far: 4 * reach });
  sun.shadow.camera.updateProjectionMatrix();
  ```

  In the example page's forest, 330 m wide, seen from 60 m up, no edge shows then with one map of 4096², and a frame takes 2 ms more.
- **Models.** `steps: { finest: 0.07 }` suits every quality. `finest` is the width in metres asked of the smallest group of leaves. A tree too close for its finest step draws its own leaves, which is the most work of all. With a field of view of 45° in a picture 1,440 pixels high, that is closer than 20, 14, 10 and 8 m from `"ultra"` to `"low"`; at 0.2 it is 58, 39, 29 and 22 m. So 0.2 saves memory for a forest at `"low"`, or for a camera that stays above the trees. Switched to `"ultra"`, such a forest looks no worse, but it is slower than one built at 0.07: 29 instead of 21 ms looking across, and 86 instead of 49 ms from the ground. A young tree may have no step as fine as you asked, and then draws its own leaves from farther away.
- **How many models.** Few models repeat visibly. Many take memory and loading time, and little a frame. Old trees weigh most: a spruce of 25, 40 and 60 years takes 51, 123 and 232 MB of the page's memory at 0.07, and 24, 59 and 111 MB at 0.2. So `finest: 0.07` doubles what a spruce of 25 years takes, 51 MB against 24. 31 models took 2.16 GB, against 728 MB for 11, and two and a half times as long to load.
- **What the page lets go of.** Under `WebGLRenderer` the page drops its copy of a mesh once the card has it: after all three views the 11 models held 330 MB. `WebGPURenderer` does not say when that is, so there the page keeps its copy, about 780 MB.
- **Only the wood it draws.** `surface: "limbs"` builds the trunk and the branches at least 1 cm in radius; the thinner wood comes gathered with the steps. With `surface: true` the forest looks the same and holds the same once it is made, but the outputs take up to twice the memory until you let go of them. A tree drawn alone needs `surface: true`: `buildThreeTree` of a `"limbs"` output lacks the thin twigs.
- **Letting go of the outputs.** The forest keeps what it draws. Once the forest, and the [sights](#line-of-sight) if you ask for any, are made, drop your own references to the outputs, or the rest of them stays in memory too: a spruce of 60 years with its whole wood then takes 470 instead of 230 MB.
- **Loading, and new models later.** The models of a forest are fixed when it is made, and making it holds the page: half a second to a second for a spruce of 60 years. So make one `ThreeForest` a model, one after another, and let the page draw between them. That costs nothing to draw: 11 forests of one model took as long a frame as one forest of 11. A new age or species later is one more forest.

  ```ts
  const forests: ThreeForest[] = [];
  for (const model of models) {
    const forest = new ThreeForest([model], { shadowLayer: 1 });
    forests.push(forest);
    scene.add(forest);
    await new Promise(done => requestAnimationFrame(() => setTimeout(done))); // the page draws once
  }
  // Once a frame: for (const forest of forests) forest.update(camera, renderer.domElement.height, sun);

  // A model no tree needs any more. Its memory is free once nothing of yours holds the forest or its output:
  const [old] = forests.splice(0, 1);
  scene.remove(old);
  old.dispose();
  ```
- **A lost WebGL context.** A browser may take the card away from a page, for example when a computer wakes up, and give it back later. Three.js then uploads its meshes again, but the forest has let its copies go, so its trees do not come back by themselves. Make the forest again:

  ```ts
  function makeForest() {
    const made = new ThreeForest(models, { shadowLayer: 1 });
    for (const { model, matrix } of places) made.plant(model, matrix); // your own list of where trees stand
    scene.add(made);
    return made;
  }
  let forest = makeForest(); // in place of the `const` above
  const canvas = renderer.domElement;
  canvas.addEventListener("webglcontextlost", () => { scene.remove(forest); forest.dispose(); });
  canvas.addEventListener("webglcontextrestored", () => { forest = makeForest(); });
  ```

  That needs the models' outputs. Keep them, which costs the memory above, or build them again.
- **What you can see.** A tree drawn as steps has a smooth trunk without bark or moss. On a bare trunk you may notice the bark appear as you walk up: a 40-year-old oak changes 27, 20, 17 and 14 m from its trunk, from `"ultra"` to `"low"`, in a picture 1,440 pixels high. The twigs of a tree right before the camera, 30 to 40 cm away, are flat strips with small breaks.
- **Freeing it.** `dispose()` frees all it made. `ready` settles when the models wear their bark's and leaves' maps.

[`apps/three-forest`](../../apps/three-forest/main.ts) is a page with 4,000 trees and 450 seedlings; `npm run dev` serves it at `/three-forest.html`.

### Your own instancing

To instance the trees yourself, build with `steps: true`, and `buildThreeSteps` gives the whole tree as plain meshes from coarse to fine, for you to instance:

```ts
import { InstancedMesh, MathUtils, type Matrix4, type PerspectiveCamera } from "three";
import { buildThreeSteps } from "telperion/three";

const output = engine.build(family, { surface: true, foliage: true, steps: true });
const { steps, foliage, wood } = buildThreeSteps(output, family); // coarsest first; { tsl } for WebGPURenderer

// Two meshes a step. Every tree of this model is one instance of one step.
const MOST = 4000;
const drawn = steps.map(step => [new InstancedMesh(step.foliage, foliage, MOST), new InstancedMesh(step.wood, wood, MOST)]);
for (const mesh of drawn.flat()) { mesh.frustumCulled = false; scene.add(mesh); }

function update(trees: { matrix: Matrix4; distance: number }[], camera: PerspectiveCamera, height: number) {
  for (const mesh of drawn.flat()) mesh.count = 0;
  const near: Matrix4[] = [];
  const pixels = height / (2 * Math.tan(MathUtils.degToRad(camera.fov / 2))); // what a metre spans, one metre away
  for (const { matrix, distance } of trees) {
    const k = steps.findIndex(step => step.error * pixels / distance <= 6);
    if (k < 0) near.push(matrix); // too close for any step
    else for (const mesh of drawn[k]) mesh.setMatrixAt(mesh.count++, matrix);
  }
  for (const mesh of drawn.flat()) mesh.instanceMatrix.needsUpdate = true;
  return near; // draw the group of buildThreeTree at each of these
}
```

A step gathers leaves, flowers and thin twigs into groups of `error` metres. Each group is drawn as one larger leaf and one twig, in the group's place and turned as it is. Every group is made from this tree's own shoots, and none is a picture. Deep in the crown, where the leaves around it hide it, a group may be up to twice as wide; on a bare tree none is. Draw a step where `error` spans at most 6 pixels, as above; multiply `error` by the tree's scale if you scale it, by the largest part where height and width are scaled apart. A smaller number looks finer and costs more. A tree too close even for the finest step, from about 30 pixels a metre on, is drawn as `buildThreeTree`'s group. `buildThreeTree(output, family, { error: 0.02 })` draws each leaf, shoot and flower at the coarsest of its own levels that strays at most 0.02 m from the finest, so a spruce's shoot is 6 triangles there and not 1,600. `output.foliage.levels` holds those levels.

The steps reach far enough for a map seen whole. The coarsest is for a tree some 15 to 20 pixels tall and is still made from the tree's own shoots:

| Tree | Coarsest step, `error` | Triangles, leaves + wood |
| --- | --- | --- |
| Norway spruce, 12 years | 1.6 m | 170 + 30 |
| Norway spruce, 30 years | 4.5 m | 120 + 30 |
| Norway spruce, 60 years | 9.1 m | 72 + 18 |
| Silver birch, 40 years | 4.5 m | 136 + 42 |
| Oregon white oak, 40 years | 3.2 m | 130 + 30 |
| Scots pine, 40 years | 3.2 m | 68 + 18 |

A Japanese maple of 40 years ends at 190 triangles, a weeping willow at 260, and a bare tree at up to 300. 3,788 spruces of six models, all in one picture of 1920×1080 from 1,070 m, are 0.8 million triangles and take an RTX 3080 0.62 ms, their shadows aside; in 0.6.0 they were 8.3 million and took 3.1 ms.

At that distance a step keeps the tree's height to 1.5 % or two pixels, its outline to 2.5 % or two pixels, and the area it covers from the side to 5 %. A tree without leaves keeps its cover as well, but its outline can be 3.5 pixels off, or 2.5 %, and its top 5 pixels, since the tips of its twigs are thinner than a pixel there.

`steps: { finest: 0.8 }` stops at groups of 0.8 m, for a game that never comes close; the default is 0.2 m. Every vertex has a `color`, already varied as `instanceColor` is, and the `aShade` of the table above. Where the tree flowers, or its leaves are needles or folded, as a date palm's, a vertex also has `aAlong` (in normalised bytes where nothing flowers), of which two numbers count: the first how far along its petal a flower's vertex stands, the third which side of itself a leaf shows, 0.25 the upper and 0.5 the under one alone, 0 both. Leaves take the gloss and tint of the leaf up close as one mean, `output.steps.leaf`, and `maps: false` leaves that out. A leaf whose lobes or teeth its mesh does not follow has a `uv` for its outline; a birch's, for one, is drawn whole and has none. There is no `aBark`. The fourth number of `normal`, also there as `aWithin`, is the share of the sun that comes through the group a leaf stands for; the material darkens the leaf by it as you look toward the sun. `output.steps` holds the plain arrays. `dispose()` frees them all.

### Your own snow and wind

The materials of `buildThreeSteps` and `buildThreeTree` light themselves in `onBeforeCompile`, so call what is there before you add to it. Bend after `#include <begin_vertex>`, and colour after `#include <emissivemap_fragment>`: what you write at `#include <color_fragment>` shows on the wood alone, because the leaf's own colour comes after it, and its veins later still. For `WebGLRenderer`, with `foliage` and `wood` from the example above:

```ts
import type { Material } from "three";

const seconds = { value: 0 }, snow = { value: 0.8 }; // set seconds.value every frame
function weather(material: Material, sways = true) {
  const before = material.onBeforeCompile, key = material.customProgramCacheKey.bind(material);
  material.onBeforeCompile = (shader, renderer) => {
    before.call(material, shader, renderer);
    Object.assign(shader.uniforms, { seconds, snow });
    shader.vertexShader = "uniform float seconds;\nvarying vec3 vUp;\n" + shader.vertexShader
      .replace("#include <beginnormal_vertex>", "#include <beginnormal_vertex>\nvUp = objectNormal;\n#ifdef USE_INSTANCING\nvUp = mat3(instanceMatrix) * vUp;\n#endif\nvUp = mat3(modelMatrix) * vUp;");
    if (sways) shader.vertexShader = shader.vertexShader
      .replace("#include <begin_vertex>", "#include <begin_vertex>\ntransformed.x += 0.0003 * position.y * position.y * sin(1.7 * seconds + 0.05 * instanceMatrix[3].x);");
    shader.fragmentShader = "uniform float snow;\nvarying vec3 vUp;\n" + shader.fragmentShader
      .replace("#include <emissivemap_fragment>", "#include <emissivemap_fragment>\ndiffuseColor.rgb = mix(diffuseColor.rgb, vec3(0.9), snow * smoothstep(0.1, 0.8, normalize(vUp).y));");
  };
  material.customProgramCacheKey = () => key() + ":weather" + sways; // asked anew: the bark joins later
}
weather(foliage);
weather(wood);
// A tree drawn close by, from buildThreeTree: the same snow. Its leaves are placed one by one, so not this bend.
// Its pieces of wood share one material, so take each once:
// for (const material of new Set((tree.children as Mesh[]).map(part => part.material as Material))) weather(material, false);
```

All steps of a tree wear these two materials, so its snow stays when its detail changes. `buildThreeTree` makes materials of its own: without the same snow, a tree turns green as you come close. A conifer close by stays greener even so, because its needles point every way: the same snow lightened a spruce half as much as it did the spruce's steps, and a birch the same. Where that shows, build `steps: { finest: 0.07 }`, so that the steps reach closer to the camera.

Three.js draws shadows with a material of its own, so the shadow stands still. To move it too, give each mesh a `customDepthMaterial` with the same bend. `ThreeForest` has no place for a material of yours: a forest with its own snow or wind is instanced with `buildThreeSteps`.

### Limits of distant trees

- A forest repeats its models: two trees of one model are the same tree, turned and scaled.
- The models of a `ThreeForest` are fixed when it is made. A new age or species later is one more forest beside it.
- A forest costs more from the ground than from above, and most when it is built with a coarse `finest` and drawn at a high quality ([the times](#quality)).
- A `Raycaster` passes through a `ThreeForest`, because the page no longer holds its triangles. To pick a tree with the mouse, test the ray against a shape of your own at each tree's `matrix`, such as a cylinder.
- Neither a step nor a forest moves in wind: a step is one mesh for every tree of its model, and its groups gather leaves of several limbs. Trees that must sway stand beside the forest as `buildThreeTree` groups.
- A step's fruit is drawn in the petals' colour. Near you a forest draws it in full.
- A forest shows its models in the season they were built in. For another season, build other models and plant the trees on those.
- A step is within 10 % of the brightness of the tree it stands for, with the sun behind you, against it and from above, with three exceptions. The pine's and the cherry's figures are the mean of ten trees, the others of two or three. With the sun behind you, the coarsest steps of an old spruce are too bright: at 60 years it is 12 to 16 % brighter from 800 m on (under `WebGPURenderer` 10 to 21 % from 560 m on). A pine of 40 years is 11 % brighter against the sun from 25 m, under `WebGPURenderer` alone. And a Yoshino cherry in flower is 16 to 19 % brighter from above in its steps for 400 m and more.
- **The bias of your shadow map.** The steps let through as much sun as the tree does under a shadow map with a `normalBias` of 5 cm (`light.shadow.normalBias = 0.05`). A tighter bias darkens the tree up close, because its leaves then shade one another from nearer. At 1 cm the steps come out 5 to 15 % too bright against the sun.
- The steps wider than an eighth of the tree, for a tree under some 45 pixels tall, stray further. They are new in 0.6.2. A hundred triangles show one tree brighter and its neighbour darker, so each figure is the mean of several trees of different seeds, two or three for brightness (ten for the cherry) and up to ten for what is covered, over those steps from its lowest to its highest, with the single trees in brackets. All are a share of what the tree itself shows; "from the side" is the worst of eight sides:

  | Tree | Brightness, sun behind you | Against the sun | From above | Covers from above | From the side |
  | --- | --- | --- | --- | --- | --- |
  | Spruce, 9 years | 102 to 107 % (99 to 109) | 101 to 103 % (99 to 106) | 94 to 96 % (90 to 99) | 98 to 102 % (87 to 107) | 95 to 99 % (92 to 99) |
  | Spruce, 12 | 102 to 105 % (101 to 105) | 99 to 104 % (96 to 106) | 93 to 96 % (90 to 97) | 99 to 101 % (97 to 102) | 95 to 99 % (92 to 100) |
  | Spruce, 30 | 106 to 110 % (104 to 113) | 98 to 99 % (94 to 101) | 93 to 94 % (90 to 97) | 100 % (97 to 102) | 96 to 98 % (92 to 99) |
  | Spruce, 60 | 112 to 116 % (109 to 119) | 92 to 97 % (85 to 99) | 92 to 94 % (87 to 98) | 99 to 100 % (93 to 102) | 97 to 98 % (93 to 99) |
  | Pine, 40 | 105 to 115 % (104 to 115) | 98 to 104 % (94 to 104) | 104 to 108 % (102 to 110) | 99 to 101 % (92 to 109) | 93 to 97 % (89 to 99) |
  | Birch, 40 | 97 to 106 % (96 to 109) | 104 to 108 % (99 to 109) | 101 to 106 % (93 to 110) | 94 to 99 % (80 to 108) | 92 to 94 % (86 to 97) |
  | Oak, 40 | 106 to 109 % (104 to 109) | 100 to 109 % (97 to 112) | 100 to 104 % (95 to 106) | 106 to 107 % (102 to 111) | 99 to 101 % (95 to 102) |
  | Cherry, 40 | 101 to 104 % (97 to 114) | 99 to 101 % (96 to 108) | 110 to 119 % (107 to 128) | 100 % (94 to 105) | 95 to 98 % (92 to 99) |
  | Willow, 40 | 105 to 109 % (101 to 111) | 102 to 105 % (102 to 107) | 103 to 108 % (101 to 116) | 97 to 100 % (88 to 103) | 96 to 99 % (94 to 100) |
  | Japanese maple, 40 | 101 to 103 % (99 to 108) | 94 to 98 % (92 to 99) | 97 to 98 % (93 to 103) | 94 to 98 % (89 to 100) | 94 to 96 % (92 to 98) |
  | Birch, 40, bare | – | – | – | 71 to 86 % (62 to 98) | 91 to 94 % (86 to 100) |
  | Oak, 40, bare | – | – | – | 80 to 92 % (67 to 97) | 91 to 96 % (88 to 99) |

  - A birch's trunk is a thicker stick there, with the dark bark of the twigs.
  - The coarsest step of a birch of 8 years, some 56 triangles, covers 87 % of it from above, a single tree 67 %.
  - Without leaves a birch is 19 to 34 % darker, because the few sticks left have the bark of its twigs and not its white trunk's. A bare oak is up to 26 % brighter with the sun and 16 % darker against it. These are of one tree each.
- As a tree comes closer, one change of step shows more than the others in figures: from the last of those steps to the next finer one a spruce gets up to 3 % darker with the sun behind you, and up to 3 % brighter or darker against it.
- For a leafless tree, build the family in winter (`family.bloom.displayPhase = 0`). If you hide the leaves of a summer step instead, its bare wood covers up to 15 % less than the tree's.
- A step has no bark ridges and no leaf veins. On the tree itself they have faded at that distance.
- A conifer drawn with `error`, or near you in a forest, has flat blades for needles. They are lit as the round needles they stand for.

## The leaf's outline

The leaf mesh is a plain carrier. Where the family lobes or serrates the margin, `output.foliage.mask` holds the outline as `{ edge, texels, uv }`: a square texture of white RGBA bytes, `edge` texels a side, whose alpha is the outline, and each leaf vertex's texture coordinates. It is made from the same description the Studio draws. It is `null` where the mesh already is the outline, as for a plain blade or a needle, and petals never need one. The first build of a leaf takes about 0.1 s longer for it. Build with `mask: false` if you do not need it. `buildThreeTree` applies it as a `map` with `alphaTest: 0.5`, so it adds no triangles and Three.js cuts the shadow with it too.

If you draw the raw arrays yourself, use the mask in this way:

```ts
import { BufferAttribute } from "three";
import { outline } from "telperion/three";

const { mask } = output.foliage!;
if (mask) {
  geometry.setAttribute("uv", new BufferAttribute(mask.uv, 2)); // beside foliage.positions
  material.map = outline(mask); // or in your own shaders, the shadow's too:
  material.alphaTest = 0.5; // if (texture2D(outline, vUv).a < 0.5) discard;
}
```

`outline` also makes the smaller copies of the picture that a distant leaf reads. In a renderer of your own make them alike: each texel the mean of the four it stands for, and the last, a single texel, at least one half. A leaf seen edge-on reads that one alone, and vanishes where it falls short. The alpha outside a narrow leaf is a little above zero so that the leaf keeps its area when it covers only a few pixels.

## Motion

An output built with `motion: true` makes a tree that moves, by the core's own wind and contact solver:

```ts
const output = engine.build(family, { surface: true, foliage: true, motion: true });
const tree = buildThreeTree(output, family);
tree.setWind(0.6, 45, 0.35); // strength 0..1, direction in degrees, gust 0..1
tree.setContacts([{ centre: [1.2, 3, 0], radius: 0.4, push: [0, -1, 0] }]); // in the tree's own space
renderer.setAnimationLoop(ms => {
  tree.updateMotion(ms / 1000); // true while a limb is off rest
  const tip = tree.deformPoint(7, output.motion!.limbs[7].tipRest); // where limb 7's tip stands now, in the tree's space
  renderer.render(scene, camera);
});
```

Keep the engine alive while the tree moves: the solver runs in it, and one engine moves the one tree it built last. Each mesh carries an `aLimbId` attribute (per vertex on the wood, per instance on the leaves and flowers), and the limbs' poses live in one float `DataTexture`, five texels a limb, that `updateMotion` uploads only while a limb is off rest. The materials stay `MeshStandardMaterial`; `onBeforeCompile` writes the reference renderer's cantilever into their vertex shader, moving each wood vertex and its normal, and each leaf and floret whole about its seat. On a cluster with a rachis or forking stalks that is the one seat of them all, in an `aSeat` attribute, so that the stalks stay joined. Each mesh also carries a bent `customDepthMaterial` and `customDistanceMaterial`, so a tree with `castShadow` set casts the shadow of the pose it is drawn in. At rest the shader takes the still tree's path, and `tree.dispose()` frees the pose texture with the rest.

`tree.applyPoses(poses)` draws poses a consumer computed itself, for instance from a worker stepping `TreeMotion`. Every method throws on a tree built without `motion`.

What it does not do, by measurement or by design:

- It moves under `WebGLRenderer` only. `WebGPURenderer` does not call `onBeforeCompile`, so the tree draws there at rest (read from three 0.187's source; not run).
- A leaf moves with its limb and does not flutter on its own hinge, as the reference renderer's leaves do.
- A moving mesh is never frustum-culled, because a bend carries it out of its rest bounds.

## Cutting a tree

A standing tree can be cut anywhere. What falls and the tree that stays both show the wood inside, with the rings of the tree's own years, the heart, the sapwood and the marks of the tool.

```ts
await tree.prepareCut(); // optional: when the player takes out the saw

// A point on the cut and the way out of what is cut off, in the tree's own space.
const pieces = await tree.cut([{ point: [0, 1.2, 0], normal: [0, -1, 0] }], "chainsaw");
for (const piece of pieces) scene.attach(piece); // empty: no wood was there

// In every frame, with the seconds since the last one: the stems too light to be a piece fall by themselves.
for (const piece of pieces) piece.fall(seconds);
```

- **What is cut off** is all that lies behind every plane you give. One plane fells the tree or takes its top; a second one keeps the cut to one side of the crown.
- **The tool** is `"chainsaw"` (the default), `"handsaw"`, `"axe"`, `"break"` for a tree the wind broke, or eleven numbers of your own, below.
- **The pieces** come heaviest first, one for each stem the cut lets go of. A level cut also goes through the limbs that stand beside the trunk, and nothing joins those to it: each is a piece of its own. Limbs whose wood touches at the cut stay together.
- **A piece** is a `Group` in the tree's own space, in the pose the tree had. It hangs on the tree until you take it: `scene.attach(piece)` hands it to your physics where it stands. `piece.weight` is what its green wood weighs in kilograms, `piece.centre` the middle of that. `piece.dispose()` frees it. `piece.clone()` is drawn from the same meshes; one taken before `piece.ready` keeps the coarser face of a break. It is drawn from the tree's vertices and materials, so dispose of the tree after its pieces.
- **Light stems** need no body of their own. All that weigh less than `smallest` come together in one last piece, whose `twigs` is how many they are: give a body only to a piece whose `twigs` is 0. The heaviest stem is always a piece of its own, however light it is. `piece.fall(seconds)` lets them fall, each by itself, and says whether any still does; on every other piece it does nothing, so you can call it on all. They are moved on the graphics card, so a ray or a bounding box finds them where they stood.
- **Draw calls.** A cut tree takes about twice as many as a whole one: a 60-year-old oak sawn into 13 pieces and 81 light stems went from 72 to 141, shadows included. All light stems together are three meshes, or four with flowers. Every other piece but the heaviest has its own copy of the vertices it uses, about 15 MB for that oak, which `piece.dispose()` frees.
- **The options** are a third argument, `tree.cut(region, tool, { smallest, ground })`. `smallest` is the lightest stem that is a piece of its own, 1 kg unless you say otherwise; that number was chosen by eye and has no source. `ground` is the plane the light stems come to lie on, a `point` and a `normal` in the tree's own space: level at the foot of the trunk unless you say otherwise. A tree in the wind lets its twigs go as they were bent, and they straighten in the first third of a second. It is one plane for the whole cut, so on uneven ground a twig can end a little above or in it.
- **More cuts** of the same tree work the same way, one after another. A piece cannot be cut again.
- **`prepareCut()`** grows the tree a second time in a worker and holds it, which takes about as long as it took to build. Without it the first cut does the same and comes that much later. The held tree takes 25 to 100 MB for most trees and up to 290 MB for a large spruce. `releaseCut()` gives that back; a later cut holds it again. The tree is grown from the family you gave `buildThreeTree`, so leave that as it was, or build from a copy (`structuredClone(family)`). One that would grow another shape by now is refused; one with only other colours or light is cut, and the cut wood takes those it has when the tree is first held. `dispose()` releases it too, and a cut still under way then rejects.
- **The time.** The page never waits for the worker. What the graphics card needs is handed over a little in every frame, so the tree is seen whole until its pieces are ready. On an RTX 3080 with `WebGPURenderer` that took a tenth of a second or less for a birch of 20 years and a pine of 40, and a quarter of a second for an oak of 60 sawn into 13 pieces and 81 light stems. It took at most 7 ms of any frame. A larger tree, or a busy machine, takes longer. A break shows a coarser face first and the fine one shortly after; `await piece.ready` waits for it, for a still picture say. It rejects where the tree was disposed of, or released with `releaseCut()`, before the fine face was made; what a release leaves standing keeps its coarser face.
- A clone, and a tree that has clones, share their meshes and refuse to be cut. Build a tree that is to be cut with a `buildThreeTree` of its own. The trees of a `ThreeForest` cannot be cut; put a tree of your own in the place of one.
- `output` still describes the whole tree, so what you made from it (contacts, colliders, a sight object) still knows the part that fell.

The eleven numbers of a tool, in metres unless it says otherwise. One at zero adds nothing.

| # | Number | Chainsaw | Axe | Break |
|---|---|---|---|---|
| 1 | Depth of a saw's strokes | 0.0016 | 0 | 0 |
| 2 | Distance between strokes | 0.008 | 0 | 0 |
| 3 | Radius the strokes bend along | 0.55 | 0 | 0 |
| 4 | Step where the cut from the other side met the first | 0.004 | 0 | 0 |
| 5 | Height of the fibres torn between the two | 0.012 | 0 | 0 |
| 6 | Breadth of an axe's chip | 0 | 0.055 | 0 |
| 7 | How far a chip's floor leans, as a slope | 0 | 0.42 | 0 |
| 8 | Slope of the two sides an axe works down | 0 | 0.75 | 0 |
| 9 | Length of a break's splinters, in radii of the limb | 0 | 0 | 2.2 |
| 10 | Width of the narrowest splinters | 0 | 0 | 0.012 |
| 11 | How far the bark is torn back | 0.006 | 0.008 | 0.02 |

[`apps/three-cut`](../../apps/three-cut/main.ts) is a small page to try it: click a tree, and it is cut there and falls. `npm run dev` serves it at `/three-cut.html`.

## Line of sight

`telperion/sight` tells a game how much of a target a tree hides, and takes Three.js vectors and quaternions as they are:

```ts
import { createSight, PlacedSight } from "telperion/sight";

const sight = createSight(output); // output built with { foliage: true, structure: true }, once a model
const placed = new PlacedSight(sight, tree.position, tree.quaternion, tree.scale); // once an instance, for a tree added to the scene itself
const seen = placed.visible(guard.position, player.position, 0.4); // 0 hidden, 1 in the open
```

`tree.scale` may differ along its axes. It answers for the tree at rest: wind is not included, and a tree that is cut or built again needs a new sight object. For the trees of a `ThreeForest`, and any other stand, [docs/sight.md](../../docs/sight.md) shows how to ask them all at once with `SightForest`.

## Versions of Three.js

The tree is lit inside Three.js's own shaders, whose inner names change between releases. So the peer range names the versions it is tested on, 0.187 and 0.188, and leaves a later one out until the tree is known to draw there. Under an environment map the two versions draw one picture. Under a sky or a level light 0.188 looks a little glossier, since it mirrors those lights in every material, the ground beside the tree too. `WebGPURenderer` draws the tree in a browser without WebGPU as well, on WebGL 2.

## Packaging

This directory is the adapter's one source. The `telperion` package builds `three.ts` into `dist/three.js`, with the light in the crown beside it in `dist/three-light.js` and the bark in `dist/three-bark.js`, the marks of some barks in `dist/three-marks.js`, the stalks of flowers in `dist/three-stalk.js`, the scales of cones, fetched only for a tree that bears them, in `dist/three-cone.js`, the sway in `dist/three-bend.js` and the cuts in `dist/three-cut.js`, with their shader in `dist/three-cut-glsl.js` and `dist/three-cut-wgsl.js` and their worker `dist/cut.js`, and exports it as `telperion/three`. `forest.ts` becomes `dist/forest.js`, exported as `telperion/forest`. Both have their declarations in `dist/three/`; `three` and `telperion` stay imports there, so no file carries Three.js or any of the core (each under its own ceiling in `scripts/artifact-budgets.json`). `three` 0.187 or 0.188 is an optional peer dependency of `telperion`: only a consumer who imports `telperion/three` or `telperion/forest` installs it. Inside this repository the same files are the private workspace package `@telperion/three`, which nothing publishes: the `@telperion` npm scope belongs to someone else, and the owner chose the subpath over a package of its own (13 Dec 2026).

## Colour

The colour rows are linear reflectances and go into Three.js's linear working colour space unconverted. A leaf's colour is its front colour turned about the grey axis by a hue offset between `hueRangeLow` and `hueRangeHigh` and scaled by one plus a brightness offset between `brightnessRangeLow` and `brightnessRangeHigh`, drawn from the leaf's lasting key (`leafKey`) by the same hash the reference renderer uses, so a leaf keeps its colour as the tree grows; flowers vary the same way from the bloom front colour, by their placement's index. The wood's `color` attribute holds the bark colour turned toward the mature bark's and the shoot's by each vertex's `barkAges`. Leaves and flowers are double-sided, with roughness `1 − cuticleGloss`. Of the reference renderer's further shading these are not mapped: burls, the outline a deep bark gives a trunk against the sky, a silvered leaf back, each leaf's own bend, withered leaves, the grain of a fruit's stalk, the shadow a stalk casts, and the glow of Telperion and Laurelin.
