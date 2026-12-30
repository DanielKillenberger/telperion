---
id: a-cut-twig-bears-what-it-has-room-for
title: "A cut twig bears what it has room for"
after: [a-cut-tree-saved-and-grown-again-has-the-leaves-it-had]
---

# A cut twig bears what it has room for

## Goal

A tree that was cut can carry millions of leaves too small to see in the years after. A birch of 8,145 leaves, cut at 1 m at six years, had 4.45 million a year later. Its leaf area was normal. 0.7.0 does it too.

After this, a cut tree's leaves are of its species' size, and a stub too short for a leafy shoot dies back.

## What was wrong

Seen on silver birch seed 102. The cut left one side limb 0.3 mm of a leafy twig.

1. **The grower gave any leafy remnant a whole shoot.** The next year that limb had 0.04 m² of leaf, however little was left of its twigs. The share it was said to have kept was counted in whole shoots as well, so it was far too high.
2. **The drawing made up for it in number.** A shoot is drawn no longer than the twig it stands on, and shoots are added until the limb's leaf is drawn. So their number goes with one over the length squared: 888,487 shoots of five leaves on 0.3 mm.
3. **A limb grows over its stubs.** The cut end stays where it is while the limb thickens. On a beech (seed 12) the last leafy length went 11.9, 7.1, 3.8, 0.3 mm and was gone; the year before, all the limb's leaf hung on it.

Six species, cut at 0.5, 1 and 3 m at 6, 15 and 30 years, 20 seeds each, one to five years later: 33 of 983 cut trees had more than three times the leaves per m² of leaf, in all six species. The worst was a willow, from 130,170 to 8.9 million leaves.

## Acceptance Criteria

- **R1** A tree never cut is identical to the bit.
- **R2** In each of the five years after a cut, and after a second cut, a tree has at most three times the leaves per m² of leaf that it had whole. Birch, willow, beech, oak and spruce, the first 12 seeds of each, cut at 0.5 and 1 m at six years and at 3 m at 15 and 30. So does a birch that keeps its leaves two years, and one whose thin wood is drawn as chords. The test fails before the change.
- **R3** No cap on leaves, shoots or their size is added.
- **R4** Every core test that cuts trees passes.
- **R5** Growing and drawing a cut tree takes as long as before, within 10 %.

## Boundaries

- No row, no species branch.
- A cut twig does not grow on from its end; it stays as long as the cut left it.
- What a saved tree holds keeps its form. A tree saved before this keeps the shares it was saved with, and its stubs hang only what they have room for.

## Decision Context

- Host, 30 Dec 2026: the cure is at the cause, in the growth rule, with no cap on leaves or shoots. It goes into 0.8.0.
- Builder: the share a limb keeps is now the share of foliage it kept. Next year's shoots are that share of a whole limb's, rounded. Where that is less than half a shoot there is none, and the stub bears nothing more.
- Builder: a limb with a twig that a cut of an earlier year ended hangs no more leaf than its standing twigs would hang on the same limb uncut (`Crown::room`). So the leaf on a stub fades as the limb grows over it.
- Builder: needles were shared out by the length of twig, but on a twig shorter than a shoot they cover by its square. They now count as other leaves do (`bears_by`), and leaves kept two years, which were counted half one way and half the other, do too (review round 1, S1).
- Builder, after review round 1: the room is asked of every limb with an ended twig, not only of one whose share says it lost foliage; an older saved tree can say it lost none (S2). A second cut no longer takes from the fronds at a limb's apex what the first had spared (S3).
- Host, 30 Dec 2026: the change from one year to the next in what is grown and not drawn is accepted, since it is on cut trees only and far below what the fault did. The tests that draw are run by the host on the release branch with this merged.
- Builder: tried and left: not making up in number for shoots a short twig holds back. It removes the fault, but changes nearly every uncut tree; a willow loses 31 % of its leaf area.

## Results

Measured 30 Dec 2026 against b65e9ced2.

- **R1:** 240 uncut trees are the same to the bit, wood and leaves: ten presets at 6, 15 and 30 years, eight seeds each.
- **R2:** before, 15 of the 60 seeds miss the bar, the worst by 57 times; now none, the worst at 2.4. That one is a willow with a few hundred leaves left low down, which are small by nature. The wider survey has 0 of 983 trees over three times (33 before), 0 of 516 on 200 birch seeds (86 before) and 0 of 810 on other seeds. The survey covers the cherry and the test does not: 1 of its 160 trees had the fault before and none has now, and that one is not among the first 12 seeds.
- **R4:** 235 pass, the new ones included. One changed with its reason in its own commit: a limb that lost wood and no whole shoot now counts as trimmed.
- **R5:** counted in processor instructions, which a busy machine does not change: 108 trees, six species with six seeds each, cut at 1.5 and 3 m at 15 years and at 3 m at 30, grown five years on and drawn each year. The middle of each species lies between 0.3 % less and 1.5 % more. The dearest tree takes 2.0 % more, but for one over the bar: cherry seed 6, cut at 1.5 m at 15 years, takes 30.6 % more because it regrows more leaves, 716 after five years where it had 392. Trees that had the fault take up to 89 % less.
- **Leaf area:** cut trees have 0.1 to 0.4 % less over the six species. Birches cut at six years have 1.4 % less after one year and 0.4 % after five. Single trees lose more. The most is birch seed 71, cut at 0.5 m, with 61 % less in its third year: the cut left it 0.07 of 8.34 m², and one limb that kept 0.0009 m² used to get 0.04.
- **What is grown and not drawn:** 0.13 % of all leaf on 288 cut trees, 0.017 % before. The worst tree of over 5 m² misses 2.3 % (1.0 % before), the worst small one 5 % of 0.38 m². This too was measured before the review; the leaf areas above have not moved since. From one year to the next the largest change on one limb is the same as before, 0.2 m². For a whole tree it is 3 % of its leaf, 1 % before.

## Open Questions

- The change for 0.9 that has a limb draw how many leaves it bears has the same fault: joined at 17d765db8, 37 of 200 birches cut at 1 m have over three times their leaves. When the two meet, this spec's test must be run on the join.
- The tests that draw have not run on this branch; the host runs them on the release branch.
