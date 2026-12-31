---
id: each-leaf-of-a-crowded-twig-has-its-own-spot
title: Each leaf of a crowded twig has its own spot
after: [a-limb-draws-how-many-leaves-it-bears]
---

## Goal

On a twig with more leafy shoots than it has room for, many leaves stood in exactly one spot: up to 93 on a weeping willow and 23 on a silver birch of 12 years. They were drawn and paid for, and nobody could see them. Each now has its own spot, by where it stands and how it turns. How many leaves a tree has, how large they are and how its wood grows stay as they were.

Who asked: the host, 30 Dec 2026, after the counts on the join for 0.9.

## What was wrong

- Shoots that fill one stretch of twig side by side turned about it, but each set its leaves at the same places along it. A joint takes a few leaves; the rest stayed where they were set, on top of each other.
- The leaves that come together at a joint turned by how far along the twig they had been. Two shoots on one stretch had been equally far along, so they got one turn.

## What changed

- **Along the twig:** each such shoot stands a part of a leaf's gap on from the others, by the same golden angle it turns by. It does so by degree, from none where shoots do not share a stretch.
- **At a joint:** the leaves turn by the golden angle one after another, in the order they come, and the way round that the species' own leaves go. The first draft turned them the other way, which undid their own turn; the review found it. The turn is full for a spiral under 150° or over 210° and falls in a straight line through none at half a turn, where leaves stand across from each other without it. No shipped preset turns past half a turn; the beech's 152° lies just inside that band.

## Acceptance Criteria

- **R1:** No spot on a willow or birch of 12 years bears more leaves than a joint takes. Tested in `seat_tests.rs`; the test fails on the old code.
- **R2:** In full leaf, number, size and area of leaves stay equal on willow, birch and maple.
- **R3:** Growing costs no time that can be measured.
- **R4:** Willow, birch, beech and maple are looked at from 1 m and 25 m, before and after.
- **R5:** A shoot drawn as one piece, as rosemary's, keeps the axil it had.

## Evidence

30 Dec 2026, before (505b22e0d, the join) and after. "One spot" is within .1 mm.

| | In stacks of 5 or more | Largest stack | Share a spot | Share spot and direction |
| --- | --- | --- | --- | --- |
| Willow, 12 years | 13,353 → 28 | 93 → 5 | 85 → 37 % | 49 → 9 % |
| Willow, 50 years | 75,699 → 32 | 55 → 5 | 74 → 48 % | 30 → 10 % |
| Birch, 12 years | 380 → 12 | 23 → 5 | 57 → 52 % | 12 → 9 % |
| Birch, 50 years | 2,439 → 100 | 12 → 5 | 61 → 56 % | 12 → 9 % |

- **Stacks of exactly five remain; the aim of none was not met.** Measured within .1 mm, 28 leaves on the willow and 12 on the birch at 12 years stand in one, 32 and 100 at 50 years. They are three leaves at a joint and two that stand within .1 mm of it by chance. The host accepted them on 30 Dec 2026. R1's test counts leaves at exactly one place, so it does not see them.
- **Pictures:** the builder looked at all four trees from both distances, and the host at all but the beech from 1 m, where a twig hides most of the view. The willow is better from close by and no tree is thinner from 25 m (host, 30 Dec 2026).
- **R2, in full leaf:** counts and areas are exactly equal on willow, birch and Japanese maple of 12 years, four seeds each.
- **In autumn** the same share of leaves falls, but single leaves swap places in the order: which goes first is a draw read from a leaf's own direction. About half-way the counts differ by less than 1 %, in both directions (14,469 to 14,524; 8,707 to 8,652; 1,560 to 1,572), and near the end by a few leaves (277 to 288). The host accepted this on 30 Dec 2026, and no leaf carries its old direction for it.
- **Growing:** a willow and a birch of 50 years, nine times each on one thread, take 56.98 thousand million instructions; before it was 57.06. Three runs each agree within .01 %. Clock times on the busy machine spread by 30 % and decide nothing.

### The leaves that still share spot and direction

Nearly all are leaves of two shoots of one twig that meet at one joint.

- **On round twigs, as birch and willow have, it is mostly chance.** At a birch's joints 11.7 % of all pairs of leaves point within 15° of each other; pure chance would give about 8 %. No pair of one shoot does. Each shoot goes round its joint from its own start, so two shoots may meet. Why it is somewhat above chance was not traced.
- **On twigs that keep their leaves in two ranks, as the maple's, it is the joint.** There are two sides and up to three leaves. That is 3 % of a maple's leaves at 12 years and 1.9 % at 50. The shift along the twig cannot part them, because the joint takes both to its own place.
- **Tried and left out:** a joint that takes only one set of leaves on such a twig. It parts the maple's (1.9 → 0 % at 50 years), but only 53 % of its leaves then stand at a joint instead of 90 %. Leaves at joints are what the work before this one was for. The host agreed to leave the joints alone.

### The turn at a joint, by the species' spiral

Pairs of leaves in one spot that also point within 15° of each other, over six seeds each, 30 Dec 2026. "Full turn" is the cure with every joint turned in full the one way.

| | Join | Full turn | Now |
| --- | --- | --- | --- |
| Beech, spiral 152° | 2.6 % | 1.9 % | 1.9 % |
| Beech set to half a turn | 2.7 % | 1.9 % | 2.0 % |
| Witch hazel, half a turn | 20.0 % | 18.2 % | 20.4 % |
| Birch set to turn the other way | 15.4 % | 14.6 % | 11.7 % |
| The same with joints 10 cm apart | 10.9 % | 40.1 % | 3.8 % |

- **Known limit, the witch hazel:** 20.0 % before this work, 20.4 % after it. Its spiral of half a turn puts its leaves on two sides, and a joint takes up to three, so the third lies over the first. The host accepted it on 30 Dec 2026; no test's bar moved for it. It is noted in `a-limb-lays-as-much-twig-as-its-leaves-need`.
- **Limit on a species that turns the other way:** its shoots still go round the twig the usual way, so leaves of neighbouring shoots may meet alike at a joint. That is within the 11.7 % above, what the birch as shipped has too. No shipped preset turns that way.

## Boundaries

- A crowded twig stays crowded: the leaves are apart, but no twig is added. `a-limb-lays-as-much-twig-as-its-leaves-need` is a draft for that, and `buds-that-stay-short-carry-a-tree-s-inner-leaves` gives the birch short shoots.
- Needle shoots are one piece each and stand as they did.

## Open Questions

None.
