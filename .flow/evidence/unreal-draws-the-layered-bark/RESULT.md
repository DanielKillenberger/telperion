# Result: Unreal draws the bark the Studio draws

29 Dec 2026. Unreal 5.9, Vulkan, RTX 3080, one desktop. "Before" is the plugin of 9ef3c0e1a, whose bark material was graph 6.0.

## What is seen

Five trees from the Studio's own cameras at 0.9, 2.5 and 8 m, without leaves: Scots pine, London plane, silver birch and oak grown up, a dawn redwood of 12 years.

- **The marks are the same, one for one:** the pine's flakes, layers and fissures, the plane's patches, the oak's plates, the redwood's strips. The birch has its oval marks and pale patches, which the old material lacked.
- **What still differs from the Studio:** Unreal's sun is warmer and stronger, and its fissures are darker, most of all on the oak. Twigs throw sharp shadows on the bark. Bare twigs break into dots at 8 m, as they did before this change.

## What a frame costs

Bare tree, 2560 × 1440, median of 150 frames, in ms. A repeat falls within 3 %.

| | 0.9 m | 2.5 m | 8 m |
|---|---|---|---|
| Scots pine | 9.6 → 10.6 (+11 %) | 8.6 → 9.2 (+7 %) | 8.4 → 8.8 (+5 %) |
| London plane | 36.4 → 38.4 (+5 %) | 40.1 → 41.6 (+4 %) | 32.4 → 33.1 (+2 %) |
| Dawn redwood, 12 years | 12.9 → 15.7 (+22 %) | 15.9 → 18.7 (+17 %) | 10.3 → 11.0 (+6 %) |
| Silver birch | 11.7 → 15.0 (+28 %) | 10.6 → 11.9 (+13 %) | 10.0 → 10.9 (+9 %) |
| Oak | 10.6 → 12.7 (+20 %) | 9.6 → 10.8 (+12 %) | 9.3 → 10.0 (+8 %) |

A whole pine in leaf at 1920 × 1080: 11.1 → 12.0 ms from 5 m, 6.7 → 7.3 from 15 m, 6.5 → 6.7 from 40 m. Compiling the plugin's materials: 17.8 s before, 23.0 s now.

The host accepted the cost for 0.7.0 on the pine, the plane, the birch and the oak (29 Dec 2026); the redwood was measured after that. The layers are not the cause: without them the birch costs 14.8 ms and the oak 12.5. Each plate's own tone takes about 1.3 ms and the birch's marks about 1.8. `.flow/specs/parked/bark-near-by-costs-less-with-the-same-picture.md` has the table and the follow-up.

## When a tree starts to shed

One material holds every bark, so nothing is swapped. The shared shader brings the shedding in as a stem thickens from 6 to 22 mm: no quarter of a millimetre moves the mean colour by 0.02, for flakes or paper (`a_growing_stem_starts_to_shed_without_a_jump`). In Unreal a seedling kept its material and all 24 vectors through eight years of growth (`Years`).

## The longest frame of a cut

An oak of 37 years, six runs of `Cuts`, in ms. The earlier times are those of 3394fd961.

| | 1.3 m | 6.7 m |
|---|---|---|
| earlier, three runs | 17.3, 21.3, 20.8 | 35.2, 34.6, 35.1 |
| load 4 to 5 from start to end | 22.5, 25.3 | 34.7, 31.5 |
| load falling from 8.6 to 4.7 | 20.6 | 34.1 |
| load 6 to 10 | 27.3, 44.9, 28.0 | 38.9, 41.5, 65.9 |

High up a cut costs what it did. Low down the two quiet runs are 1 to 4 ms above the longest earlier one; two runs cannot tell that from chance. Nearly all of such a frame is the plugin's own tick on the processor. Whether the new relief of the wood adds to that tick was not measured on its own.

## Checks

- Unreal's tree checks: Years 115, Levels 25, Families 11, Pose 11, Blossoms 8, Autumn 7, Picture 5, Wind 4, all passed. After the review's fixes, Years and Picture ran again and passed; the others did not run again.
- Cuts: 71 passed, 2 failed. A birch saved and grown again has 28,920 leaves instead of 21,238. The other compares the area of the tool's face: 205 cm² of 218. The same two failed before this change; the core has the leaves' fault.
- Ray tracing refused the new shader at first (`?` with a vector condition). The generator writes `select` there now, and the log of both later runs holds no shader error.
- The general visual QA stops at its collider sweep: `Pinched gap 0.20 moved 1.6279`. The plugin of before stops there with the same number. So its pixel verifier has not judged this change.

## Weak places

- The shade a fissure throws on itself lies in the base colour, by the sun's share of a clear day. Under another sky it is off.
- A limb and its bearer meet by a dither at the foot of a limb.
- The packaged material shown without a tree is black, for its vectors are empty until a tree fills them.
- The dawn redwood was seen at 12 years only. At 60 it passes 10 GB in the commandlet.
