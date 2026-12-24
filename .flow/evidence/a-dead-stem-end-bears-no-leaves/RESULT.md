# A dead stem end bears no leaves: result

24 Dec 2026. Measured on the fix against master `08cd9f7c7`, on a MacBook. "Before" is that master.

## R1: the foot tufts sat on dead buds

Unchanged code, red frangipani at 10 and 31 years, seeds 3, 103, 303 and 903, with its old rows and with the new ones: every tuft at the foot (0.16 to 0.6 m) sat on a dead bud, and every dead stem end bore a tuft. Most dead ends are not dead stems. The leading path went on through a side bud, and the old tip's bud was handed on.

`a_dead_stem_end_bears_no_tuft`, `a_cut_cane_bears_no_tuft` and `a_dead_palm_keeps_its_leaf_bases_and_grows_nothing_new` fail on master at stem ends 7.55, 0.19 and 1.52 m up. They pass with the fix.

## R2: one rule

`convert.rs` asks one question of every tip: does its bud live, or is its shoot still opening, and was it not cut away? A branch tip that says yes joins `branch_crowns`; a stem tip that says no joins `ended`, and `crowns` drops it. No parameter was added and nothing stored changed. A cut leading stem already lost its tuft and is unchanged. A cut cane beside it used to keep one and now loses it too, which departs from the letter of R3 ("a cut stem … unchanged").

## R3 and the survey

495 builds: all 200 library species at their sold age, the tufted ones at more ages and seeds, the 12 presets, and the date palm to 300 years.

- 417 are byte-identical, among them every palm with one living stem and every species without tufts.
- 78 differ. All are tufted species, and all lost the tuft of a dead stem end.
- In 77 of the 78 the wood is identical. The other is below.
- Two species files (55 and 180) are refused at 5 years, with the same message before and after.

Leaf count changes over 1 % at the sold seed and age:

| Species | Before | After | Change |
|---|---|---|---|
| Socotra dragon blood tree (seed 6, 120 years) | 16,518 | 15,222 | -7.8 % |
| Quiver tree (seed 6, 80 years) | 9,779 | 8,829 | -9.7 % |

Over 1 % only at other seeds or ages: Joshua tree (seed 209, 12 years, -7.7 %), Tahitian screwpine (seed 10, 55 years, -3.7 %), red frangipani (about -1 to -6 %).

The Mediterranean dwarf fan palm grows several stems. At seed 205, 5 years, one is dead and lost its fronds with their stalks (352 to 264 leaves); its living stems keep theirs. At its sold seed and age it is identical.

## R4: what a dead stem keeps

- Leaf bases are wood. They stay, and later years neither move them nor add one.
- Living fronds go.
- The skirt of dead fronds goes too. Only a living crown renews it, and the tree records no year of death, so a kept skirt would go on growing. Cut stems and dead branch tips already lose theirs.

## R5: through the year

Nothing dies within a season, because the tree's state changes only at whole years. Two steps remain. Stem ends now share both with branch tips.

1. **Spring.** When the new shoots open, the crown passes from the old end to its continuation. A continuation that gets no share of leaves loses the tuft in one step. Counted over 12 seeds, years 2 to 40, after the fix. On master the branch tips have the same numbers and the stem ends have 0:

| Species | Stem ends that lose the tuft | Branch tips that lose it |
|---|---|---|
| Red frangipani | 15 of 522 | 11,576 of 73,376 |
| Socotra dragon blood tree | 31 of 576 | 23,957 of 53,830 |
| Quiver tree | 41 of 539 | 12,646 of 33,290 |
| Joshua tree | 0 of 473 | 76 of 1,599 |
| Tahitian screwpine | 1 of 457 | 606 of 4,912 |

2. **The turn of the year.** A stem that really dies loses its tuft there at once. The extreme is Tahitian screwpine seed 210, where the whole tree is dead at year 12: 72 leaves to 0.

`90-year.jpg` shows red frangipani seed 3 through its 23rd year:

| Age | 22 | 22.65 | 22.72 | 23 |
|---|---|---|---|---|
| Leaves before | 5,160 | 4,824 | 4,512 | 5,112 |
| Leaves after | 5,088 | 4,752 | 4,416 | 5,016 |

The spring step of the whole tree, between 22.65 and 22.72, is 312 leaves before and 336 after.

## R6: the pictures

Every sheet was looked at. Same seed and camera before and after.

- `90-foot-*`, `90-whole-*` (seeds 3, 103, 303): the foot is bare. Some flower clusters still stand on leafless ends, as before.
- `172` (California fan palm) and `168` (date palm): pixel-identical.
- `61-photo` and `63-photo`: the two trees that lose most, whole, near and at a dead end, beside real trees. Each has two dead stem ends.
  - **No new holes** from the front, back, above or below.
  - **No cut stubs.** The dragon blood tree's inner dead end is a point on a thick limb that goes on growing; the tuft used to stand straight out of its bark. At both outer ends the fork's living side shoots carry the leaves.
  - **Neither looks worse.** The lone dense ball at the edge of each crown is gone. In the photographs the forks are bare and the leaves stand at the living tips.
  - Real trees carry a dense rosette at every living tip, and these two models carry thin ones. That was so before and is a matter of their values.
- `64`, `177`, `179-10`: the other species over 1 %, at the seeds and ages above.

Photographs, Wikimedia Commons: [Dracaena cinnabari (34924435216)](https://commons.wikimedia.org/wiki/File:Dracaena_cinnabari_(34924435216).jpg) and [Under the Dragon Tree](https://commons.wikimedia.org/wiki/File:Under_the_Dragon_Tree,_Socotra_Island_(10942399876).jpg), Rod Waddington, CC BY-SA 2.0; [Dragon blood tree (6407169081)](https://commons.wikimedia.org/wiki/File:Dragon_blood_tree_(6407169081).jpg), Gerry & Bonni, CC BY 2.0; [Aloe dichotoma, Keetmanshoop](https://commons.wikimedia.org/wiki/File:Aloe_dichotoma_-Keetmanshoop,_Namibia-21Aug2009-2.jpg), Le Grand Portage, derivative work Fletc, CC BY 2.0; [Aloe dichotoma Gamsberg](https://commons.wikimedia.org/wiki/File:Aloe_dichotoma_Gamsberg.jpg), Babakathy, public domain; [Aloe dichotoma MS 9765](https://commons.wikimedia.org/wiki/File:Aloe_dichotoma_MS_9765.jpg), Marco Schmidt, CC BY-SA 3.0. The two sheets are shared under CC BY-SA 3.0.

## R7: every reader sees the same ends

Outside `rosette.rs` and `leaf_bases.rs` nothing reads stem ends. One run compared the core calls behind each reader: the npm package's request, a still, Studio's drawing, Studio's played session and the session Unreal builds from.

| Tree | Leaves, in all five |
|---|---|
| Red frangipani, seed 3, 31 years | 8,328 |
| Socotra dragon blood tree, seed 6, 120 years | 15,222 |
| Quiver tree, seed 6, 80 years | 8,829 |
| California fan palm, seed 3, 50 years | 3,404 |
| Date palm preset, seed 2, 40 years | 14,526 |

The leaf records are equal too for the still, Studio and Unreal calls; for the package request only the count was compared. The live browser, the packages and the Unreal plug-in themselves were not run.

## Not run

The full gate and its drawing half: `telperion-heavy` is not on this machine. `space_hash`, which `docs/evidence-retention.md` asks for, no longer exists in the repository; the survey stands in for it.
