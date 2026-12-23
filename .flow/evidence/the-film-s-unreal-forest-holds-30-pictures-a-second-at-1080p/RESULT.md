# The film's Unreal forest: what is measured so far

All figures are from the owner's RTX 3080, native 1080p, on 23 Dec 2026, driver 620.85.02, with a
private copy of the film's project. The card stood at 0 to 3 % in the last two seconds before each
run. Other builds shared the processor, so the machine's load is given.

## Flowers (R1, R2, R4)

Every cherry flower carried the reach of the smallest bud's stalk: a bounding radius of 22.9 m on a
flower of 2.4 cm. The renderer picks the detail step from that size, so all 68,780 flowers were
always drawn with 698 triangles.

- The bounds still hold every stalk, but only as far as the farthest one really reaches: 5 cm for the
  cherry (box radius 12.6 cm).
- The detail step no longer follows the bounds. It is taken as if every flower were open, so one tiny
  bud cannot hold a whole crown at the finest step. In Telperion and Laurelin most flowers are small buds
  on stalks of 10 to 12 cm, and the bounds must reach 5.5 m to hold those.
- Each coarser step is grown to the finest step's mean silhouette. The 26-triangle step covered 77 %
  of it before. How far that carries a petal counts towards the distance the step begins at.

One frame held still, "before" being the same build with the finest step forced:

| Frame | Distance | Load | Before | After | Flowers hidden |
|---|---|---|---|---|---|
| f340 | 28.8 m | 2 | 71.1 ms | 42.5 ms | 39.0 ms |
| f965 | 12.5 m | 25 | 69.2 ms | 42.9 ms | 38.0 ms |

f340 once more on the code after the review (d25c69106), at load 37: 74.9 ms before, 42.6 ms after, 42.4 ms
with the flowers hidden. f965 at load 17: 69.5 ms before, 44.5 ms after, 39.6 ms hidden, with single
frames up to 69 ms. The other timings here are from before the review's fixes. A repeat of f0 to f240 with
four years ahead does not count: the machine was at load 42 and a survey of the same session ran beside it
(17 % of frames within 33.3 ms, 2 of 72 swaps waited). It must be run again.

`flowers-before-after.jpg` shows both frames at native pixels, before on the left.

## Year swaps (R3)

The film asks for the next year as soon as the last one is shown. The cherry's last years take longer
to build than the 200 ms between two swaps, so the swap waited. With `GrowthYearsAhead` at 4 the next
year starts as soon as the last one is built. f0 to f240 of the moving take:

| Years ahead | Load | Swaps that waited | Longest wait | Longest frame with a swap |
|---|---|---|---|---|
| 1, as today | 15 | 5 of 72 | 125 ms | 147 ms |
| 4 | 7 | 0 of 72 | 0 ms | 41 ms |
| 4 | 10 | 0 of 72 | 0 ms | 41 ms |
| 4 | 116 | 1 of 72 | 126 ms | 147 ms |

The film needs `film-years-ahead.patch` for this. It also fixes how far back a year reads its
neighbours' crowns, or the cherry would grow differently from run to run.

## Materials cooked again on master 2386e049c

#338, #339 and #341 changed the graphs of the default materials (foliage 5.9, bark 5.8) and Unreal C++ that
nobody had compiled. It compiles in UE 5.9 without a change, and the cook ends with 0 errors and 0 warnings.
On the new files all six Unreal checks pass (Picture 5, Blossoms 8, Levels 9, Autumn 7, Pose 11, Years 109), and
so do the 14 gates of the visual check on the oak at 40. Leaves, bark, the moss at the root collar and the
maple were looked at and are right.

Seen on the Norway spruce at 30, and not from the cook: from about 3 m away a shoot becomes the 64 triangle pod,
and a little farther the 6 triangle stick. Close to the tree both are plain to see. `ScreenSizeAt`
holds a factor of 2 that Unreal's measure of screen size does not, so a level comes in at twice the error it
names, unless `HoldCoarseLevelsBack` has moved it. That is open under R5.

## Not met yet

- R2: f0 to f240 has 47 to 51 % of frames within 33.3 ms. The two slow shots are at 42 to 43 ms.
- f60 takes 123 to 172 ms in every run, without a swap. Every 100th drawn frame the engine drops trees
  that have stood still from its table of moved things, and sends all their leaves and flowers to the
  card again (`FSceneVelocityData::StartFrame`, `bTrimOld`): two staging buffers, about 90 ms, and
  45 ms of writing. The film warms up for 40 frames, so the 100th is f60. It happens once per tree. A run
  that starts at f930 has it at f956 instead. A warm-up of more than 100 frames should move it before the
  first picture; that is not measured yet.
- f946 takes 82 ms, one frame after the film's cut. The processor does not wait there; the time is on the
  card and not yet split up.
- R5, and the look at the moving take that R4 asks for, are open.
