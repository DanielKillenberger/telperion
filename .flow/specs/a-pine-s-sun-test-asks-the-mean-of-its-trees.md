---
id: a-pine-s-sun-test-asks-the-mean-of-its-trees
title: A pine's sun test asks the mean of its trees
---

## Goal

`the_sun_reaches_a_pines_steps_as_the_pine` fails when the coarse steps of pines take more or less sun than the pine, and not by chance.

Who asked: the host, 30 Dec 2026. The owner decided the same day, because it changes what is promised. Built in #600, as a commit of its own.

## What is known

The test grows 24 Scots pines of 12 years, before this change and after it. A pine keeps the old bar when each step has the tree's sun within a fifth and the mean of its steps is within a tenth, with the sun beyond the tree and behind the eye. Before this change 15 of the 24 had to keep it, and none might go past 2.1 times the bar.

- About two pines in three keep it. With that share, 24 trees give fewer than 15 about one time in four, whatever the change does. On 30 Dec 2026 it failed so on #600, twice.
- With the sun behind the eye a pine's steps are 8 % too bright, of the tenth allowed. One tree strays by .023 to .026 about that, so many fall outside. `a-pine-s-finest-steps-hold-back-as-much-sun-as-the-tree` has that error against the sun ahead.

A tree's reading is the mean of its steps. The mean over the trees, on the processor, 30 Dec 2026, on #600 before #606 was joined (e7e6f0b21). The rows of 24 asked the seeds 1 to 24, which the test asks now; the 96 did not hold them:

| | Pines | Keep the old bar | Sun beyond | Sun behind |
| --- | --- | --- | --- | --- |
| Before #600 (5f24f7f97) | 96 | 64 | .952 | 1.080 |
| With #600 | 96 | 63 | .955 | 1.082 |
| With #600 | 24 | 18 | .949 | 1.075 |
| Fault: the sun a group lets through is counted from its own leaves alone, as before #509 | 24 | 0 | .448 | .918 |
| Fault: a group lets all the sun through | 24 | 0 | 1.335 | 1.195 |

- The same 96 pines were counted on four commits, all with shoots that differ in strength. The first 24 are those the test asked then:

  | | Of 24 | Of 96 | Sun beyond | Sun behind |
  | --- | --- | --- | --- | --- |
  | #541, where the bar of 15 was set (5715d7ad7) | 16 | 70 | .963 | 1.081 |
  | #604 with #591 (dd7f66232) | 18 | 64 | .955 | 1.079 |
  | Master with #606 (b0f39a472) | 18 | 59 | .953 | 1.080 |
  | #600 joined with it (ff44a1328) | 14 | 63 | .960 | 1.081 |

- The bar of 15 is not the one `over_seeds` asks for, which chance may miss one time in a hundred. At 70 of 96 chance misses 15 nine times in a hundred, and at 59 of 96 45 times. The rule's number for 70 of 96 is 12, and both faults of the first table fall below that too.
- The 96 fall into four groups of 24. Their means lie from .947 to .963 and from 1.072 to 1.087.
- The mean of 24 strays by .007 and .005 (one standard deviation). The nearer bar, 1.10, is 3.7 of those from 1.082, so chance alone would cross it about once in 10,000 changes.
- The old test caught both faults as well. They are large. How each test answers to a small one was not measured. By the numbers above the mean would fail once the steps get about 2 % brighter with the sun behind.

## Acceptance Criteria

- **R1:** The mean over the 24 pines of the mean of their steps is within a tenth of the pine's own sun, for each of the two suns.
- **R2:** No pine goes past 2.1 times today's bar, as now.
- **R3:** With either fault of the table put back the test fails.
- **R4:** It grows no more trees than before.
- **R5:** The test's output says how many single pines keep the old bar. That number fails nothing.

## Decision Context

- Owner, 30 Dec 2026: "Judge the average of the 24 (recommended)". The question said that the test then no longer promises that most single pines are right.
- Before, the test promised that most single pines are right, each step within a fifth. Now it promises that pines are right on the mean, and leaves a single step to R2 alone. A change that made half the pines too bright and half too dark would pass R1. R2 would catch it only where one goes far. R5 keeps such a drift in sight.
- Not chosen: 12 of 24 single pines, the number of the survey's own rule for 70 of 96. At master's 59 of 96 it would still fail by chance nine times in a hundred.

## Evidence

The test on the join of #600, #612 and #594, 30 Dec 2026. The 24 pines are the seeds 1 to 24:

| | Sun beyond | Sun behind | Single pines on the old bar | Test |
| --- | --- | --- | --- | --- |
| As it is | .947 | 1.075 | 16 of 24, worst 1.28 | passes |
| Fault: the sun a group lets through is counted from its own leaves alone | .446 | .918 | 0 of 24 | fails at the mean |
| Fault: a group lets all the sun through | 1.329 | 1.194 | 0 of 24 | fails at the mean |

- **Seeds:** before the join the helper added the seed to the species' own 42, so the test asked the seeds 43 to 66 and called them 1 to 24. #594's review found it on the maple. The table of the 96 pines asked 43 to 138. On ff44a1328 the seeds 43 to 66 gave .949 and 1.082, and both faults failed as well.
- The maple's test of #594 takes the same rule and the same helper (`as_much_sun_over_24`).
- **Weakness:** the sun behind stands at 1.075 of an allowed 1.10, and at 1.082 on the seeds asked before. The pines are truly too bright by that (`a-pine-s-finest-steps-hold-back-as-much-sun-as-the-tree`), so a change that makes them 2 % brighter fails the test, and rightly.

## Boundaries

- The bar of a tenth does not move. No other species' test changes.

## Open Questions

None.
