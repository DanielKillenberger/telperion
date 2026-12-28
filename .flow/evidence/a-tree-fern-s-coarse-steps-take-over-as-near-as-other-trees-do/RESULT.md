# A tree fern's coarse steps: result

Measured on 28 Dec 2026 on an Apple M3 Max at 1920 by 1080, wall time of a whole picture, the median of 25, load 3 to 5. Before is a0048a0b7.

## Steps of one leaflet

| Triangles, before | Error | Triangles, now | Error | Ends at, now |
|---|---|---|---|---|
| 2,944 | 0 | 2,512 | 0 | 5 m |
| | | 1,160 | 1.6 mm | 20 m |
| 604 | 6.2 mm | 396 | 6.8 mm | 30 m |
| 188 | 8.5 mm | 204 | 10.2 mm | 97 m |
| 24 | 16.6 mm | 24 | 33.3 mm | 190 m |
| 8 | 33.2 mm | 8 | 66.7 mm | |

"Ends at" is computed as in the spec: the next step's error is half a pixel for a full-size leaf.

## Pictures and time

| View | Before | Now |
|---|---|---|
| One tree fern, 3 m | 5.34 M triangles, 19.0 ms | 3.28 M, 15.1 ms |
| 8 m | 4.14 M, 12.2 ms | 1.70 M, 8.8 ms |
| 12 m | 2.88 M, 8.0 ms | 0.75 M, 4.7 ms |
| 20 m | 0.37 M, 3.2 ms | 0.31 M, 3.2 ms |
| 30 ferns, eye height | 42.4 M, 34.9 ms | 26.1 M, 30.8 ms |
| 30, from above | 15.4 M, 25.6 ms | 9.8 M, 20.4 ms |
| 100, eye height | 61.4 M, 54.1 ms | 41.9 M, 49.9 ms |
| 100, from above | 27.4 M, 42.7 ms | 24.6 M, 40.7 ms |
| 300, eye height | 69.7 M, 57.2 ms | 60.8 M, 67.0 ms |
| 300, from above | 35.8 M, 54.0 ms | 42.6 M, 61.2 ms |

Before, a fern's leaflets were merged beyond a few metres into large plain leaves. Every one is drawn now, so a wood of 300 is slower than it was.

The 12 shipped trees at 4, 12 and 40 m and the sword fern at seven distances and in a wood are the same to the pixel. The male fern is the same up to 8 m; farther off its leaflets merge later, and a wood of 30 takes 5.9 ms for 5.4. That follows from the rule that a divided leaf is not merged into a plain one, and the host accepted it on 28 Dec 2026. At 20 m the fern was a few large shards. It has more of its rows now, but it is not a whole fern there: from 12 to 16 m on its leaflets still turn into wedges, as the tree fern's do from 50 to 70 m. `a-frond-keeps-its-rows-until-they-are-a-pixel-wide` mends that.

`scripts/gate.py` failed ten drawing tests on this card. The same ten fail on a0048a0b7 here, so the card or its driver is the likely cause. An eleventh, `bark_depth::the_depth_row_moves_no_wood_and_changes_the_picture`, goes from pass to fail and back between runs, and has failed here on a0048a0b7 too.

On master e130cbe64 with this change joined, the 12 shipped trees and the sword fern at 4, 12 and 40 m and the male fern at 2 to 8 m are the same to the pixel as on master alone. The run that counts is the one on NVIDIA.

## Where the time of 30 and 100 ferns at eye height goes

Each row leaves one thing out.

| | 30 ferns | 100 ferns |
|---|---|---|
| Ground, sky, picture | 2.0 ms | 2.0 ms |
| Trunks and stalks | 4.6 ms | 7.7 ms |
| Placing the leaves' corners | 10.8 ms | 19.7 ms |
| Shading leaves that are seen | 8.1 ms | 11.7 ms |
| Shading leaves another one hides | 5.4 ms | 9.0 ms |
| All | 30.8 ms | 50.0 ms |

- Hidden leaves are a sixth of the time. Adding the plants back to front changes nothing, so on this card no leaf is spared by one in front of it in the same pass.
- A first pass for depth alone spares the hidden ones and places every corner twice: 29.2 for 30.8 ms, and 45.0 for 50.0. Leaves of 300 triangles or more have none today (`HEAVY` in `batch/draw.rs`), which was set on another card and a wood of trees.
- With no hidden leaf shaded at all, 30 ferns would still take 25 ms.
