# Moving from 0.5.0 to 1.0

For code that uses the `telperion` npm package. 1.0 is not released yet. Until it is, this guide describes `master`.

## Saved families

1.0 refuses a family that still carries a parameter it retired, and names it: `/radii/forkBalance is retired: ...`. A 0.5.0 family always carries some. This function removes them, keeps the ones that still count, and adds the new ones:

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
  const { divergence, ...canopy } = family.canopy;
  family.canopy = canopy;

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

Every 0.5.0 preset converted this way grows in 1.0 and draws through `telperion/three`.

Convert the flowering date too, as above. In 0.5.0 a tree always stood in full leaf with its flowers open. In 1.0 leaves and flowers share one calendar, and `/bloom/displayPhase` is the day you see, so an unconverted Telperion shows no flowers, and other families may lose theirs too.

| Gone in 1.0 | Now |
|---|---|
| `/skeleton/*` except `seed`, `bias/supernatural` and `twigs/twig/diameter`, `internodeLength` and `stationsPerInternode` | Nothing read them. `/traits/form` shapes the crown. |
| `/radii/*` except `trunkRadius` | Nothing read them. `/traits/wood` sizes the wood. |
| `/shellDepth` | Nothing read it. |
| `/canopy/divergence` | No grown tree read it. `/traits/form/phyllotaxisRad`, in radians, turns each leaf from the one before. |
| `/surface/lobes`, `/surface/lobeDepth` | `/surface/cambialFluting`, 0 to 1. The ridges follow the tree's own roots and branches. Start near 0.3 and judge by eye. |
| `/surface/twistRate` | `/surface/spiralGrain`, -1 to 1. A value of 1 is two full turns over the tree's height. |

## The Unreal plugin's C interface

`bark_moss_strength` in `TelperionProceduralPbrInfo` has a new meaning. It was the larger of `/material/orientationStrength` and `/material/lichenStrength`, and 0 where a family set neither. It is now `/material/barkMoss`: 0 is no moss, 0.5 a light green foot and the default, 1 a thick cover. A host that draws moss from it shows some on trees that had 0 before. Read the other two strengths from `telperion_mesh_material_params_v2`.

## Trees at the same seed

A seed grows a different tree than in 0.5.0, also for a converted family, because the growth laws changed. Look at each specimen you placed by seed and choose again where needed. Stay on 0.5.0 where a particular tree must not change.

## Ordinary

`PRESETS` lists the 11 species and no longer starts with Ordinary. Use the `ORDINARY` export or `presetById("ordinary")`. Find a preset by its id, not by its position in `PRESETS`.

## Leaf outlines

In 0.5.0 the lobes of an oak leaf were cut into the leaf mesh. In 1.0 the mesh is the uncut blade, with fewer triangles, and a mask cuts the outline.

- **You use `telperion/three` or a GLB export:** change nothing. Both carry the mask, and `telperion/three` cuts the shadow with it too. Beech and birch leaves now show teeth.
- **You draw `tree.foliage.positions` with your own material:** apply `tree.foliage.mask`, or an oak leaf is a smooth oval. The mask is `{ edge, texels, uv }`: a square RGBA texture whose alpha is the outline, and the texture coordinates of each leaf vertex. Drop every fragment whose alpha is below 0.5, in the shadow too. [`packages/three/README.md`](../packages/three/README.md#the-leafs-outline) has the code. The mask is `null` where the mesh already is the outline, as for needles and plain blades.
- **You draw no leaves:** build with `mask: false`. The mask takes about 0.1 s the first time a leaf is built.

To compute the outline in your own shader instead, use:

- `tree.foliage.coords`: two numbers for each leaf vertex, the position along the blade and the signed position across it.
- `tree.foliage.anatomy.outline`: `[widestAt, baseFullness, tipSharpness, lobeCount, lobeDepth, palmate, serrationDepth, serrationCount]`.

The reference renderer's version is in [`crates/telperion-materials/src/shaders`](../crates/telperion-materials/src/shaders).
