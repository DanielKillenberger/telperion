---
id: a-push-test-strokes-its-branches-side-by-side
title: A push test strokes its branches side by side
---

# A push test strokes its branches side by side

## Goal

`wind::push_tests::a_stroke_bends_the_branches_of_the_spruce` stops at the limit of 120 s whenever the machine is busy. On 26 Dec 2026 it ended three local gates that way and passed two more with a second to spare, on branches that had not touched the core (host, 27 Dec 2026). It should finish well inside its limit, and check everything it checks today.

## Acceptance Criteria

- **R1:** The spruce's test takes less than half its limit, 60 s, with four threads on a busy machine.
- **R2:** Every check stays: the least turn of each of the three thicknesses, that thicker wood gives less when held, and that no joint opens. The same branches are pushed, and the turns are the same.
- **R3:** The test does no more work than before, counted in instructions.
- **R4:** It is known why the test became slower since 24 Dec 2026, and from which change.

## Boundaries

- No change to the solver, the spruce, the limit of 120 s or the budgets.

## Decision Context

- **Why it is slower (R4).** The spruce has more branches; the solver is as fast as it was. Counted at seven commits of master:

  | Master at | Branch runs | Instructions of the test |
  |---|---|---|
  | `fc69b38f4`, 24 Dec | 58,314 | 487 G |
  | `735661eaa`, #356 | 58,314 | not counted |
  | `6ca9ddb20`, 0.6.0, #381 | 74,011 | 577 G |
  | `885b5089d`, #388 | 74,682 | 596 G |
  | `71bc095c3`, #392 | 75,974 | 636 G |
  | `5836a8fb6`, #396 | not counted | 621 G |
  | `371b7b033`, #393 | not counted | 623 G |

  0.6.0 shipped the Norway spruce the owner accepted. A push now moves 31 % more branches, and one branch costs 1.1 µs a step where it cost 1.2.
- **Side by side, not one test per thickness.** The host first asked for a test per thickness. "Thicker wood gives less" compares the held turns of two thicknesses, and holding the brush is nearly 90 % of the time, so separate tests would do that work twice or lose the check. Fixed limits between the thicknesses would not do: the held turns were 7.4, 9.1 and 14.2 degrees on 24 Dec and are 8.2, 15.5 and 20.9 now. Each branch already had a solver of its own, so they run side by side on rayon, which the gate holds to its threads.
- **Measured** on 27 Dec 2026, the same program with one thread and with four, at a load of 65 on 32 threads: 152 s and 42 s, 623 G instructions both times, the same turns to the printed tenth of a degree. The machine was never idle, so there is no figure for an idle one. With four threads the pine, beech and birch take 10 to 11 s and the oak 5.

## Open Questions

None.
