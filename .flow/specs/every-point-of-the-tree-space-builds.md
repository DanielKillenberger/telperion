---
id: every-point-of-the-tree-space-builds
title: "Every point of the tree space builds"
---

## Goal

The tree space ends only where the machine crashes or the thing is no tree (owner). So every point in it must build. Today a date palm or a beech moved by a hair on one of six rows is refused or keeps pieces of wood of no length, and so are a few trees in a thousand drawn at random.

## Acceptance Criteria

- **R1:** `/canopy/leafletFanSpread`, `/canopy/skirtLength` and `/canopy/leafBaseWidth` on the date palm and `/traits/form/oppositeBranching` on the European beech grow a hair from their edges, with seeds 1 to 12. A test for each, red first (host, 27 Dec 2026).
- **R2:** `/canopy/rachisLength` on the date palm leaves no piece under 0.02 mm; `/traits/form/caulineFrac` on the Norway spruce likewise if it shares the cause (host, 27 Dec 2026).
- **R3:** A kept test sets each row a hair beside the values where rules change, found from the code, in under 60 processor seconds. What it cannot find is written here (host, 27 Dec 2026).
- **R4:** 3,000 random points of the whole space, one seed each; how many are refused, by cause (host, 27 Dec 2026). First once and not kept; since the second count the draw is kept (`tests/random_points.rs`), and a point that ever failed becomes a test (host, 27 Dec 2026).
- **R5:** `[inferred]` The causes R4 finds are mended too where the repair is small, each with a red test.
- **R6:** `[inferred]` No shipped tree changes by anything that can be seen.

## Boundaries

- No limit is raised, no rings are joined in the surface, and no row's range is clamped (host).

## Decision Context

**One rule for a length on its way to nothing.** A piece of wood is laid no shorter than a tenth of a millimetre (`SLIVER_M`, now in `pipeline.rs`), and a leaf base no narrower. How thin a root or twig may taper is another matter, below. It applied to cuts and buds; it now holds in every place that made slivers:

| Row | Where the short wood came from | Now |
|---|---|---|
| `leafletFanSpread`, `skirtLength`, `rachisLength` | a frond's axis has a node at every leaflet, gathered into one point or strung along a frond as good as gone | the axis skips stations closer than that and still ends at its last leaflet |
| `leafBaseWidth` (and `leafBaseLength`, found beside it) | at any width above 0 the round peg jumped to a flat boot of that width | the outline turns from peg to boot by degree, and is all boot at width 1 at the latest; a base without length or breadth is not hung |
| `oppositeBranching` | the twin at a joint, and the last piece of a twig, as short as the row says | both are laid from a tenth of a millimetre on |
| `frondEstablishment` (found by R4) | the soil presses the stem's years together, to micrometres | each year keeps a tenth of a millimetre and stands above the one below |

**A second cause, found by R4: wood in the soil.** Wood that dips below the soil is set onto it (fn-301). What stood on edge there has no area, such as the end cap of a shoot, and the mesh counted that as a fault: five shoots ending in the soil were enough to refuse a tree. Those triangles are still left out of the mesh, but no longer counted. The limit stays as it was for everything else, a trunk's foot on the soil included.

**A shoot has wood, however little it grew.** A side shoot of exactly no length gets no mesh of its own, so a leaf on it has no wood to sit on and the tree is refused; the second count (R4) found one. A shoot that leads its run on made two rings on one spot. Now one line in `limb_wood` lays stems, the next piece of a run and side shoots alike at a tenth of a millimetre at least, along the way they grew (host, 27 Dec 2026: one place for every kind). It also takes away the 5 to 8 short pieces `caulineFrac` showed on the spruce at every value.

Leaving such shoots out was tried first and failed its review (round 4). A shoot without a node of its own borrows its bearer's: its leaves jumped along the bearer's last piece as it crossed the limit, two such shoots at one joint bore the same flower, the walk to a crown's first shoot stopped at it, and its twigs took last year's age.

**The kept test (R3)** is `tests/every_point_grows.rs`. It reads the pipeline's sources, takes for each row the numbers that stand in the same statement (named constants and sums of two included), and grows five young hosts at each and a hair either side. It takes 49 processor seconds on a busy Mac. On the code before this spec it names all five rows, and with the pine's repair undone it names `leafYears at 2.999997`. It misses:

- a limit on a value the code first gives another name;
- a limit made of two rows, or of the tree's own size or age;
- rows asleep on all five hosts, and switches, whole-number rows, rows a species leaves unset, materials, the leaf blade and the supernatural rows;
- wood that reaches beyond 512 m, where the mesh's 32-bit places are 0.06 mm apart. A date palm with a frond of 1,000 m builds and leaves out 11 triangles.

**Random points (R4).** Every row was drawn evenly over its whole range, except that a range reaching past four times the largest shipped value was cut there, and that a group of rows whose values contradict each other was drawn again. Ages 1 to 40. A second 3,000 were drawn within the shipped trees' values and half their spread beyond.

| 3,000 points each, one seed | Whole space | Near the shipped trees |
|---|---|---|
| Refused before | 4 | 5 |
| of them: wood set onto the soil | 3 | 5 |
| of them: stem pressed to micrometres (`foliage surface contact projection missed`) | 1 | 0 |
| Refused now | 0 | 0 |

The slowest tree took 170 s on one thread beside other work, the largest 2.5 GB; none stopped or crashed. More than half of the whole space's points (1,609) are trees of under 100 nodes, so that count says less about large trees than the second does.

**Thickness on its way to nothing.** Twelve of the 3,000 leave out 1 to 33 triangles. In five of them these are root tips 0.026 to 0.045 mm thick, 47 to 93 m out, where a 32-bit place no longer holds their outline; in seven they are tips and twigs under 0.002 mm. Such wood stays (host, 27 Dec 2026). What it leaves out no longer counts towards the refusal where the wood is under 0.1 mm thick (`SLIVER_M`), so no number of thin tips refuses a tree. A triangle is judged by the one ring that gives it its edge, so thick wood that collapses beside thin wood still counts (review, round 1). The host named a thousandth of a millimetre; that would have left out the five trees with the far root tips.

**The second count (R4), after the review.** The first count's draw was not kept, so other points were drawn, by the same rule; the four refused above cannot be tried again. Of 3,000 one was refused, number 1604, on this branch as on the code before it: the side shoot of no length above. With the rule for every shoot all 3,000 grow. Of 1,000 near the shipped trees 998 grow, the slowest in 27 s; none is refused, but two (numbers 299 and 930) were not done after 15 minutes. They were stopped, so nobody knows that they grow. The code before this branch does not finish them within a minute either. The one looked into, 299, spends its time in `Curve::prepare_fillets`, which inserts each table into the middle of a sorted list; that is left for a spec of its own.

Anyone can draw the same points again by their numbers (`tests/random_points.rs`), as long as no row or range changes. The count runs by hand, not in GitHub's tests: the 3,000 take about 6 minutes on four threads.

**Shipped trees (R6).** The first repairs moved a few nodes of four trees: the foot of the date palm's stem and the leaf bases along its trunk by up to 0.022 mm, less with height. The Japanese maple lost 1 to 6 pieces of twig under 0.1 mm, the ordinary tree and Telperion one at one seed of seven. The rule for every shoot then moves up to 80 nodes of a tree (the Japanese maple's, of 100,000), by up to 0.1 mm, and by up to 0.3 mm on Laurelin and Telperion, whose own scale is larger. That was measured on all twelve at three seeds, their own, 1 and 2, against the first repairs: no tree loses a node, two gain one to three, and the beech and the date palm keep every one in place. The places of leaves were not measured.

**A boot between peg and lattice.** The date palm was drawn at widths 0, 0.05, 0.1, 0.3, 0.6 and 0.805. The peg gets smaller up to about 0.1 and grows into the boot from there. It never jumps, but it is not steadily larger. That is known and stays (host, 27 Dec 2026). A date palm of 5 years changes slightly; from 6 years on it is as before.

**A peg is a boot seen from far behind.** A boot widens outward, since it is an angle round the stem's axis. A peg must not: on a thin stem it would grow many times as broad as it is. So its outline is centred 32 times its reach behind the stem, less the more it is packed, and widens by under 4 %. That needs no second shape and no change in the shaders. A peg also keeps every pitch, since the 15 degrees a boot is held clear of the axis come in by degree too (review, round 1). Its outline stands square to the way it points, where a boot's lies on the bark; along the stem it would else be a flat sheet (review, round 2).

**Round pegs far away stay too broad (review, round 2; declined, host, 27 Dec 2026).** The far wood takes an upper bound for the girth of a base, up to 41 % above that of a round peg. It already does so for every flat boot, and no shipped palm has round pegs. The exact girth would change the date palm in the distance.

**A grown tree stored by another version (review, round 2; declined).** A palm with round pegs grown by an older version and clothed again by this one would get a second set of bases. Nothing keeps a grown tree across versions. What is saved is parameters: `params::saved::open` returns a `Family`, and the browser package, Studio's saved Looks and the native session all start from those and grow the tree again. `executor::expand`, which takes a grown tree, is called only by tests.

## Open Questions

None.
