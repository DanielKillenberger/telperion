# Moving from 0.5.0 to 0.6.0

For code that uses the `telperion` npm package.

## Saved families

0.6.0 refuses a family that still carries a parameter it retired, and names it: `/radii/forkBalance is retired: ...`. A 0.5.0 family always carries some. Delete them:

```ts
import type { Family } from "telperion/presets";

function to060(saved: any): Family {
  const { radii, shellDepth, ...family } = structuredClone(saved);
  const { seed, bias } = family.skeleton;
  family.skeleton = { seed, bias: { supernatural: bias.supernatural } };
  const { lobes, lobeDepth, twistRate, ...surface } = family.surface;
  family.surface = surface;
  return family;
}
```

Every 0.5.0 preset converted this way grows in 0.6.0. The new parameters may be left out.

| Gone in 0.6.0 | Now |
|---|---|
| `/skeleton/*` except `seed` and `bias/supernatural` | Nothing read them. `/traits/form` shapes the crown. |
| `/radii/*` | Nothing read them. `/traits/wood` sizes the wood. |
| `/shellDepth` | Nothing read it. |
| `/surface/lobes`, `/surface/lobeDepth` | `/surface/cambialFluting`, 0 to 1. The ridges follow the tree's own roots and branches. Start near 0.3 and judge by eye. |
| `/surface/twistRate` | `/surface/spiralGrain`, -1 to 1. A value of 1 is two full turns over the tree's height. |

## Trees at the same seed

A seed grows a different tree than in 0.5.0, also for a converted family, because the growth laws changed. Look at each specimen you placed by seed and choose again where needed. Stay on 0.5.0 where a particular tree must not change.

## Ordinary

`PRESETS` lists the 11 species and no longer starts with Ordinary. Use the `ORDINARY` export or `presetById("ordinary")`. Find a preset by its id, not by its position in `PRESETS`.

## Leaf outlines

In 0.5.0 the lobes of an oak leaf were cut into the leaf mesh. In 0.6.0 the mesh is the uncut blade, with fewer triangles, and a material cuts the outline. `telperion/three` has no such material yet, so an oak drawn with it has smooth oval leaves.

To cut the outline in your own shader, use:

- `tree.foliage.coords`: two numbers for each leaf vertex, the position along the blade and the signed position across it.
- `tree.foliage.anatomy.outline`: `[widestAt, baseFullness, tipSharpness, lobeCount, lobeDepth, palmate, serrationDepth, serrationCount]`.

The reference renderer's version is in [`crates/telperion-materials/src/shaders`](../crates/telperion-materials/src/shaders).
