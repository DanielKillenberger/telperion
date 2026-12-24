# Moving from 0.5.0 to 1.0

For code that uses the `telperion` npm package. 1.0 is not released yet; until it is, this guide describes `master`. Every statement here was checked by running the published 0.5.0 and a package built from `master` side by side (24 Dec 2026).

**Nothing in your code has to change** if you take a preset by its id, build it and draw it with `telperion/three` under `WebGLRenderer`. Your trees will look different, and three.js must be 0.187 or 0.188 ([below](#threejs)). No export of 0.5.0 is gone; 1.0 adds `bakeMaps`.

| You | Read |
|---|---|
| placed trees by seed | [A seed grows a different tree](#a-seed-grows-a-different-tree) |
| stored a family, or write one by hand | [Saved families](#saved-families) |
| read `PRESETS` | [`PRESETS`](#presets) |
| use `telperion/three` | [three.js](#threejs) |
| draw the arrays with your own renderer | [Your own renderer](#your-own-renderer) |
| push branches with `setContacts` | [Pushes](#pushes) |
| call the MCP server | [MCP tools](#mcp-tools) |

## A seed grows a different tree

The growth laws changed, and most presets with them. The same preset, seed and age give another tree, also from a converted family. Look at each tree you placed by seed and choose again where needed. If one particular tree must stay, stay on 0.5.0. Inside 1.0 the same family and seed give the same tree.

Sizes moved too. At the preset's own age and seed, in metres of height: Oregon white oak 10.3 to 9.0, Norway spruce 12.5 to 15.0, Laurelin 22.8 to 29.7. Trees also have more wood triangles and take longer to grow; the [changelog](../CHANGELOG.md) has the numbers.

## Saved families

1.0 refuses a family that still has a parameter it retired, and names it. A 0.5.0 family always has some.

```ts
// before
const tree = engine.build(saved, { surface: true, foliage: true });
// 1.0: Error: Tree core: /radii/forkBalance is retired: ...

// after
const family = to100(saved);
const tree = engine.build(family, { surface: true, foliage: true });
```

`to100` removes the retired parameters, keeps the ones that still count, sets the flowering date and adds the new parameters:

```ts
import { ORDINARY, type Family } from "telperion/presets";

function to100(saved: any): Family {
  const { shellDepth, ...family } = structuredClone(saved);
  const { seed, bias, twigs } = family.skeleton;
  const { diameter, internodeLength, stationsPerInternode } = twigs.twig;
  family.skeleton = {
    seed,
    bias: { supernatural: bias.supernatural },
    twigs: { twig: { diameter, internodeLength, stationsPerInternode } },
  };
  family.radii = { trunkRadius: family.radii.trunkRadius };
  const { lobes, lobeDepth, twistRate, ...surface } = family.surface;
  family.surface = surface;

  // 0.5.0 drew the tree in full leaf with its flowers open. This keeps that day.
  const { bloom } = family, glow = family.supernatural.bloom, shift = bloom.seasonAdvance ?? 0;
  const opens = (lasts: number) => (1.5 - 0.5 * lasts - shift) % 1;
  bloom.displayPhase = 0.5;
  bloom.seasonAdvance = 0;
  bloom.opens = opens(bloom.lasts);
  if (glow?.opens !== undefined || glow?.lasts !== undefined) glow.opens = opens(glow.lasts ?? bloom.lasts);

  return fill(family, ORDINARY);
}

/** Adds the parameters that are new in 1.0. */
function fill(family: any, defaults: any) {
  for (const [key, value] of Object.entries(defaults)) {
    if (!(key in family)) family[key] = structuredClone(value);
    else if (value && typeof value === "object" && !Array.isArray(value)) fill(family[key], value);
  }
  return family;
}
```

Every 0.5.0 preset converted this way grows in 1.0 and draws through `telperion/three`. The engine alone accepts a family without the new parameters; `telperion/three` does not, so keep `fill`.

**The flowering date.** In 0.5.0 a tree always stood in full leaf with its flowers open. In 1.0 leaves and flowers share one calendar, and `/bloom/displayPhase` is the day you see. Without the date lines above, a 0.5.0 Telperion or Laurelin grows no flower at all.

| Gone in 1.0 | Now |
|---|---|
| `/skeleton/*` except `seed`, `bias/supernatural` and `twigs/twig/diameter`, `internodeLength` and `stationsPerInternode` | Nothing read them. `/traits/form` shapes the crown. |
| `/radii/*` except `trunkRadius` | Nothing read them. `/traits/wood` sizes the wood. |
| `/shellDepth` | Nothing read it. |
| `/surface/lobes`, `/surface/lobeDepth` | `/surface/cambialFluting`, 0 to 1. The ridges follow the tree's own roots and branches. Start near 0.3 and judge by eye. |
| `/surface/twistRate` | `/surface/spiralGrain`, -1 to 1. A value of 1 is two full turns over the tree's height. |

The lines for `lobes`, `lobeDepth` and `twistRate` are not converted for you: a trunk that had them comes out round and straight until you set the new parameters.

Four parameters accept more than before, and nothing accepts less: `/element/tipSharpness` from 0.02 (was 0.2), `/traits/form/heightScale` from 0.25 m (was 2), and `/bloom/florets` and `/supernatural/bloom/florets` without an upper end (was 64). The default of `/bloom/opens` is 0.45 (was 0.3).

## `PRESETS`

`PRESETS` no longer starts with Ordinary, the engine's neutral tree, and has new species in it. Find a preset by its id, not by its place.

```ts
// before
const neutral = PRESETS[0];          // Ordinary
const oak = PRESETS[1];

// after
const neutral = presetById("ordinary"); // or ORDINARY
const oak = presetById("oregon-white-oak");
```

## three.js

**Install three.js 0.188 or 0.187.** These are the versions `telperion/three` is tested on, and npm refuses a later one; 0.5.0 let every later one in. With 0.188 a `LightProbe` no longer lights anything in your scene: that is three.js's own change, so light the scene with an ambient light, a sky light or an environment map instead.

```sh
npm install telperion three@0.188
```

**Pass `three/tsl` under `WebGPURenderer`.** Without it, a tree whose flowers can become fruit, such as the Yoshino cherry, throws when it is drawn. Other trees are lit plainly.

```ts
// before
const group = buildThreeTree(tree, family);

// after
import * as tsl from "three/tsl";
const group = buildThreeTree(tree, family, { tsl });
```

**The wood's colour is in its vertices.** `material.color` of the wood was the bark's colour. It is now white, and what you set there multiplies the bark's own colours. To give a tree another bark, change the family before you build the group:

```ts
// before
group.children[0].material.color.set("#6b5a48");

// after
for (const part of ["bark", "mature", "shoot"]) // the wood, its old bark, its young shoots
  Object.assign(family.material, { [part + "Red"]: 0.15, [part + "Green"]: 0.10, [part + "Blue"]: 0.065 }); // linear, 0 to 1
const group = buildThreeTree(tree, family);
```

On most of the wood the old bark and the young shoots decide the colour, so changing `bark*` alone may show little.

**Patterns come a moment later.** The tree stands in plain colours for about two seconds while a worker draws its bark and leaf patterns. To show it only when it is complete, or to do without patterns:

```ts
await group.ready;                                          // then add it to the scene
const plain = buildThreeTree(tree, family, { maps: false }); // no patterns, no worker
const as050 = buildThreeTree(tree, family, { crownLight: false }); // three.js's own light, as in 0.5.0
```

**Files.** A bundler finds everything by itself. If you copy files by hand, copy all of `dist`: `telperion/three` now also loads `three-light.js`, `three-bark.js`, `three-marks.js`, `three-stalk.js` and the worker `bake.js`.

## Your own renderer

You draw `tree.foliage` or `tree.organ` with your own material.

**Cut the leaf with its mask.** In 0.5.0 the lobes of an oak leaf were cut into the mesh. Now the mesh is the uncut blade, and without the mask an oak leaf is a smooth oval.

```ts
// before
geometry.setAttribute("position", new BufferAttribute(tree.foliage.positions, 3));
geometry.setIndex(new BufferAttribute(tree.foliage.indices, 1));

// after: the same two lines, and
const { mask } = tree.foliage; // null where the mesh is the outline, as for needles
if (mask) {
  geometry.setAttribute("uv", new BufferAttribute(mask.uv, 2));
  const outline = new DataTexture(mask.texels, mask.edge, mask.edge);
  outline.magFilter = LinearFilter;
  outline.minFilter = LinearMipmapLinearFilter;
  outline.generateMipmaps = outline.needsUpdate = true;
  material.map = outline;
  material.alphaTest = 0.5; // in the shadow's material too
}
```

The mask takes about 0.1 s the first time a leaf is built. If you draw no leaves, build with `mask: false`. To compute the outline in your own shader instead, use `tree.foliage.coords` (two numbers a vertex, along the blade and across it) and `tree.foliage.anatomy.outline` (`[widestAt, baseFullness, tipSharpness, lobeCount, lobeDepth, palmate, serrationDepth, serrationCount]`).

**Open the flowers by their stage.** Where flowers open and become fruit (the Yoshino cherry among the presets), `tree.organ.development` holds one number for each flower. Its bytes, from low to high and divided by 255, are the size of the petals, the size of the fruit, the ripeness and the growth of the stalk. Without it, a tree draws every petal and fruit at full size in every season.

```ts
// before
const at = place(flower, vertex); // your own transform, from leafTransform

// after
const stage = tree.organ.development?.[flower];
const isFruit = tree.organ.coords[2 * v] === 2; // v is the vertex's index
const size = stage === undefined ? 1 : ((stage >>> (isFruit ? 8 : 0)) & 255) / 255;
const at = place(flower, vertex.map(x => x * size));
```

`tree.organ.stalks` has what a shader needs to draw the stalks, which the mesh leaves out as it did in 0.5.0.

**New beside the old.** These are additions, and code that ignores them works on: `skyVisibility` on wood chunks, leaves and flowers; `barkAges` and `barkChart` on wood chunks; `tree.structure.roots`; `tree.maps`. 0.5.0 refuses an output it does not know, so pass `mask` only to 1.0.

## Pushes

A `push` in `setContacts` is now a force, 400 newtons a unit, and a bough resists it by its length, thickness and wood. The same push moves the tip of a bough a little under half as far as in 0.5.0, and a thick one less than a thin one. Raise it and judge by eye. Doubling it does not double the movement: on a silver birch a push of 1 moved a bough's tip 12 cm, 2 moved it 16 and 4 moved it 20.

```ts
// before
motion.setContacts([{ centre: [1.2, 3, 0], radius: 0.4, push: [0, -1, 0] }]);

// after
motion.setContacts([{ centre: [1.2, 3, 0], radius: 0.4, push: [0, -3, 0] }]);
```

If you read poses yourself: the last of a limb's 20 numbers was unused and now holds the height below which an aerial root stays planted. `deformPoint` reads it for you.

## The field

`telperion/field` and `telperion/field/voxelize` take and return what they did. `answer.flowers` counts the flowers of the day the tree is shown, fruit included, where it counted those of the middle of the flowering time. A family without a converted date may therefore count none.

## MCP tools

| 0.5.0 | 1.0 |
|---|---|
| `get_dials` | `get_parameters`. To find a parameter, call `search_parameters` with a few words. |
| `draft_engine_gap_issue`, and the prompt `report-engine-gap` | `file_engine_gap`. It needs tries from `try_parameters` first, shows you the text and files the issue when you agree. |

## The Unreal plugin

The plugin is new; 0.5.0 had none. If you built it from this repository before 23 December 2026, `bark_moss_strength` in `TelperionProceduralPbrInfo` has a new meaning. It is now `/material/barkMoss`: 0 is no moss, 0.5 a light green foot and the default, 1 a thick cover. Read `/material/orientationStrength` and `/material/lichenStrength`, whose larger one it was, from `telperion_mesh_material_params_v2`.
