# Result

All on the RTX 3080, 24 December 2026, over master `1e9df9fdc`.

A step is a cheaper level of a shoot: fewer, broader flat blades instead of needles. The test compares each step with the finest level. The numbers are how far the worst colour channel is off, as a share of the finest level's brightest channel. The limit is 0.08 under one sun.

## The cause

The light rule of #342 is not at fault, and no term of it was put back. The Scots pine's last step, with the sun ahead:

| Drawn | Finest level, green | Step is brighter by | Share |
|---|---|---|---|
| Without #342's cut | 0.0388 | 0.0028 | 0.072 |
| With it (master) | 0.0338 | 0.0031 | 0.090 |
| Master, no sun at all | 0.0211 | -0.0001 | -0.003 |

- #342 darkens the step and the needles by the same light. The step was too bright before; the same error is now a larger share of a darker leaf.
- With the sun off the two agree. So the error is in which way the blade's surface faces the sun, not in the shade, the bounce or the sky.
- Shadows and the shading between near surfaces are not it either: both levels read the same share of sun from the shadow map.

**The fault is the shape a blade was shaded as.** Every blade, of every plant, was shaded as four fifths of a round needle turned to the eye. A spruce's needle is round. A pine's is an open trough, and most of them face the viewer more squarely than a round one would. Its blades therefore caught too much of a sun behind them.

## The fix

A blade now faces as its own needle does. Its edges turn out as far as that plant's needles, scales or leaflets are round, which the code already worked out for every mesh and the shader then ignored. A blade that stands for several needles turns farther, because needles side by side do not all face one way.

How much farther is one number: 0.24 radians each time it stands for 2.7 times as many. It was fitted on the processor, by drawing single shoots from 6 to 50 sides, to ten steps of four plants (Scots pine, #350's pine, scales, a compound leaf). The spruce was not part of the fit.

## The steps, before and after

The worst channel under the worst of three suns, over all steps of the plant.

| Plant | Before | After |
|---|---|---|
| Scots pine | 0.090 | 0.069 |
| Norway spruce | 0.044 | 0.041 |
| Flat spray of scales | 0.103 | 0.037 |
| Compound leaf | 0.038 | 0.014 |
| Cherry flower | 0.076 | 0.076 |
| Tube flower | 0.011 | 0.011 |

The pine's step in question went from 0.090 to 0.065. Its step of 64 blades went from 0.066 to 0.069. The scales had a limit of their own, 0.11; they no longer need it, and it is gone.

**The step of 128 triangles left out of #350** comes under the limit: 0.119 before, 0.078 after, and 0.032 over the three suns together. That was measured on #350's code with that step let back in. It passes by little. #350 is unchanged.

## Pictures

`before-after.jpg`: a Scots pine and a Norway spruce of 30 years at 8 m with the sun ahead, at native pixels, as the finest level, before and after; and a European beech. They were also looked at with the sun behind the eye, at 24 m, and four times enlarged. The change is not visible at native size. The mean of the whole picture moves by at most 0.7 of 255. The beech is the same to the byte at both distances and under both suns: its leaves have no such steps.

## Unreal and three.js

- **three.js: nothing to regenerate.** `light.generated.ts` is unchanged, and its generator's test passes. A three.js tree that draws these steps must take the blades' own normals from the mesh and not round them again.
- **Unreal: still draws the old rounding.** The mesh's normals carry the new shape as soon as the plugin's library is rebuilt, but the leaf material overrides them. Its worker takes the `leaf_is_flat` block with `leaf_round_normal` out of `TelperionDefaultMaterials.cpp` and cooks the materials again (`scripts/ue-visual-qa.sh --recook-defaults`). Until then `leaf_round_normal` must stay in the shared shader file, because the cooked materials call it. Nothing was run in Unreal here.

## Gate

To follow.
