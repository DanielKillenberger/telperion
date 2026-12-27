# Every point of the tree space builds: result

27 Dec 2026. The spec holds what was found and changed, with its counts. This page adds what was checked on Linux, where the wood of large trees is meshed by several threads. That code changed on a Mac, which does not compile it.

**Threads against one thread, twelve shipped trees, own age and seed, 8 threads: equal bit for bit.** Every number of the wood mesh was compared, through the package's own path. No triangle was left out on any of them.

| Trees | How they were meshed |
|---|---|
| Norway spruce, Scots pine, Japanese maple, European beech, silver birch, weeping willow, Yoshino cherry, Telperion, Laurelin | both steps, rings and triangles, stayed on the threads |
| Ordinary, Oregon white oak, date palm (311,000 to 464,000 vertices) | too small for the threads, so on one; forced onto them, they are the same too |

A first comparison was void: it counted threads where none could be seen and compared two threaded meshes. The table is from the second, which saw the threads start. It was run again, with the same outcome, after wood under 0.1 mm stopped counting as a fault.

**Wood in the soil goes back to one thread.** Its flat triangles are left out, which moves the places of all that follow, and the threads write to places fixed beforehand. They notice and hand the tree over. Kept test: `wood_in_the_soil_is_left_to_the_serial_step`. Such a tree costs the time of the attempt on top; that time was not measured.

**One more reader of a shoot too short to draw.** Such a shoot has no node of its own. Leaves that grow directly on a stem (`/canopy/caulineStemShare`, 0 on every shipped tree) would have been lost on one, where they belong at the end of its run. No tree was found that does it: none of 441 builds with that row at a half or more, though 60 such shoots stood in the 63 of full age. The line is mended without a test that fails first, and no pin moved. Such leaves stand along the last piece of the run, not exactly at its end.

**After the review.** Three reviewers read the whole branch. Their faults that could show each have a test that fails on the code before: thick wood that collapsed beside thin wood was not counted, nor was a trunk's lost foot; a mesh with a cap on its sides could ask the wrong run and stop with an index error; a peg lost its pitch near the axis, widened outward, stood as a flat sheet along the stem and got a second set of bases when a tree was read back without its outlines; a palm of very slow establishment folded back into the ground; a broad peg never became its cell. Two more are mended without such a test: joints that would have changed their number where a shoot fades to nothing, and a socket measured again at fewer sides than it was drawn from. All twelve shipped trees' pins stayed as they were.

**The second count.** The random points were drawn again after the review, by their numbers this time (`tests/random_points.rs`). One of 3,000 was refused, number 1604, on this branch and on the code before it: leaves on a side shoot of exactly no length. The rule that leaves out a shoot too short to draw now holds for every kind of shoot. After it: all 3,000 grow. Near the shipped trees 998 of 1,000 grow; the other two were stopped after 15 minutes, neither grown nor refused. Kept tests, red before: `a_random_tree_with_a_side_shoot_of_no_length_grows`, that point shrunk to 63 rows, and `a_side_shoot_of_no_length_is_no_wood`. The other tests of that file used to pass over side shoots; they no longer do.
