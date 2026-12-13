# @telperion/three

A grown Telperion tree as a Three.js `Group`, built from `telperion`'s public output alone: one mesh per wood chunk on a bark `MeshStandardMaterial`, and one `InstancedMesh` each for the leaves and, where the tree flowers, the flowers. Colours, roughness and the per-leaf hue and brightness variation come from the family's material rows; nothing is species-specific. Only standard materials and instancing are used, so the group draws under `WebGLRenderer` and `WebGPURenderer` (`three/webgpu`) alike. `three` is a peer dependency (0.187 or later).

```ts
import { TreeEngine, presetById } from "telperion";
import { buildThreeTree } from "@telperion/three";

const engine = await TreeEngine.create();
const family = presetById("silver-birch");
const tree = buildThreeTree(engine.build(family, { surface: true, foliage: true }), family);
engine.dispose(); // the output's arrays are owned copies
scene.add(tree); // any THREE.Scene, drawn by WebGLRenderer or WebGPURenderer
// later: scene.remove(tree); tree.dispose();
```

`buildThreeTree(output, family)` takes the output and the family it was built from. It throws, naming the fault, on an output with neither `surface` nor `foliage`, a malformed chunk or element buffer, placements without a reference box, or a material row that is not a finite number. `tree.dispose()` frees every geometry, material and instance buffer it allocated and empties the group; calling it again does nothing.

The colour rows are linear reflectances and go into Three.js's linear working colour space unconverted. A leaf's colour is its front colour turned about the grey axis by a hue offset between `hueRangeLow` and `hueRangeHigh` and scaled by one plus a brightness offset between `brightnessRangeLow` and `brightnessRangeHigh`, drawn from the placement's index by the same hash the reference renderer uses; flowers vary the same way from the bloom front colour. Leaves and flowers are double-sided, with roughness `1 − cuticleGloss`. The reference renderer's further shading (bark relief and plates, lichen, veins, backlit transmission, withered leaves, crown shade) is not mapped.
