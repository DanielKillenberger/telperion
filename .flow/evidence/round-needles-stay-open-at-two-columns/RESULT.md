# Round needles stay open at two columns: result

23 Dec 2026, RTX 3080. Base is `e18faa257`, the fix is `0146a91c6`; the review's later commit leaves the pine's bytes as they were here.

## The defect

- Issue #320's own script on the base: 862 of 3,352 triangles have a corner normal against their face at 2 columns, 0 of 4,864 at 4.
- An audit of all 12 presets at every level found it only in the Scots pine, in its three nearest levels. Triangles lying on another one: 350 at the middle level, 1,036 at each of the two finest.
- A Norway spruce set to 2 columns broke the same way, so it was the shape rule and not the species.

## Needles from all sides (R2)

![Needles](needles.jpg)

- Studio renderer and three.js: before, the needle was a line or gone from the open side and the keel side, and showed jumps of shade between. After, it is there from all five sides with no jump along it.
- GLB: the leaf material is written `doubleSided: true` and three.js loads it so. The file carries no leaf normals, so a viewer shades each face flat; that is as before.
- Unreal: before, black patches and knife-thin needles. After, none from any of the five turns. The sawtooth edges are the shadow map's texels and are in both rows. The stock `--leaf-detail` set still shows dark undersides: those needles are seen from below under a sun from above, with no light from the ground in that scene. Its red and blue winding shot shows them as back faces, which is right.
- Unreal was drawn with five temporary cameras in the capture tool, not committed.

## The whole pine (R3)

![Whole pine](whole.jpg)

![Levels against each other](steps.jpg)

Difference between neighbouring levels forced on the whole crown (RMSE of the 1500×1000 picture, share of full scale):

| Levels, distance | Before | After |
|---|---|---|
| near / middle, 24 m | 0.0215 | 0.0219 |
| middle / sparse, 41 m | 0.0116 | 0.0119 |
| sparse / far card, 60 m | 0.0071 | 0.0073 |

The hand-over to the two farthest levels runs from about 32 to 50 m at this lens and picture height. The sparse level is sized from the needles' surface; an open needle has less of it, so its lid is counted in (`closed_over_open`, 1 for every section that is not open). Without that, the crown's top outline fell to 0.76 of the full shoot; with it, side, 45° and top are 1.17, 1.08 and 0.94.

## Cost (R5)

`frames <preset> full whole mid close`, preset age, seed 1, 1920×1080, runs in the order base, fix, base, fix, base, fix. GPU median in ms:

| | Before | After | Change of the median |
|---|---|---|---|
| Pine, whole | 26.16, 26.44, 26.58 | 26.14, 26.55, 26.32 | none (−0.4%) |
| Pine, half the distance | 42.65, 43.28, 43.16 | 39.01, 39.68, 39.30 | −8.9% |
| Pine, close | 22.78, 22.82, 22.98 | 22.25, 22.26, 22.30 | −2.5% |
| Spruce, whole | 4.88, 4.90, 4.79 | 4.79, 4.79, 4.81 | control, −1.8% |
| Spruce, half the distance | 70.71, 71.15, 71.17 | 70.68, 71.32, 71.19 | control, 0.0% |
| Spruce, close | 93.21, 93.86, 93.71 | 93.72, 93.74, 93.69 | control, 0.0% |

- Rebuild and first frame of the pine: 633, 621, 692 ms before; 626, 688, 648 ms after. The spread is wider than the difference.
- Device memory: 522.3 MiB before and after.
- Pine shoot, finest level: 3,352 triangles and 292 needles before, 3,416 and 296 after. Shoots on the tree: 24,200 before, 24,095 after.
- The alternative, 4 columns, cost 39 to 56% more frame time on the pine at age 40 (one session, two pairs).

## Remainder

About 212 small triangles at the finest level lay on another one before, 216 do now (70 at the middle level). All sit where the peg, the rachis and the stalks meet, inside the joint. No needle face is among them.
