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

## The main stem runs to its tip

A third way to lose every leaf was no lean year. The main stem was taken from the
highest tip downwards. When the tip of a bare stem drooped below its own last
bend it was no longer main, its rosette lost its room (`rosetteLeafCap`) and fell,
though it earned well: 3-row point 22 went from 37 shoots to 1 in one year at six
times their cost. The main stem now runs on from the highest tip to its axis' own end: along each
bud's own next piece, and where a cut ended the axis along the sprout that repeats
it.

Its own commit, counted again on the final code: 0, 6 and 15 points change.

| Points | Stunted at 19 | Stunted at 40 | Leafless at 19 | Leafless at 40 |
|---|---|---|---|---|
| 200 blends | 2 | 1 | 0 | 0 |
| 195, 3 rows | 11 | 9 | 0 | 0 |
| 180, 10 rows | 24 | 24 | 2 | 3 |

Single plants bare in some year up to 40, of 800 a group: 0, 3, 62.
Point 22 carries 115 m2 of leaf at 40 years, 10-row point 59 100 m2.

Points still leafless at 40, all of the 10-row group:

| Point | Why |
|---|---|
| 1 | A shoot holds 3.9 m2 of leaf on a stem of 7 cm; a year's carbon after upkeep does not build one |
| 187 | A shoot holds 0.03 m2 of leaf; a single one does not pay for the stem below it |
| 178 | The bud at the end of its unbranched stem dies about year 21, and nothing else has room for leaves; why the bud ends was not traced |

## Shipped presets

All 12, four seeds, at 19, 40 and 80 years: height and leaf area are identical to
the last bit.

## Checks

- Core library: 974 pass. The 6 that fail are those that fail on the base.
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
- After a cut, an heir that stands far out on a side limb of the cut stem is joined
  only when it is the highest or on the highest one's own axis.
- The main stem's review: three rounds, three findings fixed. A fourth is declined, which the
  reviewer accepted: from year
  65,536 on a bud's lineage is not recognised, because the year of birth is kept in 16 bits.
  The leaves' ages are read from the same 16 bits, so such a tree is broken before this rule
  is asked; it needs a wider year in the store, not a change here.
