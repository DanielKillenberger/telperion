# telperion/three

A grown Telperion tree as a Three.js `Group`, built from `telperion`'s public output alone: one mesh per wood chunk on a bark `MeshStandardMaterial`, and one `InstancedMesh` each for the leaves and, where the tree flowers, the flowers. Colours, roughness, each leaf's own hue and brightness, and the way the crown shades and lights itself ([below](#light-in-the-crown)) come from the family's material rows; nothing is species-specific. A lobed or toothed leaf is cut to its outline, in the picture and in its shadow ([below](#the-leafs-outline)). Every material is a `MeshStandardMaterial`, lit by your scene's own lights, shadows, environment, fog and tone mapping, under `WebGLRenderer` and `WebGPURenderer` (`three/webgpu`) alike. `three` is a peer dependency: 0.187 or 0.188, the versions every change is drawn on ([below](#versions-of-threejs)).

Developing flowers use per-instance attributes for petal scale, skin scale and ripeness, with separate cuticle roughness. The same mesh carries the developed shape into shadow passes. WebGL needs no extra setup. `WebGPURenderer` needs the `three/tsl` module, for the light in the crown as well as for fruit, so pass it as an option. Without it a tree with developing fruit raises an error that names the option when it is first drawn, or earlier if you call `await renderer.compileAsync(scene, camera)` before the first picture, and any other tree is lit as Three.js lights a plain material.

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
- A bark with pores or peeling fetches `three-marks.js`, and a tree with flowers `three-stalk.js`. Your bundler finds both.
- Bark follows the tree's own size, also when you scale the tree. Under `WebGPURenderer` a tree drawn through a `BatchedMesh` measures its bark from the batch instead of from each tree.

`crownLight: false` leaves the materials as Three.js lights them. Leaves and flowers then show their front colour on both sides, each varied as before, and petals have no coloured eye.

A material of your own receives this from each geometry, with the light on or off:

| Attribute | On | Holds |
|---|---|---|
| `color` | wood, each vertex | the bark's colour at its age, three normalised 16-bit numbers |
| `instanceColor` | leaves and flowers, each placement | the front colour, varied. On flowers that develop into fruit it is the geometry's `aPetal` |
| `aShade` | wood, each vertex; leaves and flowers, each placement | four normalised bytes: the share of the sky the crown hides; what it is (wood 0, rachis 0.38, flower 0.5, leaf 1); and the two random numbers behind its hue and brightness |
| `aAlong` | leaves and flowers, each vertex | how far along the blade or the petal the vertex stands, from 0 at the base to 1 at the tip (2 on a fruit's skin, -1 on a flower's stalk and -2 on a rachis), and how far across it, from -1 to 1 (on a stalk and a rachis instead its ring times six plus its side, a whole number from 0 up); on leaves also which blade of the placement it is on, so that the needles of a spray differ in hue |
| `aBark` | wood, each vertex | where it stands on the bark, four normalised 16-bit numbers: metres along the limb over a range, the turn round the limb, the square root of its radius over the range, and the range over 1,024 m |

If you merge the meshes into one, build the tree with `merged: true`. All its parts then share one double-sided material, and each has a `color` and, where the leaf has an outline, a `uv`. Merge onto that material: multiply each placement's `instanceColor` into its `color`, copy its `aShade` to its vertices, and keep `uv`, `aAlong` (0 on wood) and `aBark` (0 on leaves and flowers). Flowers that develop into fruit keep a material of their own. A merged tree's flowers have no stalks, because a stalk is laid for each placement as it is drawn. With `maps: false`, the bark of a merged tree takes the leaf's gloss.

You can also give any mesh a material of your own. A tree looks a little greyer under Three.js's `AgXToneMapping` than in the Studio, whose AgX keeps more colour. That comes from the tone mapping, not from the material.

## Many trees

`buildThreeTree` draws every needle at every distance: a 40-year-old spruce is 170 million triangles. A game with many trees draws the far ones coarser. `telperion/forest` does that for you:

```ts
import { ThreeForest } from "telperion/forest";

// A few grown trees are the models; each planted tree is one of them somewhere. A model is a preset with an age and a
// seed: const family = presetById("norway-spruce"); family.age = 25; family.skeleton.seed = 3;
const models = families.map(family => ({ family, output: engine.build(family, { surface: true, foliage: true, steps: { finest: 0.07 } }) }));
const forest = new ThreeForest(models, { shadowLayer: 1 }); // { tsl } for WebGPURenderer
scene.add(forest);
sun.shadow.camera.layers.enable(1);

const tree = forest.plant(0, matrix); // forest.move(tree, matrix), forest.fell(tree)

// Once a frame, before it is rendered:
forest.update(camera, renderer.domElement.height, sun);
```

`update` draws each tree in view at the coarsest detail that keeps two limits: a group of leaves spans at most `group` pixels (6), and a leaf of its own mesh strays at most `leaf` pixels (1) from its finest. Both go by the distance to the tree, so turning the camera changes no tree; they hold in the middle of the picture, and perspective stretches things towards its corners. A tree close by draws its own leaves, finest right before the camera. Trees of one model share its data, so one more tree costs a matrix. A `matrix` must scale evenly, and the forest itself must stand unmoved in the scene.

- **Shadows.** With `shadowLayer`, a layer your scene does not use, the shadows are drawn from groups four times as wide, which costs far less. The light's shadow camera has to see that layer, as above; without the `enable` line the trees cast no shadow. Pass the light to `update`, and trees its shadow map cannot hold are left out. Without `shadowLayer` every tree casts the shadow of the mesh it is drawn with. A tree up to `shadowReach` metres (15) outside the view still casts one.
- **Models.** How the models are built decides memory, loading and the speed near a tree. `{ finest: 0.07 }` suits most games:

  | `steps` | memory of a spruce of 25, 40, 60 years | from 90 m up, looking down | from 60 m up, looking across | from the ground |
  | --- | --- | --- | --- | --- |
  | `{ finest: 0.2 }` | 33, 113, 270 MB | 19 ms | 39 ms | 107 ms |
  | `{ finest: 0.07 }` | 40, 155, 363 MB | 17 ms | 20 ms | 54 ms |
  | `{ finest: 0.07, wood: 0.025 }` | 58, 207, 486 MB | 17 ms | 19 ms | 44 ms |

  How this was timed: 4,450 spruces of 3 to 60 years from 11 models, `WebGLRenderer`, 2560×1440, antialiasing, one shadow map of 4096², an RTX 3080, a headless browser, and no snow or wind of a game's own. A time runs until the card is done. What a visible window adds was not measured. `WebGPURenderer` took 17 ms from above and 62 ms from the ground with `{ finest: 0.07 }`.

  The cheapest ways to a faster picture are younger trees, no antialiasing and fewer models: from 90 m up, 4,000 spruces of up to 40 years from 3 models took 10 ms, leaving antialiasing off saved 4 ms, and 11 models took 2 ms less than 31.

  `finest` is the width in metres asked of the smallest group of leaves. A tree too close for its finest step is drawn with all its own leaves and all its own wood, which is millions of triangles for an old spruce: with a field of view of 45° in a picture 1,440 pixels high, closer than about 20 m at 0.07 and 58 m at 0.2. So use 0.2 only where the camera never comes closer than that. `wood` adds a lighter wood for those near trees. A young tree may have no step as fine as you asked; `output.steps!.levels.filter(step => step.foliage.indices.length).at(-1)!.error` is the width it got.
- **How many models.** Few models repeat visibly. Many take memory and loading time, and little a frame: with `{ finest: 0.07 }`, 11 spruce models took 1.2 GB and 13 s to load with four workers, and 31 models 3.4 GB and 28 s, at 17 and 19 ms from above. Old trees weigh most.
- **Letting go of the outputs.** The forest keeps what it draws. Once the forest, and the [sights](#line-of-sight) if you ask for any, are made, drop your own references to the outputs, or the rest of them stays in memory too: about a quarter more.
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

A step gathers leaves, flowers and thin twigs into groups of `error` metres. Each group is drawn as one larger leaf and one twig, in the group's place and turned as it is. Every group is made from this tree's own shoots, and none is a picture. Deep in the crown, where the leaves around it hide it, a group may be up to twice as wide; on a bare tree none is. Draw a step where `error` spans at most 6 pixels, as above; multiply `error` by the tree's scale if you scale it. A smaller number looks finer and costs more. A tree too close even for the finest step, from about 30 pixels a metre on, is drawn as `buildThreeTree`'s group. `buildThreeTree(output, family, { error: 0.02 })` draws each leaf, shoot and flower at the coarsest of its own levels that strays at most 0.02 m from the finest, so a spruce's shoot is 6 triangles there and not 2,336. `output.foliage.levels` holds those levels.

At that distance a step keeps the tree's height to 1.5 % or two pixels, its outline to 2.5 % or two pixels, and the area it covers to 5 %. A tree without leaves keeps its cover as well, but its outline can be 3.5 pixels off, or 2.5 %, and its top 5 pixels, since the tips of its twigs are thinner than a pixel there.

`steps: { finest: 0.8 }` stops at groups of 0.8 m, for a game that never comes close; the default is 0.2 m. Every vertex has a `color`, already varied as `instanceColor` is, and the `aShade` of the table above. A crown with flowers also has `aAlong`, one number a vertex: how far along the petal it stands, 0 on leaves. A lobed or toothed leaf has a `uv` for its outline. There is no `aBark`. The fourth number of `normal`, also there as `aWithin`, is the share of the sun that comes through the group a leaf stands for; the material darkens the leaf by it as you look toward the sun. `output.steps` holds the plain arrays. `dispose()` frees them all.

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

Limits:

- A forest repeats its models: two trees of one model are the same tree, turned and scaled.
- The models of a `ThreeForest` are fixed when it is made. A new age or species later is one more forest beside it.
- A forest costs more from the ground than from above: about three times as much with `{ finest: 0.07 }`, and more than five times with `{ finest: 0.2 }`.
- Shadows end where the light's shadow map ends, and from a high camera that edge shows as a line across the forest. Fit `sun.shadow.camera` to what the camera sees, or fade the shadow out there.
- Neither a step nor a forest moves in wind: a step is one mesh for every tree of its model, and its groups gather leaves of several limbs. Trees that must sway stand beside the forest as `buildThreeTree` groups.
- A step's fruit is drawn in the petals' colour. Near you a forest draws it in full.
- A forest shows its models in the season they were built in. For another season, build other models and plant the trees on those.
- A step should be within 10 % of the brightness of the tree it stands for, and some are not yet: the spruce reads up to 14 % darker and the pine up to 16 % darker against the sun, the oak from 280 m on up to 12 % brighter.
- A step has no bark ridges and no leaf veins. On the tree itself they have faded at that distance.
- A conifer drawn with `error`, or near you in a forest, has flat blades for needles. They are lit as the round needles they stand for.

## The leaf's outline

The leaf mesh is a plain carrier. Where the family lobes or serrates the margin, `output.foliage.mask` holds the outline as `{ edge, texels, uv }`: a square texture of white RGBA bytes, `edge` texels a side, whose alpha is the outline, and each leaf vertex's texture coordinates. It is made from the same description the Studio draws. It is `null` where the mesh already is the outline, as for a plain blade or a needle, and petals never need one. The first build of a leaf takes about 0.1 s longer for it. Build with `mask: false` if you do not need it. `buildThreeTree` applies it as a `map` with `alphaTest: 0.5`, so it adds no triangles and Three.js cuts the shadow with it too.

If you draw the raw arrays yourself, use the mask in this way:

```ts
import { BufferAttribute, DataTexture, LinearFilter, LinearMipmapLinearFilter } from "three";

const { mask } = output.foliage!;
if (mask) {
  geometry.setAttribute("uv", new BufferAttribute(mask.uv, 2)); // beside foliage.positions
  const outline = new DataTexture(mask.texels, mask.edge, mask.edge); // clamps to its edges
  outline.magFilter = LinearFilter;
  outline.minFilter = LinearMipmapLinearFilter;
  outline.generateMipmaps = outline.needsUpdate = true;
  material.map = outline; // or in your own shaders, the shadow's too:
  material.alphaTest = 0.5; // if (texture2D(outline, vUv).a < 0.5) discard;
}
```

Let the device make the mip levels. The alpha outside a narrow leaf is a little above zero so that the leaf keeps its area when it covers only a few pixels.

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

## Line of sight

`telperion/sight` tells a game how much of a target a tree hides, and takes Three.js vectors and quaternions as they are:

```ts
import { createSight, PlacedSight } from "telperion/sight";

const sight = createSight(output); // output built with { foliage: true, structure: true }, once a model
const placed = new PlacedSight(sight, tree.position, tree.quaternion, tree.scale); // once an instance, for a tree added to the scene itself
const seen = placed.visible(guard.position, player.position, 0.4); // 0 hidden, 1 in the open
```

It answers for the tree at rest: wind is not included, and a tree that is cut or built again needs a new sight object. For the trees of a `ThreeForest`, and any other stand, [docs/sight.md](../../docs/sight.md) shows how to ask them all at once with `SightForest`.

## Versions of Three.js

The tree is lit inside Three.js's own shaders, whose inner names change between releases. So the peer range names the versions it is tested on, 0.187 and 0.188, and leaves a later one out until the tree is known to draw there. Under an environment map the two versions draw one picture. Under a sky or a level light 0.188 looks a little glossier, since it mirrors those lights in every material, the ground beside the tree too. `WebGPURenderer` draws the tree in a browser without WebGPU as well, on WebGL 2.

## Packaging

This directory is the adapter's one source. The `telperion` package builds `three.ts` into `dist/three.js`, with the light in the crown beside it in `dist/three-light.js` and the bark in `dist/three-bark.js`, the marks of some barks in `dist/three-marks.js` and the stalks of flowers in `dist/three-stalk.js`, and exports it as `telperion/three`. `forest.ts` becomes `dist/forest.js`, exported as `telperion/forest`. Both have their declarations in `dist/three/`; `three` and `telperion` stay imports there, so no file carries Three.js or any of the core (each under its own ceiling in `scripts/artifact-budgets.json`). `three` 0.187 or 0.188 is an optional peer dependency of `telperion`: only a consumer who imports `telperion/three` or `telperion/forest` installs it. Inside this repository the same files are the private workspace package `@telperion/three`, which nothing publishes: the `@telperion` npm scope belongs to someone else, and the owner chose the subpath over a package of its own (13 Dec 2026).

## Colour

The colour rows are linear reflectances and go into Three.js's linear working colour space unconverted. A leaf's colour is its front colour turned about the grey axis by a hue offset between `hueRangeLow` and `hueRangeHigh` and scaled by one plus a brightness offset between `brightnessRangeLow` and `brightnessRangeHigh`, drawn from the placement's index by the same hash the reference renderer uses; flowers vary the same way from the bloom front colour. The wood's `color` attribute holds the bark colour turned toward the mature bark's and the shoot's by each vertex's `barkAges`. Leaves and flowers are double-sided, with roughness `1 − cuticleGloss`. Of the reference renderer's further shading these are not mapped: burls, the outline a deep bark gives a trunk against the sky, a silvered leaf back, each leaf's own bend, withered leaves, the grain of a fruit's stalk, the shadow a stalk casts, and the glow of Telperion and Laurelin.
