# Second pull request: where it stands (23 Dec 2026, 18:00)

Paused at the owner's request until #339 is merged. This branch starts at master e56059fea, which holds the
first pull request (#336). No code is changed yet.

## Next step

1. Take in master with #339. Recook `M_TelperionDefaultFoliage` and `M_TelperionDefaultFoliageRt` (graph
   5.9), compile #339's Unreal C++, which was not compiled before, run the Unreal checks and look at a leaf
   and a flower. #339 and #336 change the same place in `TelperionElementDraft.cpp`: `LevelsWithRoom` must
   keep #336's bounds and equal area. Moss on bark may need a recook at the same time.
2. Twigs, by the design below.
3. Needles: measure the film's spruces with #339's 6 and 64 triangle steps, picked by covered area.
4. Film: 110 warm-up frames in place of 40 (f60, cause in the first spec's `RESULT.md`), f946 after the
   cut, then the full take twice, the eight stills and the independent look.

## Twigs: the design

`AppendCoarseLevels` (`TelperionWoodDraft.cpp`) drops wood under 20 mm, then under 52 mm. In its place the
core cuts each coarser level from the same curve with `Curve::coarse_prefix(0, error)`: every twig stays, as
a closed tube with fewer sides and joined rings, within `error` metres of the finest wood. Unreal shows a
level from the distance where that error is about a pixel, counted from the near side of the crown. The
C interface needs a level's mesh, its attributes, its growth and its error.

`twig_survey.rs` measured this (copy it to `crates/telperion-core/examples/` to run it). Each cell has the
triangles of all wood and the largest gap between a leaf's foot and drawn wood, over at least 3,500 leaves of
each tree. The last column cuts to 2 cm and leaves out runs under 20 mm thick, close to today's middle level.

| Tree | Finest | Error 1 cm | 2 cm | 4 cm | 8 cm | Without thin wood |
|---|---|---|---|---|---|---|
| Oregon white oak, 30 | 451,118 | 119,256, 11 mm | 78,822, 13 mm | 55,914, 25 mm | 44,160, 44 mm | 18,912, 972 mm |
| Silver birch, 25 | 480,228 | 189,108, 4 mm | 159,666, 9 mm | 110,856, 18 mm | 86,994, 38 mm | 12,714, 1,214 mm |
| Scots pine, 40 | 378,976 | 142,518, 3 mm | 126,894, 3 mm | 109,608, 19 mm | 101,076, 26 mm | 21,384, 519 mm |

Even runs under 2 mm in radius cannot go: at 2 cm error the oak's largest gap then rises from 13 to 244 mm.

Not measured: Norway spruce at 40 (3,103,780 triangles in 58,314 runs at the finest; the survey was stopped
there), the cherry, maple, beech, willow and palm, and frame time. The levels cost several times today's
triangles far away, against R4's limit of 5 % for the forest, so frame time comes before the design is fixed.
