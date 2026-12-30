---
id: a-bent-trunk-never-folds
title: A bent trunk never folds over itself
---

## Goal

Where a thick stem turns sharply, its bark can fold over itself: the end of the trunk sticks out of a cuff. The rule that spreads such a bend shall end without drawing the stem's rings together. A check that struck every bough with the same blow is put right with it.

Who asked: the host, 30 Dec 2026. The faults were found while the beech was measured against scanned trees; they are on master without the beech's change, so they come on their own.

## Acceptance Criteria

- **R1:** A stem 20 cm thick that turns by 115 degrees within three rings keeps its rings apart and folds nowhere. The test is `a_tight_bend_keeps_its_rings_apart` in `crates/telperion-core/src/pipeline/surface/shoulder_tests.rs`.
- **R2:** Of 240 baobabs no trunk folds, and no shipped tree looks different.
- **R3:** On each of 24 oaks a struck bough's twig lags by more than 1 cm, swings past rest and settles.

## Boundaries

- No growth rule, no parameter and no renderer changes. No test's bar is moved.

## Decision Context

- **Why a trunk folded.** `relax` moves a ring towards a point between its two neighbours. It took the nearer neighbour's pull as the stronger. In a tight bend each round therefore drew the rings closer, until they lay on one another. Then the corner was still there, but between rings too close to tell a direction, so the rule saw no bend and stopped. A ring now goes to where it lay between its neighbours as the stem grew. That distance does not change as rings move, so they stay apart. It also needs one measurement of the pieces, not one a round.
- **It still ends.** Each move lowers one fixed sum by at least a fixed amount. The comment on `relax` gives the sum.
- **The struck bough** got the same blow however stout it was, and a stout one hardly moved: on 3 of 24 oaks grown with the beech's change it went 5 cm and its twig had nothing to lag behind. Each bough is now struck so hard that it goes about as far as the others. The blow also went level whichever way the twig stood. A twig lags by turning with its bough, so one that lies along the line the bough turns about shows no lag: on master's oak 15 it was .7 cm. The blow now goes the way the twig stands out, and there it lags 12 cm.
- **A twig's foot on a bearer of three rings** is compared to within 1e-12 m, no longer to the last bit: the two ways there round differently (host).

## Result

Built 30 Dec 2026, measured on master 5715d7ad7.

- **R1:** the test fails on master and passes now.
- **R2:** 240 baobabs aged as the test ages them. The reading is how far a ring's edge falls behind the ring before; at 1 it folds.

  | | Folded trunks | Worst trunk | Folded limbs | Worst limb |
  | --- | --- | --- | --- | --- |
  | Master | 1 | 6.82 | 0 | .82 |
  | Now | 0 | .23 | 0 | .82 |

  Of the 12 shipped presets, at 40 and 80 years with six seeds each, none folds before or after. The furthest any wood moves is 4.8 cm on a limb 1.2 m thick (Telperion), 1.4 cm (Laurelin) and .8 cm (oak); on the others at most .5 cm. `bent-stems.jpg` in `.flow/evidence/a-bent-trunk-never-folds/` shows the folded baobab and the places on Telperion and Laurelin that move the most, before and after.
- **R3:** the least lag is 2.2 cm.

## Weak spots

- The date palm's frond bases read 1.88 before and after: `relax` leaves fronds on the line they were laid on.
- The baobab's limbs still read up to .82, and one limb of an oak .90. Nothing passes through anything there, but the inner edge comes close.
