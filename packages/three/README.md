# telperion/three

A grown Telperion tree as a Three.js `Group`, built from `telperion`'s public output alone: one mesh per wood chunk on a bark `MeshStandardMaterial`, and one `InstancedMesh` each for the leaves and, where the tree flowers, the flowers. Colours, roughness, each leaf's own hue and brightness, and the way the crown shades and lights itself ([below](#light-in-the-crown)) come from the family's material rows; nothing is species-specific. A lobed or toothed leaf is cut to its outline, in the picture and in its shadow ([below](#the-leafs-outline)). Every material is a `MeshStandardMaterial`, lit by your scene's own lights, shadows, environment, fog and tone mapping, under `WebGLRenderer` and `WebGPURenderer` (`three/webgpu`) alike. `three` is a peer dependency (0.187 or later).

Developing flowers use per-instance attributes for petal scale, skin scale and ripeness, with separate cuticle roughness. The same mesh carries the developed shape into shadow passes. WebGL needs no extra setup. `WebGPURenderer` needs the `three/tsl` module, for the light in the crown as well as for fruit, so pass it as an option. Without it a tree with developing fruit raises an error at draw time, and any other tree is lit as Three.js lights a plain material.

```ts
import * as tsl from "three/tsl";
const tree = buildThreeTree(output, family, { tsl });
```

```ts
import { TreeEngine, presetById } from "telperion";
import { buildThreeTree } from "telperion/three";

const engine = await TreeEngine.create();
const family = presetById("silver-birch");
const tree = buildThreeTree(engine.build(family, { surface: true, foliage: true }), family);
engine.dispose(); // the output's arrays are owned copies
scene.add(tree); // any THREE.Scene, drawn by WebGLRenderer or WebGPURenderer
// later: scene.remove(tree); tree.dispose();
```

`buildThreeTree(output, family)` takes the output and the family it was built from. It throws, naming the fault, on an output with neither `surface` nor `foliage`, a malformed chunk or element buffer, placements without a reference box, or a material row that is not a finite number. `tree.dispose()` frees every geometry, material and instance buffer it allocated and empties the group; calling it again does nothing.

## Light in the crown

A plain material lights every leaf as if it stood alone. These materials add what the reference renderer adds, with its own maths:

- the wood's colour by its age, from young shoot to old bark;
- the share of the sky the crown hides from each piece of wood, leaf and flower;
- the light that shines through a leaf or a petal, the paler back of a leaf, and the light its neighbours and the ground send into the shade;
- the coloured eye at the base of a petal.

They read your lights: ambient and hemisphere lights, light probes and an environment map are the sky, and directional lights are the sun. Point and spot lights shine through a leaf too. One limit under `WebGPURenderer`: where more than one light casts a shadow, a leaf turned from a light may shade itself a little, as it does in plain Three.js. The shader code for both renderers is written from one source, the reference renderer's WGSL, into `light.generated.ts`.

`crownLight: false` leaves the materials as Three.js lights them. Leaves and flowers then show their front colour on both sides, each varied as before, and petals have no coloured eye.

A material of your own receives this from each geometry, with the light on or off:

| Attribute | On | Holds |
|---|---|---|
| `color` | wood, each vertex | the bark's colour at its age, three normalised 16-bit numbers |
| `instanceColor` | leaves and flowers, each placement | the front colour, varied. On flowers that develop into fruit it is the geometry's `aPetal` |
| `aShade` | wood, each vertex; leaves and flowers, each placement | four normalised bytes: the share of the sky the crown hides; what it is (wood 0, flower 0.5, leaf 1); and the two random numbers behind its hue and brightness |
| `aAlong` | flowers, each vertex | how far along the petal the vertex stands, from 0 at the base to 1 at the tip; 2 on a fruit's skin |

If you merge the meshes into one, give every vertex a `color` (the wood's own, or the placement's `instanceColor`), its placement's `aShade`, and its `aAlong` (0 on wood and leaves).

You can also give any mesh a material of your own. A tree looks a little greyer under Three.js's `AgXToneMapping` than in the Studio, whose AgX keeps more colour. That comes from the tone mapping, not from the material.

## Many trees

`buildThreeTree` draws every needle at every distance: a 40-year-old spruce is 170 million triangles. A game with many trees draws the far ones coarser. Build with `steps: true`, and `buildThreeSteps` gives the whole tree as plain meshes from coarse to fine, for you to instance:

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
  const pixels = height / (2 * Math.tan(MathUtils.degToRad(camera.fov / 2))); // what a metre spans, one metre away
  for (const { matrix, distance } of trees) {
    const k = steps.findIndex(step => step.error * pixels / distance <= 6);
    for (const mesh of drawn[k < 0 ? steps.length - 1 : k]) mesh.setMatrixAt(mesh.count++, matrix);
  }
  for (const mesh of drawn.flat()) mesh.instanceMatrix.needsUpdate = true;
}
```

A step gathers leaves, flowers and thin twigs into groups of `error` metres. Each group is drawn as one larger leaf and one twig, in the group's place and turned as it is. Every group is made from this tree's own shoots, and none is a picture. Draw a step where a group spans at most 6 pixels, as above; multiply `error` by the tree's scale if you scale it. A smaller number looks finer and costs more. Where even the finest step is too coarse, draw `buildThreeTree`'s group. `buildThreeTree(output, family, { error: 0.01 })` draws each leaf, shoot and flower at the coarsest of its own levels that strays at most 0.01 m from the finest, so a spruce's shoot is 6 triangles there and not 2,336. `output.foliage.levels` holds those levels.

At that distance a step keeps the tree's height to 1.5 % or two pixels, its outline to 2.5 % or two pixels, and the area it covers to 5 %, with leaves or bare.

`steps: { finest: 0.8 }` stops at groups of 0.8 m, for a game that never comes close; the default is 0.2 m. The geometries carry the attributes of the table above, on every vertex, and `output.steps` holds the plain arrays. `dispose()` frees them all.

Limits:

- A step does not move in wind, and its fruit is drawn in the petals' colour.
- A conifer drawn with `error` has flat blades for needles, and Three.js lights them as flat. Up close they look coarser than the real needles, and up to a quarter too bright or too dark. The Studio shades them round; that comes to this package before 1.0. Leave `error` out where the camera stands close.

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
const tree = buildThreeTree(engine.build(family, { surface: true, foliage: true, motion: true }), family);
tree.setWind(0.6, 45, 0.35); // strength 0..1, direction in degrees, gust 0..1
tree.setContacts([{ centre: [1.2, 3, 0], radius: 0.4, push: [0, -1, 0] }]); // in the tree's own space
renderer.setAnimationLoop(ms => {
  tree.updateMotion(ms / 1000); // true while a limb is off rest
  marker.position.fromArray(tree.deformPoint(7, tipOfLimb7)); // an anchor on a branch, also in the tree's space
  renderer.render(scene, camera);
});
```

Keep the engine alive while the tree moves: the solver runs in it, and one engine moves the one tree it built last. Each mesh carries an `aLimbId` attribute (per vertex on the wood, per instance on the leaves and flowers), and the limbs' poses live in one float `DataTexture`, five texels a limb, that `updateMotion` uploads only while a limb is off rest. The materials stay `MeshStandardMaterial`; `onBeforeCompile` writes the reference renderer's cantilever into their vertex shader, moving each wood vertex and its normal, and each leaf and floret whole about its seat. Each mesh also carries a bent `customDepthMaterial` and `customDistanceMaterial`, so a tree with `castShadow` set casts the shadow of the pose it is drawn in. At rest the shader takes the still tree's path, and `tree.dispose()` frees the pose texture with the rest.

`tree.applyPoses(poses)` draws poses a consumer computed itself, for instance from a worker stepping `TreeMotion`. Every method throws on a tree built without `motion`.

What it does not do, by measurement or by design:

- It moves under `WebGLRenderer` only. `WebGPURenderer` does not call `onBeforeCompile`, so the tree draws there at rest (read from three 0.187's source; not run).
- A leaf moves with its limb and does not flutter on its own hinge, as the reference renderer's leaves do.
- A moving mesh is never frustum-culled, because a bend carries it out of its rest bounds.

## Packaging

This directory is the adapter's one source. The `telperion` package builds `three.ts` into `dist/three.js`, with the light in the crown beside it in `dist/three-light.js`, and exports it as `telperion/three`, with its declarations in `dist/three/`; `three` and `telperion` stay imports there, so neither file carries Three.js or any of the core (each under its own ceiling in `scripts/artifact-budgets.json`). `three` 0.187 or later is an optional peer dependency of `telperion`: only a consumer who imports `telperion/three` installs it. Inside this repository the same files are the private workspace package `@telperion/three`, which nothing publishes: the `@telperion` npm scope belongs to someone else, and the owner chose the subpath over a package of its own (13 Dec 2026).

## Colour

The colour rows are linear reflectances and go into Three.js's linear working colour space unconverted. A leaf's colour is its front colour turned about the grey axis by a hue offset between `hueRangeLow` and `hueRangeHigh` and scaled by one plus a brightness offset between `brightnessRangeLow` and `brightnessRangeHigh`, drawn from the placement's index by the same hash the reference renderer uses; flowers vary the same way from the bloom front colour. The wood's `color` attribute holds the bark colour turned toward the mature bark's and the shoot's by each vertex's `barkAges`. Leaves and flowers are double-sided, with roughness `1 − cuticleGloss`. The reference renderer's further shading (bark relief, plates, peeling and pores, lichen, a leaf's veins and mottle, withered leaves, the stalks of flowers) is not mapped.
