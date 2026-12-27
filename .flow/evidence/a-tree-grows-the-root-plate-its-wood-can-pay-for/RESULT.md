# A tree grows the root plate its wood can pay for: result

27 Dec 2026, MacBook, code of `07241b242` against base `76bb163f6`. No tree is refused for its root plate any more.

## Refusals on the 30,000 points, first try

| Outcome | A before | A after | B before | B after |
|---|---|---|---|---|
| **Root plate over its wood** | **1,562** | **0** | **3,810** | **0** |
| Grown | 20,918 | 22,482 | 1,997 | 5,805 |
| Leaf brightness range | 1,063 | 1,063 | 0 | 0 |
| Over 1,900 MB (the count's limit) | 414 | 414 | 82 | 85 |
| Over 40 s (the count's limit) | 31 | 29 | 46 | 42 |
| Triangles collapsed in float32 | 12 | 12 | 63 | 64 |
| Old wood bud without bark contact | 0 | 0 | 2 | 3 |
| Foliage surface contact missed | 0 | 0 | 0 | 1 |

A is 24,000 points round nine known species, B 6,000 points with every number by itself. Before is the count of 27 Dec at `7bec85e9a`; the generator did not change from there to the base. B's before is its first try; the count then redrew the roots up to 60 times, which left 575.

Of the 5,372 points once refused, 5,367 grow. Five fail for another reason: B1937, B2633 and B4701 over 40 s, B1161 foliage contact, B1282 old wood bud. Eleven other points moved between the 40 s limit and another outcome, which depends on how busy the machine is.

**What grows is mostly no tree.** Usable by the count's rule (2 m, a trunk at breast height, leaves): 0 of A's 1,562 and 1 of B's 3,805 (B5501). A's are mixes with the palm: stumps, mostly under half a metre, or fronds without a trunk. The count of kinds of tree stays as it was. The middle tree gets 8 % (A) and 4 % (B) of the plate it asked for.

## Criteria

- **R1:** `points_once_refused_for_their_plate_grow_inside_their_wood`, twelve refused points of A, numbers rounded to five digits. Red in `aacd441f8` (all twelve refused on the base), green after. Each spends 99 to 100 % of `coarseRootRatio` times the stem's wood. Fronds join after the roots and are not counted.
- **R2:** every eighth point grown by both builds: 2,876 grew in both, 0 differ in any node, root, wood vertex or leaf. `retire_bit_identity` holds the 12 presets. The other trees rest on the code: what they pass through was only folded into one helper.
- **R3:** `the_plate_gives_way_without_a_jump` walks the wood (4,000 steps) and the plate asked for (2,000) across the old refusal; plate, every collar and volume move under 0.2 % a step. `the_plate_passes_stations_and_forks_of_the_plan_without_a_jump` walks the girth.
- **R4:** the size got is written into `RootCollar`, which the trunk's ribs, the flare, the rings, the curve and the GPU tables read. `Tree::root_plate` reads it back. The measures say `root_plate` with `strives_for` and `short_by`; `tune` reports both the plate and the shortfall, Studio's check does not show them. Two places read the asked plate and stay: `aerial.rs`, whose floor is then what the tree got (comment there), and the landscape's slope rule, which changes the input before growth.
- **R5:** refusal and text are gone. `coarseRootRatio` 0 gives no roots: stated in the parameter's text, tested in `a_tree_without_wood_for_roots_has_none`.
- **R6:** the table.
- **R7:** `feet.jpg`, `whole.jpg`: 14 trees and 4 refused points as drawn. Looked at: the 14 have a tree's foot, a plain flare without visible roots. The spruce's is partly behind branches. The four odd ones have no foot to judge. The 14 are known species and mixes given `coarseRootRatio` 0.002, all refused on the base, because the count's own refused points hold no such trees.

## What was tried

The first version thinned the last step's roots as they stood. On the cherry the plate fell from 0.24 to 0.08 with more wood: a station of the root's plan had entered a root 0.1 mm long and multiplied its volume. The plate now rests on bare collars without station or fork.

## The old border, measured and repaired

27 Dec 2026, omarchy, after the merge with `087aa58b9`. Eight species, ages 10, 25 and 50, ten seeds each: 240 trees, each brought to its own old border through `coarseRootRatio`, then again with six stouter trunks each (1 to 3 times as thick), and all of it with `forking` at 3. The foot's outline is what stands over the soil.

| At the old border | Trees | Volume dropped, before | Outline moved over 1 cm, before | Volume dropped, now | Outline moved, now |
|---|---|---|---|---|---|
| As grown | 240 | 0 | 1 (4 cm) | 0 | 0 |
| Stouter trunks | 1,440 | 7 (11 to 60 %) | 16 (up to 1.26 m) | 0 | 3 (up to 1.2 m) |
| Stouter, `forking` 3 | 1,440 | 9 (up to 61 %) | 16 (up to 18 cm) | 0 | 2 (up to 4 cm) |

A drop is more than 0.1 %. It came where a station of the root's plan lay within the last 0.1 mm of root: that root holds twice the wood of a bare collar. It was visible, so it is repaired: the whole root, forks too, draws in to the bare collar by degree (`drawn_in`). Below the old border the roots now use at least 99.98 % of the wood. Nothing above it changes. `the_last_short_root_goes_without_a_jump` walks a willow with such a station (54 % of the wood used before) and two with thick trunks that have overgrown their forks.

The recount above was made before this repair and not repeated; its points are on the MacBook. The repair acts only between the old border and the bare collars. Twelve trees with such a station or overgrown forks and three without, meshed at 13 amounts of wood each (195 meshes, 134 inside that range), were all built.

## Weak points

- Reach gives way before the plate, as before this change. So a tree that misses its plate by 1 % already shows no roots on the ground.
- Where a root's plan has a station just past the collar, its reach can still change at once with the volume unchanged: 3 of 1,440 stout trunks at the old border, by 3 cm, 4 cm and 1.2 m. The law that shortens the reach does this and is older than this change; trees that grow today depend on it, so it stays (R2).
- Between a `reach` of 1e-9 and 1e-8 collar radii, two nanometres of root, the plate a tree gets can jump by a third: there a double no longer tells the root's end from its collar. Left, since no tree or dial comes near it, and `reach` at zero has always switched the roots off.
- `most` halves 16 times, so a plate is exact to about 0.005 % of the size asked for, and coarser for a tiny share. Below about 1.5e-5 of the size a tree gets no root.
- `PARAMETERS_REVISION` moved, because two parameter texts did. A Studio page open across a release must reload before it publishes to the library.

## Checks

`cargo test --profile ci`: core `roots::`, `species_metrics`, `catalogue::tests`, crown, shoot and drawn pins, `parenchyma` (74 passed), `generation_limit_guard`, `parameter_reference`, `catalogue_identity`, `retire_bit_identity`, all of `telperion-tune`, render `compile_size` and `every_shader_parses_and_validates`. `cargo fmt --check` clean. `cargo clippy` stops on two errors that the base has (`traits_form.rs:92`, `mirror.rs:144`); with those let through, nothing is on a changed line. Not run: the full gate and its drawing half, the node suite and the Wasm preset table (no `node_modules` here), the live browser.

Recount: `~/.cache/telperion-root-plate/` on the MacBook (`recount.py`, `table.py`, `recount-new.jsonl`, `recount-base.jsonl`).
