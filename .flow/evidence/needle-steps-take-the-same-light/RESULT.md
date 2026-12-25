# Result

All on the RTX 3080, 24 December 2026, on top of #350.

A step is a cheaper level of a shoot: fewer, broader flat blades instead of needles. `element_steps` compares each step with the finest level. The numbers are how far the worst colour channel is off, as a share of the finest level's brightest channel. The limit is 0.08 under one sun.

## The cause

`element_steps` passed before #342 and failed after it, though #342 is not at fault. It darkened the step and the needles by the same light. The step was too bright before; the same error is now a larger share of a darker leaf (0.0028 of 0.0388 before, 0.0031 of 0.0338 after, in green).

**Distant crowns (#357) had already brought the pine under the limit.** On master the step reads 0.090. On #350, which stands on #357, it reads 0.076, because the widened steps catch the light a little differently. So the test is green below this change. What is mended here is why it was so near.

With the sun off, the two levels agree within 0.003. So the error is in which way a surface faces the sun. Two things were wrong with that.

1. **A thin needle was lit beside itself.** Its normal was read at the pixel's centre. Where a needle covers only the edge of a pixel, that point lies outside the needle, and the normal points past its rim. The finest pine shoot came out 13 % too dark with the sun behind the eye and 21 % too bright with it ahead, against the same shoot drawn four times larger.
2. **Every blade was shaded as four fifths of a round needle,** whatever the plant. A spruce's needle is round. A pine's is an open trough.

## The fix

1. The normal is read inside the needle (`centroid`), in the single tree's shader and the forest's. The finest shoot now agrees with its enlarged drawing within 2 % (pine) and 4 % (spruce).
2. A blade's edges turn out as far as its own plant's needles, scales or leaflets are round. The code already worked that out for every mesh, and the shader overrode it. The override is gone.

No number is fitted. An earlier version of this branch had one; it made up for the first cause without naming it.

## The steps, before and after

The worst channel under the worst of three suns, over all steps of the plant.

| Plant | Master | #350 | This change |
|---|---|---|---|
| Scots pine | 0.090 | 0.076 | 0.064 |
| Norway spruce | 0.044 | 0.044 | 0.040 |
| Flat spray of scales | 0.103 | 0.100 | 0.047 |
| Compound leaf | 0.038 | 0.043 | 0.016 |
| Cherry flower | 0.076 | 0.075 | 0.079 |
| Tube flower | 0.011 | 0.011 | 0.015 |

The cherry flower came 0.004 nearer the limit. It passes by 0.001 and was not tuned. The scales had a limit of their own, 0.11; they no longer need it, and it is gone.

### One step of the pine is gone

With both causes mended, the pine's step of 832 triangles, just under its finest of 3,416, was at 0.081. The next step the same rule makes has 2,520 triangles and is at 0.084. Between them the rule makes none. So the step is left out, by two rules that name no plant:

- A step is not made when more than a tenth of its blades would fall on needles that already have one.
- A step with more than two thirds of the finest level's triangles is not kept, as is already so between any two steps.

The pine's steps are now 6, 64, 256, 512 and 3,416 triangles. The other eleven shipped trees keep theirs.

What that costs, for one pine of 30 years 4 m from the eye at 1920 by 1080, two runs each:

| Steps | Needle triangles | A frame |
|---|---|---|
| With the step of 832 | 3.77 million | 6.84 and 6.99 ms |
| Without it (this change) | 6.95 million | 7.93 and 8.08 ms |

That is 1.1 ms or 16 % more, and only for shoots 3.0 to 4.8 m away. The step of 2,520 was measured in a run of its own: 5.82 million, 7.05 and 7.07 ms, against 6.52 and 6.54 with the step of 832.

### The step of 128 triangles left out of #350

It comes under the limit: 0.119 before, 0.058 after, 0.039 over the three suns together. It stays out, since it is hardly nearer the needles than the step below it.

## A whole tree at a distance: not cured

A Norway spruce of 40 years against the same tree drawn with all its needles. The number is the light of the needles summed over the picture. "Enlarged" is as the forest draws it, with leaves widened to keep their cover.

| Distance | Enlarged, before | after | True size, before | after |
|---|---|---|---|---|
| 25 m | +9.3 % | +11.4 % | +7.4 % | +9.0 % |
| 50 m | -12.3 % | -10.1 % | -9.1 % | -6.8 % |
| 94 m | -7.1 % | -5.6 % | -5.7 % | -3.7 % |
| Eight trees, 50 to 100 m | -10.9 % | -7.9 % | -9.9 % | -6.5 % |

The tree as drawn did not change. The full needles it is compared with became 1 to 3 % darker, because they had been lit wrongly. At 25 m the two are now a little farther apart. The error at a distance is a fault of its own, with a spec to follow.

**Where it comes from, read from the code.** From about 29 m a spruce shoot is three crossed strips, six triangles. Each strip has the plain normal of its own face, the same all over it (`foliage::normals`), and gets no turned edges, because `turns` only gives them to a blade with one base point. So three directions stand for hundreds of needles that face every way. The `Spread` of #354 (`crates/telperion-core/src/pipeline/steps/spread.rs`) is not the missing quantity: it holds the amount, middle and covariance of where matter lies, not of which way surfaces face. The same sums over normals weighted by area would measure it.

## Pictures

`before-after.jpg` shows parts of a spruce, a beech and a cherry in flower at 9 m, and of a pine at 40 m, at native pixels. All were looked at, and none changes to the eye. The spruce at 40 m is the same to the pixel. One pixel in eighty differs on the beech and one in forty on the cherry, at the edges of leaves and petals.

## Unreal and three.js

- **three.js: nothing to regenerate.** `light.generated.ts` is unchanged. A three.js tree reads its own normals: it needs the same `centroid` reading, and must not round these blades again.
- **Unreal: still draws the old rounding.** Its worker takes the `leaf_is_flat` block with `leaf_round_normal` out of `TelperionDefaultMaterials.cpp`, reads the normal inside the leaf, and cooks the materials again (`scripts/ue-visual-qa.sh --recook-defaults`). Until then `leaf_round_normal` stays in the shared shader file, because the cooked materials call it. Nothing was run in Unreal here.

## Gate

Both halves are reported in the pull request, with the commit they ran on.
