# Result, as measured on 24 Dec 2026

The steps are done. The gate runs once the needle light is on master. The film waits for another Norway spruce: its shoots look like sticks at full detail too.

## The new steps on master 0976745bb with the needle light of 7471631b2

`element_steps`, limits 0.08 under one sun and 0.06 over all suns.

| Step | Worst under one sun | |
| --- | --- | --- |
| Spruce, 32 and 128 triangles | 0.030 | passes |
| Pine, 32 triangles | 0.060 | passes |
| Scales (a tree of the test, no shipped species), 32 triangles | 0.102, and 0.064 over all | failed, now left out |
| Pine, its old step before the finest, not part of this change | 0.125 | fails |

With #357 merged in (e66899d6d) the new steps still pass: spruce 0.030, pine 0.064. The pine's old step of 828 triangles comes down to 0.106 and still fails, with the sun low before the eye. Drawn without this change's steps it reads the same, so #357 does not mend it and neither does this change.

Without the needle light the new steps fail: spruce up to 0.27, pine up to 0.25.

A step is left out where its triangles face another way than the finest level's (`FACING` in `steps.rs`, limit 0.1):

| Foliage | How far its steps of 16 to 128 needles face from the shoot |
| --- | --- |
| Spruce | 0.005 to 0.037 |
| Pine | 0.006 to 0.024 |
| Scales | 0.147 to 0.178 |

Tried for the scales before that and taken back: new steps only where every part is a round shaft. It also removed the pine's step, because a pine needle is an open trough.

## The film

Unreal at 1080p, the card alone, occlusion culling on, light setting 24, two rounds in turn. "New steps" draws every conifer with its own shoots at the step the plugin chooses, with the 6-triangle card held back to 0.4 of the size the plugin gives it.

| Frame | Fixed conifers, ms | New steps, ms | Full detail, ms (one run) |
| --- | --- | --- | --- |
| f352 | 27.6, 27.8 | 28.5, 28.3 | 177 |
| f712 | 30.8, 30.8 | 31.8, 31.8 | 240 |
| f977 | 33.0, 33.5 | 34.2, 34.3 | 259 |

All runs used the leaf material changed for the needle light, so the fixed conifers' times are not exactly the owner's film. Other programs were using the processor.

`film-f352.jpg`, `film-f712.jpg` and `film-f977.jpg` show the film as it is, the new steps and full detail, enlarged. f352 shows no difference from full detail and f712 is close to it. In f977 the solid rods are gone, but enlarged the shoots against the sky are still more speckled than at full detail.
