# telperion/three

A grown Telperion tree as a Three.js `Group`, built from `telperion`'s public output alone: one mesh per wood chunk on a bark `MeshStandardMaterial`, and one `InstancedMesh` each for the leaves and, where the tree flowers, the flowers. Colours, roughness and the per-leaf hue and brightness variation come from the family's material rows; nothing is species-specific. A lobed or toothed leaf is cut to its outline, in the picture and in its shadow ([below](#the-leafs-outline)). Only standard materials and instancing are used, so the group draws under `WebGLRenderer` and `WebGPURenderer` (`three/webgpu`) alike. `three` is a peer dependency (0.187 or later).

Developing flowers use per-instance attributes for petal scale, skin scale and ripeness, with separate cuticle roughness. The same mesh carries the developed shape into shadow passes. WebGL needs no extra setup. To draw developing fruit with WebGPURenderer, pass the shader helpers as the optional third argument. A missing module raises an error at draw time.

```ts
import * as tsl from "three/tsl";
const tree = buildThreeTree(output, family, tsl);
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

## Line of sight

`telperion/sight` tells a game how much of a target a tree hides, and takes Three.js vectors and quaternions as they are:

```ts
import { createSight, PlacedSight } from "telperion/sight";

const sight = createSight(output); // output built with { foliage: true, structure: true }, once a model; or your own leaves
const placed = new PlacedSight(sight, tree.position, tree.quaternion, tree.scale); // once an instance, for a tree added to the scene itself
const seen = placed.visible(guard.position, player.position, 0.4); // 0 hidden, 1 in the open
```

It answers for the tree at rest: wind is not included, and a tree that is cut or built again needs a new sight object. [docs/sight.md](../../docs/sight.md) shows our branching structure with an `InstancedMesh` of your own leaves, and `SightForest` for a whole stand.

## Packaging

This directory is the adapter's one source. The `telperion` package builds `three.ts` into `dist/three.js` and exports it as `telperion/three`, with its declarations in `dist/three/`; `three` and `telperion` stay imports there, so the entry carries no Three.js and none of the core (under its own ceiling in `scripts/artifact-budgets.json`). `three` 0.187 or later is an optional peer dependency of `telperion`: only a consumer who imports `telperion/three` installs it. Inside this repository the same files are the private workspace package `@telperion/three`, which nothing publishes: the `@telperion` npm scope belongs to someone else, and the owner chose the subpath over a package of its own (13 Dec 2026).

## Colour

The colour rows are linear reflectances and go into Three.js's linear working colour space unconverted. A leaf's colour is its front colour turned about the grey axis by a hue offset between `hueRangeLow` and `hueRangeHigh` and scaled by one plus a brightness offset between `brightnessRangeLow` and `brightnessRangeHigh`, drawn from the placement's index by the same hash the reference renderer uses; flowers vary the same way from the bloom front colour. Leaves and flowers are double-sided, with roughness `1 − cuticleGloss`. The reference renderer's further shading (bark relief and plates, lichen, veins, backlit transmission, withered leaves, crown shade) is not mapped.
