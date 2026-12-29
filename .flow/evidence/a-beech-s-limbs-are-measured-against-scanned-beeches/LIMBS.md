# Why our limbs do not come down

29 Dec 2026. Throwaway engine on the head of #541 (7097420d). No row, no preset.

**They do not rise. They are grown steep, and bending cannot undo it. Settings bring them to the scanned angle in the forest, but the crown then grows too wide and the lone beech loses its dome. A weaker upward turn in shade gives the same trade, so I would not build it. The fault underneath is length: our limbs are up to twice as long as the scanned ones.**

## What each cause does

Degrees above level: near, middle and far third of a limb. Medians, seeds 41 to 43. "Laid" is the pitch at which the wood grew; the other two add up what has turned it since. Medians do not add up exactly.

| Dome rows, at 100 years | Limbs | Laid | Weight | Upward turn (reaction wood) | Now |
|---|---|---|---|---|---|
| Forest, limb of 10 years | 1 | 65 / 65 / 54 | 0 / 0 / -1 | -1 / 0 / 0 | 65 / 64 / 54 |
| Forest, 30 years | 13 | 46 / 53 / 53 | -6 / -8 / -4 | 2 / 3 / 2 | 43 / 49 / 54 |
| Forest, 80 years | 24 | 59 / 67 / 73 | -16 / -21 / -13 | 4 / 8 / 6 | 48 / 51 / 65 |
| Open, 10 years | 3 | 49 / 62 / 64 | -1 / -2 / -1 | 0 / 0 / 0 | 49 / 61 / 63 |
| Open, 30 years | 7 | 46 / 61 / 71 | -7 / -8 / -4 | 2 / 3 / 2 | 41 / 56 / 70 |
| Open, 80 years | 19 | 56 / 68 / 70 | -16 / -22 / -11 | 4 / 9 / 5 | 46 / 56 / 64 |
| Plane of 60 years, 30 years | 10 | 54 / 53 / 53 | -1 / -1 / -1 | 0 / 0 / 0 | 54 / 50 / 52 |

- `bend_year` works. An old limb sinks by 11 to 22 degrees and gets 4 to 9 back. With no upward turn at all, old limbs still end at 49 degrees.
- Today's rows lay their old limbs at 49 / 34 / 25 (forest). They do not have this fault. The climbs brought it in.

## Which settings lay them steep

Four things add up on the dome rows:

1. The aim, `lateralAngleTarget` and `lateralPitchHi`: 46 to 55 degrees.
2. **`shootOrthotropy`.** It looks tiny (.036 beech, .078 plane) but the engine multiplies it by 8 into a steady upward pull. By that arithmetic it lifts the plane's aim by up to about 29 degrees. At zero, with nothing else changed, the plane's limbs go from 54 / 50 / 52 to 48 / 38 / 37. On s-2996's taller plane they go from 49 / 48 / 51 to 36 / 24 / 31.
3. `phototropism`: up to about 10 degrees, most at the limb's end.
4. A fixed extra aim in `apex_pull`, .26 to .61 rad on young limbs. It is in the code and is no row. Without it: 3 to 8 degrees less.

## Settings alone

"Low" is the dome rows with `shootOrthotropy` 0, aim .7, `phototropism` .3, `shootMaxM` .8. Read as the scans are read, six seeds; forest at 100 years, open at 70. The last column is a lone tree of 100 years, seeds 41 and 42.

| | Limb angles | Limb, low crown | Tall | Widest | First limb | Score | Lone: tall, wide, heavy limbs |
|---|---|---|---|---|---|---|---|
| Scans, forest | 41 / 48 / 37 | 8.9 m | 32.6 | **11.8** | .41 | | |
| Dome rows | 51 / 59 / 62 | 16.2 | 34.4 | 18.5 | .13 | 1.12 | 28, 28, 4.0 |
| Low | **45 / 44 / 46** | 14.8 | 31.8 | 21.3 | .15 | **1.01** | 25, 32, 3.0 |
| Scans, half open | 27 / 26 / 17 | 7.6 | 20.1 | 12.2 | .19 | | |
| Dome rows | 50 / 59 / 46 | 13.2 | 21.2 | 17.6 | .03 | 1.00 | |
| Low | 48 / 48 / 45 | 12.8 | 18.5 | 20.1 | .04 | 1.05 | |

**By eye:** the forest beech is better, in clear layers. The lone one is worse: a narrow spire over a wide skirt, although the count of heavy limbs says three. Halfway settings (`shootOrthotropy` 0 alone; aim .85) look like a cone too.

## The rule tried

In shade the aim, the fixed extra and the orthotropy fade, by `k / (1 + (light / half)^2)`; nothing at `k` = 0. Cause: beech grows more level in low light. The fifth is from [Cater 2010](https://www.idpan.poznan.pl/images/stories/dendrobiology/vol64/64_03_11.pdf), for whole young trees, not for limbs of old ones. Two seeds, dome rows:

| k, half | Forest angles | Widest | Lone: tall, wide, heavy limbs |
|---|---|---|---|
| none | 47 / 54 / 54 | 16.9 | 28, 28, 4.0 |
| 1, .2 (the source's) | 47 / 51 / 56 | 17.8 | 28, 28, 3.5 |
| 1, .4 | 44 / 41 / 51 | 19.5 | 28, 31, 3.0 |
| 1, .7 | 39 / 31 / 40 | 22.2 | 28, 36, 2.0 |
| *settings only: aim .7, orthotropy kept* | 47 / 50 / 52 | 18.5 | 28, 30, 3.0 |

- At the sourced strength it does almost nothing: limb ends grow in the light.
- Stronger, it buys each degree with the same width as the settings do.
- It cannot part the forest tree from the open one the right way. Real limbs are steeper in the dark forest than in the half open; this rule makes shaded ones flatter.
- Today's rows move by 4 degrees at most. The plane's limbs go to 43 / 37 / 44.

## What is really wrong

A limb of 8.9 m at 41 degrees reaches 6.7 m, so a crown of about 13 m. Ours of 15 to 16 m at the same angle gives 23 m. The climbs could only fit the narrow scans by standing long limbs up. So the next question is why a limb in our forest keeps growing: real ones are about half as long and start at .41 of the height, ours at .13. I have not looked into that.

## Weak points

- Few limbs of 10 years are over a metre long (one to three), so that row says little.
- The rule and the last columns rest on two seeds, the pictures on one.
- The searches over all rows (33 and about 20 rounds) had not settled and were stopped. A better mix may exist.
- The half-open scans are probably pruned town trees, and the scans' ages are unknown. Shorter limbs may partly be younger limbs.
- The camera looks down a little; there is no level side view in leaf.
- s-2996's plane was not measured for width against its scans here.
