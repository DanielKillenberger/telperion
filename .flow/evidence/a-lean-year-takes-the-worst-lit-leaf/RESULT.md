# A lean year takes the worst lit leaf first

Base: `93ef92f62`. Set by the host on 27 Dec 2026: in a lean year a plant sheds
the leaves that cost more than they earn, the most shaded first, and stops when
what is left pays for itself. No new row, no branch per species, and no source
is claimed for the order beyond the light each shoot already has.

## Why the year took everything

1. A lean year dropped only whole limbs and never the last stem, whose own
   leaves could not fall by themselves. When only that stem was left and it
   still fell short, every leaf went at once and the plant was dead.
2. At the turn of the year a fallen shoot is renewed only if it pays in the
   shade of all the others. In a dense clump none does, so none was renewed: the
   plant stood bare, though alive and sometimes with a large reserve.

Now such a plant drops whole leafy shoots, darkest first, and is lit and
summed again until its year closes and some leaf outlasts it.
Whether every leaf would go is not guessed: a copy of the plant takes the year's
turn, unless one bearer already settles it. A plant that keeps or is to renew a
leaf at the turn is left as it was.

## Counts

Random points of the tree space: blends of three presets with 0, 3 or 10 rows
set at random. Four seeds each, today's seedling. A plant is stunted when it is
lower than 0.75 of the same point started from the old half-metre seedling.

| Points | Stunted at 19 | Stunted at 40 | Leafless at 19 | Leafless at 40 |
|---|---|---|---|---|
| 200 blends | 3 -> 2 | 2 -> 1 | 0 -> 0 | 0 -> 0 |
| 195, 3 rows | 14 -> 11 | 12 -> 9 | 2 -> 0 | 3 -> 1 |
| 180, 10 rows | 28 -> 24 | 27 -> 24 | 9 -> 2 | 11 -> 4 |

Leafless means all four seeds. Single plants that were bare in some year up to
40, of 800 a group with the points left out above: 3 -> 0, 35 -> 7, 132 -> 64.

Points still leafless at 40:

| Point | Why |
|---|---|
| 3 rows, 22 | Not a lean year; see "A third way" |
| 10 rows, 178 | The same; the last shoot left then pays too little for the stem |
| 10 rows, 59 | The same in some seeds; in others one shoot of 9.8 m2 shades itself |
| 10 rows, 1 | A shoot holds 3.9 m2 of leaf on a stem of 7 cm; a year's carbon after upkeep does not build one |
| 10 rows, 187 | A shoot holds 0.03 m2 of leaf; a single one does not pay for the stem below it |

## A third way to lose every leaf (not changed here)

The main stem is taken from the highest tip downwards. When the tip of a bare
stem droops below its own last bend, it is no longer main, its rosette loses its
room (`rosetteLeafCap`) and falls, though it earns well: point 22 went from 37
shoots to 1 in one year at six times their cost. A trial that follows the stem on
to its tip left the shipped trees identical, changed 0, 6 and 15 points and
brought point 22 to 115 m2 of leaf; point 178 stays leafless.

## Shipped presets

All 12, four seeds, at 19, 40 and 80 years: height and leaf area are identical to
the last bit.

## Checks

- Core library: 972 pass. The 6 that fail are those that fail on the base.
- Core integration: 18 of 22 suites pass; the 4 red ones are red on the base.
- Not run: browser, node, the drawing half of the gate, a timing.

## Review

Two rounds on the change's own diff: three findings, all fixed, then none.

Left as it is:

- The search tries fewer shoots by quarters, then halves the gap. More shoots are
  not always worse, so it need not find the largest crown that would hold.
- Leaves go in whole shoots; where one holds many square metres that is coarse.
- After the turn, a short year may still renew fewer shoots than were wanted, and
  shoots newly opened in the same year are not foreseen.
- Each try lights the whole plant again. Shipped trees never get there.
- No test makes only the second light build fail, so the restored leaf peaks are
  covered by reading alone.
