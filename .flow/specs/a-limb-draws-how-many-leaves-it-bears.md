---
id: a-limb-draws-how-many-leaves-it-bears
title: A limb draws how many leaves it bears
---

## Goal

A limb's leaf seldom comes to a whole number of leaves. Until now a limb rounded the number up and made all its leaves smaller, so that they added up. A limb with a quarter of a leaf bore one leaf a quarter as large, and a tree with large leaves carried many small ones. A leaf shall have its species' size, and the number of leaves shall be what varies.

Who asked: the host, 30 Dec 2026, after a trial of the rule on four seeds.

## Acceptance Criteria

- **R1:** A limb with leaf for `w` whole leaves bears the whole part of `w`, and one more with a chance equal to the rest. The chance is the limb's own and fixed. Leaves do not shrink to add up. On needle trees, and on trees whose leaves stand on composite shoots, "leaf" here and below means a whole shoot with all its leaves. A needle shoot may still be as short as .7 of its length where a twig would otherwise stand bare.
- **R2:** Over 24 seeds the leaf area of each measured tree stays within 1 % of what it was.
- **R3:** The added leaf grows from nothing by degree, and at most one leaf of a limb is part-grown. No seat jumps along its limb as the leaf grows in. Two steps stay: a leaf that slides past the end of one twig stands on the next at once, and the needle shoots of a twig that gains or loses one make room at once (host, 30 Dec 2026).
- **R4:** When an evergreen's buds open no leaf blinks: a limb goes from last summer's leaf to this year's while its shoots lengthen.
- **R5:** Flowers and fruit in the axil of a leaf grow with that leaf. A flower on its own short shoot does not change.
- **R6:** Teak, para rubber tree, Scots pine, small-leaved lime, Japanese maple and hawthorn are shown before and after, whole and one bough from 3 m. The host judges them before the merge.

## Boundaries

- No parameter is added and no species is named.
- The growth of the wood does not change. Only what is drawn of a limb's leaf does.
- The hawthorn draws 88 % of the leaf it carries, before and after. `apicalTuft` shrinks the leaves near a shoot's end after they were counted. That is separate work.

## Decision Context

- **Bare limbs are right.** One with a quarter of a leaf is bare in about seven of ten cases (host: three of four, before the added leaf grew by degree). At least one leaf a limb would keep the small leaves this removes.
- **How the added leaf grows.** It grows from nothing to its size while the limb's leaf grows by a tenth of a leaf (`GROWS`). Then at most 11 % of limbs have a part-grown leaf; a fifth would make it up to 25 %. The stretch is bent near 0 and 1, so that the mean over all chances is exactly the limb's leaf (`reach`, `borne` in `limb.rs`).
- **What is drawn is a shoot** (host): on needle trees and trees with composite shoots the added shoot grows in as one, with all its leaves.
- **Short needle shoots.** Where a limb would leave a twig bare, its shoots are shorter and there are more of them. Their number is drawn too, not rounded down: with leaf for 5.4 of them it bears five or six (host: "The draw is then made on M").
- **Last summer's leaf** is kept in `Bore`, 4 bytes a limb. A tree that sheds its leaf is bare when its buds open and needs none of it. A limb the saw left some of is remembered by its leaf alone, for its twigs are laid out anew.
- **A leaf takes its size from its limb's own summer light** (host, 30 Dec 2026: "A leaf is sized once, in the summer it grew; size and number that move as neighbours unfold would be wrong"). A leaf is up to a tenth longer in shade and up to a tenth shorter in sun. Master reads that light at each twig, for the day it draws. So trees lose more leaves than the approved trial of the rule alone showed, at the same leaf area. Fewer leaves, in %:

  | | Trial, 4 seeds | Built, 24 seeds, at the preset's age | Built, midsummer |
  | --- | --- | --- | --- |
  | Teak | 15.4 | 20.4 | 19.3 (4 seeds) |
  | Small-leaved lime | 7.8 | 13.8 | 13.8 (4 seeds) |
  | Japanese maple | 7.7 | 11.9 | 10.9 (1 seed) |
  | Para rubber tree | 10.8 | 12.1 | 11.4 (1 seed) |
  | Common hawthorn | 5.3 | 6.3 | 5.5 (1 seed) |
  | Scots pine | 8.5 | 2.8 | not counted |
  | Yoshino cherry | 4.2 | 26.8 | 10.9 (4 seeds) |
  | London plane | 3.7 | 10.7 | 10.6 (4 seeds) |
  | Silver birch | 1.0 | 8.3 | 7.9 (4 seeds) |

  The cherry's age falls on a bare spring day in flower. Master shrinks its leaves to full-sun size on that day.
- **Joined with 0.8.0's cure for cut twigs** (`a-cut-twig-bears-what-it-has-room-for`). Both set the leaf a limb draws. The share of it that a limb's stubs have room for now limits last summer's leaf as well as this one's, after the two are mixed (`room` in `append_carried_twigs`). Limiting this summer's alone brings the tiny leaves back as an evergreen's buds open: of 200 beeches that keep their leaves two years, cut at 0.5 and 1 m, the worst then has 176 times its leaves, and 1.3 times with the limit on both (`a_cut_evergreen_bears_leaves_of_its_size_as_the_buds_open`).
- **A sawn needle shoot counts by what stands of it** in `a_limb_sawn_in_summer_keeps_its_leaves_as_the_buds_open`. The test counted it whole. With 0.8.0's cure a limb gets on a sawn length the smaller shoot that fits there, so the count fell from 134 shoots to 77; of the 134, 95 stood. The bar is as it was.
- **Flowers in the axils follow the leaves** (host): fewer leaves have fewer axils.
- **Tests ask many limbs, or many trees where trees have few.** Leaf area now comes out on the mean. The tests of one limb ask up to 80,000 limbs that differ in their chance alone. `every_shipped_species_draws_the_leaf_it_carries` asks 24 trees at five years and 8 at twelve, from the preset's own seed on. From tree to tree the share strays by up to .026 and .011 there, so the mean by .005. The bars are as they were.
- **The control of `sun_vs_shade_leaf_allometry…`** is the same crown without light. It clears the limbs' light too, now that leaves take their size from it. Without that it compared a crown with itself.

## Result

Built 30 Dec 2026, measured against master 7000c2a55 unless a line says otherwise.

- **R1:** `borne_tests.rs` and `tiling_tests.rs`.
- **R2:** over 24 seeds the leaf area of 21 trees, the sagebrush of the tests among them, moves by at most .17 %. The others move by less than .1 %. Measured before the join with master's #593.
- **R3:** `no_seat_jumps_as_a_leaf_grows_in` and `the_next_leaf_of_a_limb_grows_from_nothing`.
- **R4:** `turn_tests.rs`: a limb sawn in summer keeps its leaves as well. Under 1 % of a pine's leaves change by a quarter of their area as its buds open; without last summer's leaf over 10 % would. A film of one bough, 60 pictures about the turn, still jumps there, as it did before: the wood moves by up to 5 cm, and limbs that die drop out with their leaves, about 13 % of all. This work changes neither. The two pictures about the turn are `pine-buds-open.jpg`.
- **R5:** flowers over 24 seeds: Yoshino cherry, hawthorn and lime bear exactly as many as before. Where flowers stand in the axils of leaves, the witch hazel has 1.7 % fewer, the ghost gum 4.1 % and the umbrella thorn 4.2 %.
- **R6:** the host looked at the six sheets on 30 Dec 2026: "same crowns, larger leaves on teak, rubber tree and lime, no bald places. Looks approved." The cherry is shown on its birthday and at midsummer as well; its flowering crown looks the same.
- **Cost:** the Japanese maple at midsummer draws 88,761 leaves where it drew 99,651. The main pass of a frame at 1920×1080 on an RTX 3080, middle of two runs each: 2.81 ms with the whole tree in view, where it was 3.16; 4.89 ms at a bough, where it was 5.01. Other work ran on the machine, and the same view of the bare tree alone moved by up to .5 ms from run to run. So a frame is not slower, and how much faster it is stays open.

- **Joined with #591 and #605** (5f24f7f97 without this work against with it): the Scots pine draws 2.5 % fewer shoots over 24 seeds, the teak 18.4 % fewer leaves, the small-leaved lime 13.7 % and the Japanese maple 11.0 % (2 seeds each). The leaf area of all four moves by at most .1 %. The pine's sheet is drawn from these two.
- **A pine's coarse steps in the sun** are as true as before: of 96 pines 63 keep the bar with this work and 64 without it, and the sun on their steps differs by .3 % or less on the mean. The steps take their leaves from the tree as it is drawn.

## Weak spots

- One limb's leaf area is right on the mean only. A tree with very few limbs may draw a few per cent more or less leaf than it carries.
- **Needle shoots step within their twig.** They stand evenly from its foot to its tip, so when one comes or goes the others move over, and turn, at once. One Scots pine of 30 years with about 7,600 shoots, followed from bud opening until its shoots are fully out, in steps of .7 days. A shoot that moves over goes more than 2 cm:

  | | Before | Built |
  | --- | --- | --- |
  | Shoots that change twig | 235 | 1,108 |
  | Shoots that move over because of it | 351 | 1,097 |
  | Of both, as the buds open | 496 | 8 |
  | Most of both in any other step | 9 | 57 |

  There are 3.8 times as many steps, because the leaf now comes over the whole spring. The one large jump at bud opening is gone. The host accepts this. Spacing that glides was tried and dropped: 900 shoots still moved over within a step, because the glide takes about half a day, and in summer 9 % of the twigs with two or more shoots had two of them closer than half their gap.
- **A step at the end of spring, as before.** While shoots grow their twigs stand as last summer's crown laid them; when they are out, about 62 days after the buds open, this year's crown lays them anew at once (`append_carried_twigs` in `crates/telperion-core/src/pipeline/grow/twigs.rs`, the match on `laid_then`). It moves 526 shoots of that pine, 475 before. With #591 and #605 joined it still moves 539 of 8,261; before it, 1,193 change twig and 1,248 move over, and as the buds open none does. It is a fault of its own and separate work.
- `Expansion::leaf_area`, a reading for tests and examples, compares the drawn leaf with this year's. While an evergreen's buds open the drawn leaf is still on its way there, so the two differ then. Its comment says so.
- A limb that dies still drops its leaves at once.
- `the_sun_reaches_a_pines_steps_as_the_pine` counted single pines and failed twice on this branch by chance, with 14 of the 15 it asked. On the owner's word it now asks the mean of its 24 pines (`a-pine-s-sun-test-asks-the-mean-of-its-trees`).
- **Joined with #594**, whose leaves stand at the joints of their twig. This rule says how many leaves a limb bears and how far the last one has grown; the joints say where each stands. The growing leaf asks for a joint last, so it takes no other leaf's room. Where leaves stand in pairs, the second of a pair now stands across from the first from its first day. Before, it stood a little past it until it was full-grown, and could take the next joint. As a limb's leaf grows, a leaf can still change from one joint to the next at once.
- #591's test of the crown's cover judged one tree of three years. It now asks 240 while the shoots bear needles and 48 with blades, at the same 1 %.
