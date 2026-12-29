# Why a tall beech stops adding leaf

29 Dec 2026. Measured in the throwaway build, no rule and no product code. It closes the question left open in [SPACE.md](SPACE.md).

**The sharing refuses the shoots, because the carbon goes into wood: a new square metre of leaf on a tall tree costs about thirty times its own carbon in new sapwood down to the root, and by 100 years two thirds of the growth money only replaces worn-out rings.**

This is no plain fault. The rows that set it exist: `leafPerSapwoodLo` and `leafPerSapwoodHi` (.331 m² of leaf a cm² of sapwood) and `sapwoodRingsLo` and `sapwoodRingsHi` (50 rings). They are measured wood traits and move only with a source.

## Which step refuses a tip

Living side tips, all of them, a year. "Tall" is the wood rising to .96 of the height with both changes of SPACE.md; "0.6" is the wood that feeds the tree. Middle of three trees (4, 104, 504).

| | Tall, 60 y | Tall, 100 y | 0.6, 60 y | 0.6, 100 y |
|---|---|---|---|---|
| Living side tips | 86 | 76 | 154 | 170 |
| No bud, too old, or possible length under the minimum | 0 | 0 | 0 | 0 |
| Refused in the sharing: its share is under 1 cm | .36 | .51 | .31 | .63 |
| Grow | .64 | .49 | .69 | .37 |
| Possible length, cm | 31 | 21 | 24 | 10 |
| Length given, middle tip, cm | 3.4 | 1.0 | 3.4 | 0.7 |

- **Every refusal is the sharing.** One scale for all tips is turned down until the wood they need is paid for. It stands at .06 to .22. A share under 1 cm is dropped.
- **It drops the weak ones.** Tips that get nothing are 6 to 10 years old, almost all of the second order or higher, with a vigour of about .1. Those that grow are mostly one year old and three to six times as vigorous.
- Nothing is rounded to whole internodes. Tips that are too old or too dark die earlier, at the turn of the year, and are not in this table.

## What the money buys

kg of carbon a year.

| | Tall, 60 y | Tall, 100 y | 0.6, 60 y | 0.6, 100 y |
|---|---|---|---|---|
| **To grow with** | **11.1** | **9.9** | **28.4** | **29.8** |
| Leaf and fine twigs | .7 | .3 | 1.2 | .6 |
| Wood that replaces worn-out rings | 3.7 | 6.6 | 9.4 | 20.1 |
| **Left for the wood of more leaf** | **6.7** | **3.0** | **17.8** | **9.1** |

- **More leaf needs a pipe all the way down.** On a 27 m path a square metre of leaf needs about 2.5 kg, up to 3.6, against .085 kg for itself.
- **Bending is not the cause in the thin tree.** Without weight and wind it would lay down 9.42 of its 9.44 kg of wood all the same. In the thick tree a third of the wood is there for bending.
- **One probe.** With 100 rings for 50, in the wood of 0.6, the leaf at 100 years rises by 7 % (295 to 317 m²) and the tree by 2 m, and the trunk is 2 cm thinner. It is not a cure.

## Correction

SPACE.md, the report on it and the private page said that only one side tip in ten to twenty grows. That was wrong: the script counted dead tips too. About half of the living ones grow. The rest of SPACE.md does not use the count.

## Weak points

- "Worn-out rings" is worked out from the books, not logged: sapwood over 50 years, with coarse roots and the cost of growth. Sapwood itself is read back from its upkeep at the engine's default rate.
- I did not find how many rings a beech's sapwood has, nor check .331 against a source: one search, no number.
- Conduits widen towards the foot of a tall tree, so each cm² there may carry more leaf than our pipes do. Whether the engine should know that is a question for wood traits and all species, not for this beech.
- Three trees, two woods, one species.

Scripts: [tipwhy.py](tipwhy.py), [rings.py](rings.py); [tips_patch.py](tips_patch.py) adds the trace to the build of [space-trial.diff](space-trial.diff).
