---
id: an-oak-s-cut-faces-are-counted-together
title: An oak's cut faces are counted together
after: [a-cut-limb-ends-clean]
---

## Goal

`no_twig_stands_on_a_cut_face` fails when cut oaks grow twigs over their cut faces, and not by chance.

Who asked: the host, 30 Dec 2026. The owner decided the same day, because it changes what is promised. Built in #600, as a commit of its own on the join for 0.9.

## What is known

The test cuts 8 Oregon white oaks of 40 years, six ways each, and counts the faces with wood in front of them. What is left are side limbs of the tree's own just below a cut and forks a millimetre or two below the end of a cut twig. Until now each single oak might have 2 % of its faces grown over.

An oak has 247 to 458 faces, so one face is about a third of a percent. On the join of #600, #612 and #594 (333880def) the first oak had 6 of 287, 2.09 %, and the test failed. 48 oaks on each tree, 30 Dec 2026:

| | Faces grown over | Oaks over 2 % |
| --- | --- | --- |
| #600 alone | .705 % | 2 of 48 |
| #594 alone | .711 % | 0 of 48 |
| The join | .720 % | 1 of 48 |

Neither change makes it worse. At that rate, with 3 oaks of 144 over the bar, one of 8 crosses it by chance about once in six changes.

## Acceptance Criteria

- **R1:** Of all cut faces of the 8 oaks together at most 1.25 % are grown over. This is asserted first.
- **R2:** No single oak has more than 4 %.
- **R3:** With the fault the test was written for put back, the test fails.
- **R4:** It asks the same 8 oaks as before.

## Decision Context

- Owner, 30 Dec 2026: "Yes, all 8 together at 1.25 %, a single oak up to 4 % (recommended)".

## Evidence

The test on the join, 30 Dec 2026:

| | All 8 oaks | Worst oak | Test |
| --- | --- | --- | --- |
| As it is | 20 of 2,687, .74 % | 6 of 287, 2.09 % | passes |
| Fault: a twig whose joint the saw took stands on the nearest joint left, which is the face, as before #402 | 123 of 2,849, 4.32 % | 22 of 429, 5.13 % | fails at R1 |

- With the fault 5 of the 8 oaks pass 4 %, so R2 alone would catch it too.
- At .72 % the 8 oaks together would cross 1.25 % by chance about twice in 1,000 changes, if each face were a case of its own. They are not quite, so somewhat oftener.
- **The fault is put back in `seat` (twigs.rs), not in `behind_face`.** #402 cured it in `behind_face`. Since then a limb cut this year lays its twigs by their joints before the cut, and `behind_face` sees only the faces of earlier years. Switched off, it changes no count of this test. `a_tree_cut_again_in_a_later_year_has_the_leaves_it_had` fails then, so that part is held as well.
- **Weakness:** an oak of 8 may now have twice the faces grown over that it might before, as long as all together keep R1. The output prints each oak's count.

## Boundaries

- No change to how a tree grows or is cut. No other species' test changes.

## Open Questions

None.
