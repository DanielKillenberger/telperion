# Result: a test pays only for what it checks

27 Dec 2026, on a4ed29711. Native build, `ci` profile, one thread. Instructions repeat to 0.1 %.

What `mesh::drawn` saves over `mesh::build`, and how far the tree's box moves:

| Tree | Million instructions | Change | Box moves at most |
|---|---|---|---|
| Ordinary, 40 (most tests' tree) | 1,076 → 682 | −37 % | 0.1 mm |
| Norway spruce, 30 | 2,979 → 1,933 | −35 % | 0.4 mm |
| Oregon white oak, 60 | 3,190 → 1,876 | −41 % | 4.8 mm |
| European beech, 30 | 2,328 → 1,323 | −43 % | 0.1 mm |
| Yoshino cherry, 30 | 1,895 → 1,454 | −23 % | 0.2 mm |
| Date palm, 30 | 924 → 586 | −37 % | 12 cm |

**Calls that keep the wood because it is read:** `bark_depth`, `bark_structure_colour`, `person_frame`, `generation_digest` and `burls` in the crown-release gallery whole; in `bark_detail`, `bark_resolution`, `colour_cavity` and `smooth_bark` only the builds whose wood is hashed or walked.

**Calls that keep `mesh::build` for another reason:** the refusal in `conformance`, which checks that function's error and builds nothing; the headless film path and `leaf_share` (see the spec).

**The yearly carbon check, tried and dropped.** Nine builds without it had the same digests and took 0.0 to 0.3 % fewer instructions (spruce forest model 10,092 → 10,083 million; date palm 4,257 → 4,243).

**Not measured:** the processor seconds of the gate's drawing half and the renderer module's size.
