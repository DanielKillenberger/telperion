# Trees climb towards scans: result

**The climbed plane below is refused.** Its numbers rose and the tree got worse. Drawn in full leaf it is a thicket: a half-metre cube of its crown holds wood in 29 to 35 of its 10 cm cells, where the scanned planes hold 17 to 18 and today's plane 19 to 23. It has six times today's wood and no figure looked at that. The figure is now part of the search ([measure.py](measure.py), `filled`), and no result is called one before it was seen in leaf in the normal renderer. The next climb, with that figure and a limit on winding, is being read; the rest of this page describes the refused one.

Point clouds: Yazdi et al. 2024, see [SOURCES.md](SOURCES.md) for credit and licence. No shipped preset or start changed; the rows below are proposed.

## How it is judged

- **Gap.** Each figure's distance between our set and the scans, over how far the scans spread; then the mean over families of figures. A tree set that is as varied as the scans and lies among them scores what one half of the scans scores against the other. That is the finish line, not 0.
- **Halves.** The scans were halved before the first look. The search saw one half. Everything below is against the other half, at seeds 11 to 19, all nine, which no search used, with our trees read as points like a scan.
- **Size.** The scans have no age. Two bands by trunk at 1.3 m; one set of rows has to serve both, and the age for each band is found with it.
- **Neighbours.** Only trees with no other scanned tree within 10 m, so ours grow in the open.
- **Pruning.** City trees lose their low limbs to clearance. The lowest limb and the crown's lowest fifth are shown and carry no weight.
- **What counts.** A figure counts only if the reader gives it back from the points of our own trees, for nine trees from three sets of rows. Of 44 figures 16 count for the young band and 18 for the grown one. The rest are shown.

## London plane

![Grown planes: unseen scans, before, after](plane-grown.jpg)

![Young planes: unseen scans, before, after](plane-young.jpg)

Rows of each picture: five unseen scans, the shipped start, the climbed rows. Taken in the order of the split and of the seeds, one scale, one side.

| Against unseen trees | Before | After | Real trees |
|---|---|---|---|
| Grown, trunk 50 to 95 cm: gap | 0.93 | **0.63** | 0.47 |
| each tree alone, middle | 1.01 | 0.77 | 0.76 |
| height, middle | 14.2 m | 20.0 m | 20.5 m |
| without height and trunk: gap | 0.70 | 0.57 | 0.42 |
| Young, trunk 30 to 46 cm: gap | 0.96 | **0.87** | 0.62 |
| each tree alone, middle | 1.27 | 1.12 | 1.00 |
| height, middle | 9.8 m | 14.5 m | 15.8 m |
| without height and trunk: gap | 0.61 | 0.66 | 0.48 |

Grown, each seed before: 1.03 0.89 1.42 0.88 1.06 1.16 0.96 0.96 1.01; after: 0.76 0.76 0.94 0.84 0.88 0.77 0.75 0.83 0.72.
Young, each seed before: 1.27 1.04 1.28 1.07 1.35 1.28 1.14 1.14 1.31; after: 1.19 0.86 1.06 0.99 1.25 1.12 1.12 1.17 0.82.

**By eye.** The grown plane is clearly better: as tall as a real one at the same trunk, broad, round, on an upright trunk. The young plane is taller and no better in shape: real ones are cones round one leader, ours are uneven heaps. Its better number is its height alone.

**What the climb changed.** Rows in [plane.rows.json](plane.rows.json). The large moves: fewer but longer shoots (`shootMaxM` 0.95 to 1.98, `branchReadiness` 2.4 to 5.2), a leader that keeps its lead (`apicalControl` 0.52 to 0.68, `sympodialAbort` 0.13 to 0), limbs that keep growing into the crown's edge (`apicalRelax` 0.34 to 0.87), lower limbs favoured (`basitony` 0 to 0.21, `acrotonyStart` 0.54 to 0.03), stronger rise (`tropism` 0.63 to 1.33).

**What no row reached.**

- *Shoots that hang low and stand high.* Real shoots of 1 to 2.5 m in the lower crown lie level or hang, middle -3 to 5 degrees; ours rise 17 to 19, before and after. In the upper crown a tenth of the real ones stand steeper than 65 degrees, ours reach 53 to 56. The rows that turn shoots (`tropism`, `twigDroopLo`, `twigDroopHi`, `shootOrthotropy`, `boughUpturn`) were free in every climb and this gap never closed.
- *A young crown that is a cone.* The crown's sides differ more than a real young tree's (narrow over wide 0.75 against 0.82 to 0.87), and the pictures show heaps where real trees taper. No figure asks for taper as such.
- *The crown's upper half* is 2 to 5 % of the tree's height too narrow on each side.
- *Straight limbs.* Winding 0.12 to 0.15 against 0.05; before the climb it was right. The reader cannot give winding back from points, so the search did not see it. Part of the rise is paid for height.

**Is a free-standing tree thin like the beech?** No, as far as the reader can tell. Limb over trunk in the lower crown is 0.32 before and after, real 0.37 (the beech: 0.26 against 0.42). Wood on a metre of limb is 15 to 17 m before, 7 to 9 after, real 9 to 14. So the shipped plane is not thin; the climb made it thinner while making it taller. Both figures fail the reader's proof and are signs, not measurements.

**Cost.** A grown tree has 28 to 31 km of wood where it had 5 to 6, six times the nodes, and takes 0.6 s to grow where it took 0.2.

## How it went, and what the figures missed

Five climbs, about two hours. Each fault was found by looking, not by the number:

1. The first gained height with whips, thinning shoots to 3 mm. `primaryRadiusM` is held at the start's value since.
2. The second halved the gap with leaning, one-sided trees: the reader's crown width is blind to both. Two figures were added, the crown's middle off the trunk's foot and its narrow sides over its wide ones.
3. The third and fourth levelled out at 0.65 with crooked trunks. The two wander rows are held at the start's values since. The unseen half had been read once by then; it showed the winding that the picture had shown first.
4. The fifth, with two rows fewer, is the result: 0.63 on the half it was fitted to.

## Not sure

- Row spacing: the nearest unscanned tree is unknown. Growing the fourth climb's trees with `neighbourCloseness` 0.15 moved the gaps from 0.97 to 0.85 and from 0.62 to 0.66, so differences of a tenth are not worth much.
- Names came from street pictures and field visits. All planes stand in one city, on salted, pruned streets.
- The young half that was fitted is taller than the unseen one (17.1 against 15.8 m) for a thinner trunk. Ten trees a half is few.
- Bark, leaves and the tree in leaf were not looked at. Six times the wood means more leaves; a person should look at the plane in leaf before the rows are taken.

## Run it

`fetch.py` gets single clouds, `split.py` halves them, `clouds.py` makes them readable, `climb.py scans | prove | climb | table` and `pictures.py` do the rest with `plane.json`. The exporter is the beech's `beech_wood.rs`, copied to `crates/telperion-core/examples/` for the build and not kept there.
