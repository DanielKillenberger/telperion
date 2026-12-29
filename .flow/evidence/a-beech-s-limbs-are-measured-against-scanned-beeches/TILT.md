# Why low shoots stand as steep as high ones

29 Dec 2026. The beech's part of a fault the plane shares. No engine change; the cures were tried in a throwaway copy.

> **Corrected the same day.** 87 to 98 % of the shoots measured here on today's beech, and 60 to 81 % on the new one, are drawn by the twig rule, which neither cure touched ([LEADER.md](LEADER.md)). The cures below were not a fair test, and "a shoot keeps the tilt it was born with" holds for grown wood only.

**No row moves the low shoots without the high ones, and two cures tried here do not hold on nine seeds.**

Degrees above level, shoots of 1 to 2.5 m, middle tree; low is below .6 of the height.

| | Low | High | High less low |
|---|---|---|---|
| Forest beeches, nine fresh scans | 6 | 19 | 11 |
| Open beeches, six scans | -2 | 15 | 18 |
| New beech, forest | 18 | 25 | 4 |
| Today's beech, forest | 27 | 29 | 1 |
| Plane, before and after its climb | 18, 14 | 22, 19 | 5, 6 |

The plane's scans show the same: low shoots at -3 to 5 ([#553](https://github.com/DanielKillenberger/telperion/pull/553)). One fault, two species.

- **The rows cannot part them.** 60 settings drawn at random over the whole range of 29 rows: low and high go together at .97 in the open and .93 in the forest. High less low is 3 degrees in the middle, 7 at the best tenth.
- **A shoot keeps the tilt it was born with.** Followed from birth to 100 years, thin shoots moved by 0 to 4 degrees, though the light on them fell by a third to two thirds. On today's beech most of them are over 50 years old.
- **At birth, low and high read almost the same.** The aim goes by the shoot's age in development, which a side shoot inherits from its bearer. The old trunk hands the same age to its top as to its foot.

Two cures tried, nine seeds each, high less low:

| | Open | Forest |
|---|---|---|
| Aim rises with the light at the tip, strong turning | 2 to **11** | -2 to 1 |
| The same on the new beech, aim made level | 0 to 4 | 0 to 1 |
| Wood gives three times as much over the years (`creepRatio`) | -4 to 5, seeds from -18 to 22 | 3 to 13, seeds from -24 to 28 |
| The same on the plane | 5 to 6, 6 to 5 | |

The first has a source: in beech crowns the angle of branches rises with the light ([Fleck and others 2003](https://doi.org/10.1093/treephys/23.9.577), abstract only), and young beeches in shade grow level and turn up when the canopy opens ([Collet and others 2011](https://doi.org/10.1093/aob/mcr058), abstract only). My reading of why it does so little: our low shoots grew while they stood in fair light at the crown's edge (.4 to .6 of full light on the beeches) and were shaded later, when nothing turns them any more. **So the missing piece looks like shaded shoots that turn level after they are born. That is a guess and was not tried.** No rule is proposed.

## Why each cure fell

- **Aim by light.** On today's rows shoots turn by .05 to .5 radians a metre, too weak to follow any aim in half a metre; the first try, four seeds, showed nothing for that reason. With `tropism` and `tropismHi` at 1.6 and a level aim, 2 radians more aim for full light than for none gave 11 in the open, every seed 7 or more. In the forest the same setting gave 1. On the new beech, with a level aim, 4 and 1.
- **More creep.** Three seeds had shown 13 and 20, close to real. Nine seeds took it back: the middle rose in the forest at three times the creep and fell again at five times (4), and single seeds lie 50 degrees apart. No measured figure for the creep of living limbs was found either.
- **Less stiff wood, or no righting by reaction wood**, three seeds only: both lower all shoots, low and high alike.

## How it was measured

Today's beech is `european-beech` with only `neighbourCloseness` set (0 open, .968 forest); the new beech is `new-beech.json`. Trees of 100 years, the plane 61. The 60 settings: each row even over its whole search range, one seed each, read from the tree's own wood. The scans were read from points; our own trees read from points and from wood agree within about 5 degrees here. Scripts: `wide.py`, `follow.py`, `steep.py`, `creep.py`.
