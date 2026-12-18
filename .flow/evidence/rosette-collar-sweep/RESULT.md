# Rosette collar sweep

## Reproduction

Daniel spotted a raised rim and an abrupt change in bark grain in the second palm gallery. On d1744cbe2 I traced the generated stem nodes and the swept trunk curve over −0.3 to 1 m. The first ring is the buried end at −12.54 mm on study 13a and −59.49 mm on Date Palm. It and the ground ring have the same radius and zero bark distance. The stem radius is 297 mm, the ground radius including flare is 380.16 mm and the flare decreases exponentially. There is no height step in the bark shader. Study 13a has neither a surface root plate nor retained leaf bases.

On seed 7 of 13a, the stem rises from 3.787 to 5.420 mm while the frame tilts from 2.93° to 6.40°. The arc swept by that turn is 13.86 times the centreline interval. On Date Palm seed 7 the ring at 89.65 mm tilts 16.02°, lifting its high side to 189.04 mm. The next ring at 116.90 mm reaches only 128.23 mm. Adjacent rings cross. The grooves follow the folded surface even though every above-ground increment of `along` agrees with the centreline distance to within 0.2 nm in the recorded profiles.

The regression checks the whole ring, including changes in radius. At each azimuth the vertical displacement between successive rims is the centre rise plus a sine and cosine term. Subtracting their combined amplitude gives the least advance at any angle. Before the fix, `rosette_collar_rings_advance_at_every_azimuth` failed with `seed 7 age 40 y=0 rise=0.00009706013827982807 rim travel=0.0007545350822925115`.

## Correction

Rosette establishment shortened the vertical growth of juvenile internodes while preserving their full lateral offsets. Let lateral displacement from the foot emerge smoothly with the stem's actual height. The growth integral reaches half its potential rise by the end of establishment (1.485 m for these inputs). The stem starts tangent to the buried foot and resumes its original lean at that height. Side branches move with their bearer and stilt birth frames use the same transform. The establishment integral, girth, root laws, material, shader, camera and recipes are unchanged.

## Measurements

Each of the six profiles retained all 31 sampled ring heights and radii to the recorded precision of 0.1 nm. The turn ratio is the greater endpoint radius times the change in tangent angle, divided by centreline distance. A ratio above one indicates a possible fold. The direct rim test counts actual reversals.

| Study | Seed | Reversed spans before → after | Minimum advance before → after (mm) | Peak turn ratio before → after |
|---|---:|---:|---:|---:|
| 13 | 1 | 8 → 0 | −72.67 → 0.097 | 15.66 → 0.079 |
| 13 | 7 | 7 → 0 | −56.78 → 0.097 | 11.04 → 0.070 |
| 13a | 1 | 7 → 0 | −77.03 → 0.097 | 16.60 → 0.063 |
| 13a | 7 | 8 → 0 | −58.51 → 0.097 | 13.86 → 0.064 |
| Date Palm | 1 | 9 → 0 | −65.43 → 0.097 | 12.19 → 0.151 |
| Date Palm | 7 | 10 → 0 | −80.93 → 0.097 | 10.78 → 0.134 |

On Date Palm seed 7 the node 89.65 mm above soil shifted from (11.58, −1.60) mm to (0.12, −0.02) mm in the horizontal plane. The tangent's vertical component rose from 0.9612 to 0.99999 and the normal's from −0.2593 to −0.0046. The same 360.23 mm ring now sits at 89.65 mm of bark distance instead of 93.26 mm. Both complete sets of node and curve profiles are under `../rosette-stem-foot/raw/cuff/{before,after}/profile.log`.

## Visual check

[RTX 3080, previous draft left and corrected stem right](CUFF.jpg). Rows show studies 13, 13a and Date Palm, seeds 1 then 7. The Screwpine studies use the sunlit camera, the palm the reverse camera. Both azimuths were captured at 1024 × 1024 with four samples per pixel. The ten overlapping original views matched d1744cbe2 byte for byte. In all twelve corrected close-ups the raised rim and the band of fine striations disappear. The bark ridges continue into the soil, including under retained leaf bases.

Local proof is in `../rosette-stem-foot/raw/cuff/`. In `before/` and `after/`, use `{13,13a,date-palm}-{1,7}-{close,sun}.png`. The secondary sheet is `reverse.jpg`. The full-resolution manifest is `qa-cuff.sha256`.

The [original point comparison](../rosette-stem-foot/BASE.jpg), [whole trees](../rosette-stem-foot/WHOLE.jpg), [aerial pairs](../adventitious-aerial-roots/ROOTS.jpg) and [age walk](../adventitious-aerial-roots/AGES.jpg) now show this correction. The earlier gallery is preserved at d1744cbe2. The local `after/` folder also contains six whole and six bare trees and the six ages of 13a. The `off/` folder has the matching studies with initiation disabled.

## Verification

The ring test now passes at ages 3, 6, 11, 18 and 40 on both seeds. The two generation-limit guards passed after dropping the two redundant height clamps from the inventory. The shared height integral already handles a negative input at its lower boundary.

SHA-256 comparisons against d1744cbe2 matched all ten non-rosette presets for both native artifacts and RTX 3080 whole-tree PNGs at seed 1. The age-20 and shipped-age Date Palm checks now pin the unfolded wood. The shipped-age curve hash is `0x47ade1436e2c8671`, wood `0x416660ba689d8ac2`, and the foliage, organ and bounds/motion hashes are unchanged. The age-20 curve digest is `0x500737f270f1cb00`.
