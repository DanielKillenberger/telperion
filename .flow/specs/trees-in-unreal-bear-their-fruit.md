---
id: trees-in-unreal-bear-their-fruit
title: Trees in Unreal bear their fruit
after: [a-palm-flowers-and-fruits-among-its-fronds, fruit-grows-wings-and-flat-pods-and-flowers-fill-with-petals]
---

## Goal

A tree that bears fruit in the browser bears it in Unreal too. Today Unreal draws a tree's flowers and no fruit at all: the C interface hands over the flowers and their opening time, but not how far a fruit has grown or ripened, and the plugin's material shrinks each flower to nothing outside its flowering window (read in the code by the builder of `a-palm-flowers-and-fruits-among-its-fronds`, 29 Dec 2026).

## Acceptance Criteria

- **R1:** A cherry and a coconut palm show their fruit in Unreal in the season they show it in the browser, at the same size and ripeness, checked in the running editor and shown side by side.
- **R2:** On a tree that flowers all year, each cluster flowers in its own month. Today the material limits the opening time to 1, so some would flower in the wrong month.
- **R3:** Wings, pods, full petals, and cones with their scales drawn in the browser are drawn in Unreal.
- **R4:** A cut and a fallen piece keep their fruit.
- **R5:** A tree without flowers or fruit costs what it costs today, and the frame time of a fruiting one is measured and stated.

## Boundaries

- No new kinds of fruit.
- Light passing through thin fruit is `sunlight-shines-through-thin-fruit-and-wings`.

## Decision Context

- Its own spec so that palms reach the browser without waiting for a rebuilt material (host, 29 Dec 2026).
- It waits for the palm and the fruit work, whose new parts it has to draw.

- **The core answers, the plugin draws** (host, 29 and 30 Dec 2026). How large, how ripe and how open an organ is at any age comes as a table the core's own rule fills, where it hangs on a day comes from the core's own placement for that day. Neither is copied into the plugin. The shader's handwritten opening rule is gone. `telperion_mesh_fruit` hands both out, for any renderer.
- **The table** is within 0.3 % of the rule (bar 1 %), and the day a fruit falls is exact. A tree has one table for the year. One whose cones hang between one and two years has up to two more, since they fall at two ages; a test holds that over the whole range. So three tables at most, not the two first agreed.
- **Fruit swings on its stalk by gliding between days** (host, 30 Dec 2026). The card holds all places on two days 3 days apart and draws the fruit between them. A worker lays the next day while the season moves, one job a tree at most; a tenth of one tree goes to the card a frame. A day not ready is waited for: the fruit holds and glides on, and never hops. A fast season takes longer steps, and once it stops the fruit is laid for the day it stopped on.
- **How far a glide strays from the true place**, seven real clusters over all the time their fruit hangs. The bar for the first four is 1 % of the fruit over a third of its width (host). At 6 days apart the date palm missed it with 2.5 %, all in the weeks its fruit falls, and about three times as many cherries and coconuts strayed; so the days stand 3 apart:

  | Cluster | Over a third of a width | Farthest | Most a day |
  | --- | --- | --- | --- |
  | Sargent cherry | 0.09 % | 20 mm | 12.6 mm |
  | Yoshino cherry | 0.26 % | 22 mm | 14 mm |
  | Coconut | 0.14 % | 65 mm | 44 mm |
  | Date palm | 0.06 % | 14 mm | 52 mm |
  | Forked cherry | 3.1 % | 23 mm | 8.9 mm |
  | Hawthorn | 3.3 % | 32 mm | 13 mm |
  | Fan palm | 5.8 % | 332 mm | 197 mm |

- **With `fruit-moves-to-its-place-and-never-hops`** joined to this, the core's own places no longer hop, and a glide of 3 days then follows them everywhere: over a third of a width strayed 0 of 1.2 million readings on a forked cherry, 0 of 3 million on a hawthorn, 0 of 7,218 on a coconut and 1 of 95,789 on a fan palm (that spec's own test clusters, 30 Dec 2026). The table above is from before.

- **What moving the season costs**: nine Yoshino cherries of 40 years, 123,010 flowers each, 15 m away at 1920 x 1080 on an RTX 3080, load under 12. With the season running a whole year in a minute, so that places go to the card in every frame (then the steps are longer than 3 days anyway), the middle frame is 0.45 ms shorter in one part of the year and 0.57 ms longer in another, against the season standing still. Nine in ten frames are within 1.4 ms. The bar was 2 ms. The single longest of 480 frames was 7 ms longer; at 103 ms a frame that is within what standing still scatters.
- **What fruit costs to draw**: those nine trees take 101 to 105 ms a frame with flowers or fruit on them and 27 to 29 without. Nine that only blossom take 70 ms in bloom and 22 outside it. An organ costs by its triangles: far off 41 with fruit, 27 without. Reading the texture adds nothing that shows. A tree with fruit pays this from its first flower to its last fruit's fall. Leaving out the petals once they have fallen, and the fruit before it sets, would save up to a third; not built.
- **Memory**, as the engine reports it: 10.5 MB for one such tree, 94 MB for nine. That is 80 bytes an organ, 16 of them for each of the three days held. The third day alone is 2.0 MB a tree and 17.8 MB for nine. A flowering tree without fruit carries a table of 16 KB, 0.13 MB on the card since the engine rounds up. One without flowers carries nothing.
- **A cone's colour**: the default is a cherry's red and conifers state their own brown (host, 30 Dec 2026).

## Known limits

- In winter and early spring last year's fruit is drawn on this year's wood. A palm's clusters stay in the axils of the day the tree was built for.
- Rays never meet the fruit, the CPU pose draws none, and motion vectors do not know the glide.
- Through a very long lens a cluster's shared axis can vanish at the picture's edge: Unreal culls it by where it stood unbent.
- The grain on a cone's scales follows other coordinates than in the browser.
- A cluster so near the ground that its fruit has no room is hidden in the browser on those days. In Unreal it stays, small, at its seat.
- A tree that bears fruit has larger bounds, since its fruit swings.
- Just after petal fall our own renderer leaves out most stalks whose fruit is still tiny; Unreal draws all the core says stand. That is a fault of our renderer and is not fixed here.

## Leaves that flash for one frame (measured beside this work, 30 Dec 2026)

Walking 8 m towards a crown at 1 cm a frame, 1280 by 720, some spots change brightness for a single frame at the shipped leaf detail of 1 pixel. The count is of small blocks of the picture whose difference from the finest detail jumps by more than 10 of 255 levels and back again in the next frame, over the whole walk.

| | As shipped | Shadow cache off | No shadows | Finer leaf shadows |
|---|---|---|---|---|
| European beech, 40 years | 343 | 175 | 14 | 343 |
| Oregon white oak, 40 years | 12 | 2 | 0 | 12 |

- Without shadows 14 strong flashes were left on the beech and none on the oak; with `r.Shadow.Virtual.Cache=0`, which keeps no shadow pages from earlier frames, 175 and 2. The cause is open, since each setting had one walk. Fainter flashes, 5 to 10 levels, stay without shadows: 4,781 on the beech as shipped, 5,769 without.
- `r.Shadow.NaniteLODBias=0` changed no count and cannot: it steers Nanite meshes, and the plugin builds none, since a game has no Nanite builder. No setting tried removes the flashes and keeps the shadows.
- Unknown: what in the shadow changes for that one frame, and what turning the cache off costs. The machine was busy and the same setting took 5.3 ms in one run and 8.4 ms in the next.
- One walk for each setting, so chance between runs is not measured.
