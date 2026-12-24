# Unreal keeps the twig under every leaf: what is measured

RTX 3080, native 1080p, Unreal 5.9 on Linux, 23 and 24 Dec 2026. "Before" is the plugin on master 2386e049c.

## The gap between a leaf and drawn wood (R1)

An ordinary test in `crates/telperion-ffi/src/wood_level_tests.rs` measures it for all 12 presets on every wood
level. The largest gap is never more than the finest wood's own gap plus the level's error (3.5, 10, 30 or
90 mm), under every leaf of a 15-year-old tree. A level is shown only while its error stays under two pixels at the
nearest wood, from whatever side the tree is seen: half of it for the sides of a branch, half for its bends.
Before, an oak's leaf hung up to 972 mm from drawn wood, a birch's 1,214 mm and a pine's 519 mm. No leaf is left
out (R2).

## Pictures (R3)

`twigs-before-after.jpg`, before on the left of each pair: Scots pine at 40 from 5 m and from 15 m, Oregon white
oak at 30 and silver birch at 25 from 15 m. All three, and the Norway spruce, were looked at from 5, 15 and 40 m.
Before, the pine loses its lower branches at 15 m and its needle clumps hang beside a bare trunk. After, it
keeps them. Switching a level at one pixel or at two makes no visible difference in the film.

The visual check's whole maple was fitted without its twigs: its median brightness was 0.200 against a limit of 0.20.
With them it is 0.194, and the same with the finest wood everywhere. The limit is now 0.193; the leaves themselves
have not changed.

## One tree (R4)

`scripts/ue-visual-qa.sh --distances`, in front of the crown with a 90 degree lens, before and after in turns, load
4 to 15. Median of 120 frames, with the triangles of the wood level drawn.

| Tree | 5 m before | after | 15 m before | after | 40 m before | after | Wood in memory |
|---|---|---|---|---|---|---|---|
| Oregon white oak, 30 | 5.7 ms, 44 k | 6.0 ms, 218 k | 5.1 ms, 11 k | 5.3 ms, 99 k | 5.2 ms, 11 k | 5.5 ms, 38 k | 35 to 62 MiB |
| Scots pine, 40 | 5.7 ms, 39 k | 10.8 ms, 140 k | 5.0 ms, 9 k | 5.7 ms, 69 k | 5.1 ms, 9 k | 5.2 ms, 39 k | 32 to 56 MiB |
| Norway spruce, 30 | 7.3 ms, 100 k | 9.3 ms, 573 k | 5.8 ms, 36 k | 5.9 ms, 573 k | 5.3 ms, 36 k | 5.9 ms, 301 k | 121 to 212 MiB |

**A pine 5 m away costs 5 ms more, a spruce 2 ms.** That is its needles, not its twigs: they used to become
plain sticks from about 3 m and are now drawn until they are a pixel wide. The pine shows about 7,000 shoots,
most of them with 512 triangles. Shadows are only 1.4 ms of it, and occlusion culling saves 0.6 ms.

An earlier state of this change took 13.2 ms. Unreal measures a shoot by its bounds, which hold room for the wind
to move it, and the rule here had measured the shoot alone. So a shoot changed its step at two thirds of a pixel in
place of one, and the pine drew more triangles than it needed. At one real pixel the picture from 5 m differs by
1.4 of 255 on average, with no difference to see. A 128-triangle shoot, between the core's 64 and 256 or 480,
would lower it again.

## The film's forest (R4)

About 2 ms more: 4 % at f340 (39.2 to 39.7 ms before, 41.0 to 41.3 after) and 6 % at f965 (39.7 to 40.1 before,
42.2 after), with 0.8 GB more in the process and 1.0 GB more on the card. The spec allows 5 %, so f965 is over it.
The numbers went to the host before the pull request, and the host accepted them. The film's own result is in
`../the-film-s-unreal-forest-holds-30-pictures-a-second-at-1080p/RESULT.md`.

Tried and dropped: ten levels, each half of the one before (42.0 and 42.4 ms, slower than four).

## A packaged game (R5)

A small C++ game with one Scots pine at 40 was run in the editor's game mode and as a packaged
Linux build. Both draw the same levels, triangle for triangle and at the same screen sizes, and the pictures
from 5, 15 and 40 m were compared.

`twig_survey.rs` is the survey the design started from.
