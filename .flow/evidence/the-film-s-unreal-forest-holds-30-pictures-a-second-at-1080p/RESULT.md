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

The film needs `film-years-ahead.patch` for this (now with 8 years, 48 pictures early, and 110 warm-up frames,
see "Single slow pictures"). It also fixes how far back a year reads its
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
names, unless `HoldCoarseLevelsBack` has moved it. The second pull request fixes that, see "Needles".

## The whole moving take after the second pull request (R2)

All 990 pictures at native 1080p, none written to disk, machine load 1 to 5, on 24 Dec. No other program worked on
the card, but others held 1 GB of its memory.

| State | Median | 95 % under | 99 % under | Longest | Within 33.3 ms |
|---|---|---|---|---|---|
| As the film is set today | 41.0 ms | 42.8 ms | 43.5 ms | 71 ms | 11.3 % |
| Instance occlusion culling on, run 1 | 33.2 ms | 36.6 ms | 38.3 ms | 78 ms | 51.8 % |
| the same, run 2 | 32.8 ms | 36.4 ms | 38.3 ms | 71 ms | 59.0 % |
| the same and Lumen's probes 24 pixels apart | 30.7 ms | 34.0 ms | 35.0 ms | 64 ms | 92.1 % |

R2 asks for 99 % within 33.3 ms and nothing over 50 ms. **It is missed.** One picture, f946, is over 50 ms in every
run. What is left:

- **Distant spruce shoots, 4 to 5 ms** at f720 and f965. The film draws 368,000 of them with 64 triangles. With
  the only smaller step the core has, 6 triangles, f720 takes 29.5 ms in place of 33.8 and f965 31.8 in place of
  36.5, but bare bars show against the sky. A 32-triangle step lies between; its gain is not measured.
- **Lumen's screen probes, 1.8 to 2.8 ms.** `r.Lumen.ScreenProbeGather.DownsampleFactor` at 24 in place of 16
  saves that much everywhere, at 32 it saves 2.5 to 3.8 ms. It is a setting of the film and the owner's choice:
  `lumen-16-and-24.jpg` shows f352, f712 and f977 with 16 above and 24 below. Over 25 pictures at each place the
  brightness differs by less than 0.2 % and nothing flickers more.
- **Near spruces at f600, 6.5 ms**, where the lens passes them. Nothing lies between their 480 and 64 triangles.
- **One picture at f946, 64 to 78 ms**, the first after the film's cut, when 70,000 cherry flowers enter the scene.
  Alone, without the 900 pictures before it, it took 50 to 63 ms.
- **The sun's light, 4 ms, cause unknown.** At f965 the one full-screen pass that lights the picture by the sun
  (`RenderLight`) takes either 4.4 ms or almost nothing, whole runs through, with the same things drawn. The plugin
  before this change does the same. If the fast state could be held, every slow run would gain it.

Fog cells of 16 pixels, half-size reflections and no short-range occlusion save less than 0.6 ms each.
`r.VelocityOutputPass=1` makes it slower.

`r.InstanceCulling.OcclusionCull=1` is the largest gain: 41 to 30 ms at f340 and 42 to 36 ms at f965. It skips
single leaves and shoots that stood behind something in the last picture.

**It makes holes.** What was hidden in the last picture comes out one picture late, so beside a near trunk that moves
across the view a strip of leaves is missing for one picture and the sky shows. The take was drawn with and without
the setting, all else the same, and compared: a block of 36 by 36 pixels is wrong for one picture only, by more than
20 of 255, in 21 of the 990 pictures (102 blocks), and by more than 10 in 79. `culling-holes.jpg` shows f229, f265,
f435 and f577. A plain count of jumping tiles does not see it (374,644 with, 374,331 without). Unreal has no margin
to set for this test. R4 asks for no new popping, so the setting is the owner's choice for the film: about 8 ms, or
no holes.

**For the film to take over:** `film-years-ahead.patch`. If the owner accepts the holes, also
`r.InstanceCulling.OcclusionCull=1` under `[ConsoleVariables]` of its `DefaultEngine.ini`.

## Twigs and needles in the film

Held pictures in turns, two runs each, loads 3 to 8:

| | f340 | f965 | Process | Card |
|---|---|---|---|---|
| Before | 39.2 to 39.7 ms | 39.7 to 40.1 ms | 6.3 GB | 7.9 GB |
| After | 41.0 to 41.3 ms | 42.2 ms, 46.3 in the slow state of the sun's pass | 7.1 GB | 8.9 GB |

That is about 2 ms: 4 % at f340 and 6 % at f965. The twig spec allows 5 %, so f965 is over it.

## The white band on the cherry's trunk

From about f960 on a hard white band, about 5 pixels wide, runs down the sun side of the cherry's trunk. It is the sun's
highlight on the bark, in a picture that overexposes whatever faces this sun. It is no fault of the mesh or the
material, and it was there before these changes.

One thing changed at a time at f977, the band's three pixels at row 940:

| Changed | Band |
|---|---|
| nothing | 251, 240, 185 (white) |
| wood hidden | dark green: it is the trunk, nothing behind it |
| direct light off | 54, 53, 54 (dark bark): it is the sun |
| depth of field, motion blur, bloom, fog, sky light or reflections off | the same white |
| sun's highlight off | 176, 159, 111 (reddish brown) |
| bark's roughness 0.8 in place of 0.5 | 240, 228, 174 (still white) |
| sun at a quarter | 233, 204, 119 (still pale) |
| sun's highlight at a tenth | 220, 193, 127 (pale brown) |

The base colour there is dark brown. The Studio draws the same band on this cherry with the sun as low behind it. By the
formula both use, the highlight there is as bright as sunlit white paper. The sun stands 6 degrees up, so it meets a
trunk nearly head on and the ground hardly at all: grass is right where a trunk is white. Bark that reflects 1 to
4 % of the light already shows at 176 of 255 without any highlight.

The thick trunk at f300 to f352 has a white edge for the same reason, and the pale bark there is white from the matt
light alone. The birches are white by themselves.

**The film's setting:** `SetSpecularScale(0.1f)` on the light of `Key`, the sun that lights the
world (the test set it on all four of the film's suns). `white-band.jpg` shows f977 before and
after. The rest of the picture keeps its light. It does not help the thick trunk; only a weaker sun would, and that
darkens the grass and the flowers. Nothing is changed; the owner decides.

## Single slow pictures

- **f60, gone.** Every 100th drawn frame the engine drops trees that have stood still from its table of moved
  things, and sends all their leaves and flowers to the card again (`FSceneVelocityData::StartFrame`,
  `bTrimOld`), 117 to 172 ms, once per tree. With 110 warm-up frames that falls before the first picture.
- **Year swaps, gone.** On the faster forest the cherry's years no longer kept up (waits up to 283 ms at f210 to
  f222). Eight years ahead, asked for 48 pictures early in place of 24, leave no wait.
- **f565, 82 to 89 ms, not seen since.** The depth-of-field pass built one of its shader pipelines there. It
  stopped after a few runs, probably because the driver keeps the pipeline; a machine that has never played
  the film may see it once.
- **f946, from 90 to 95 ms down to 66 to 78 ms.** Leaves stop moving beyond 32 m, except while they open. The
  plugin changed that distance by rebuilding the leaf component, and 31 trees with 398,000 leaves did so in one
  picture. It now changes only the number. In any forest this happened as each tree came into leaf.

## Pictures (R4)

`take-before-after.jpg` shows f120, f340 and f989, before above after. All eight stills the spec names were
looked at. The pines and maples now show the branches their leaves hang on; flowers, leaves and light are the
same.

## Needles (R5)

The cause was a factor of 2 in `ScreenSizeAt` that Unreal's screen size does not hold, and one pixel budget for
all foliage. A broad leaf's outline lies in a mask, so its mesh may bend several pixels; a needle's outline is
its mesh. Needles and scales now change their step at one pixel. That costs 0.3 to 0.6 ms in the film.

**In the film the distant spruces still look like straight sticks**, because the film pins them to their 64-triangle
step. Letting the plugin choose gives the better picture
but takes 35.0 ms at f340 and 55.6 ms at f965 (30.0 and 47.6 ms with occlusion culling): at f965, 428,000 shoots
about 26 pixels wide take 64 triangles and 49,000 about 37 pixels wide take 480.
