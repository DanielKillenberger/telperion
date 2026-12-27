---
id: the-checks-before-a-merge-get-faster-where-it-is-worth-it
title: The checks before a merge get faster where it is worth it
---

# The checks before a merge get faster where it is worth it

## Goal

The checks went from about 24 minutes to a little over 4 on GitHub, and the drawing tests from 23.5 to about 4.5 minutes (#457, measured 27 Dec 2026). The owner accepted that and asked for more only if there are real opportunities, at lower priority: "We can keep pushing it down after these improvements ship at lower prio", "If we see opportunities to push it further" (27 Dec 2026). The earlier aim was 90 % less time.

## Acceptance Criteria

- **R1:** Each change names the time it saves on the clock, measured before and after. A change that saves less than 15 seconds on the clock is not built.
- **R2:** A test that is deleted or merged names the fault it caught and what catches it now, shown by putting the fault back.
- **R3:** The job or test that finishes last is attacked first; machine time alone is no reason.

## Boundaries

Behind the 200 species, the website and 1.0. No self-hosted runner, no paid machines, no loosened assertion, no retry.

## Decision Context

Times are measured on cd6201353. Which cut helps how much is the builder's estimate, not measured.

GitHub, 4 min 15 s; the six core parts finish last, at 190 to 243 s:

1. Compiling the core's tests takes 79 to 106 s in each part. A lower optimisation level for the test code alone may help the clock; the tests then run slower, so it needs a trial.
2. Longest core tests: `what_a_cut_leaves_bends_and_stays_on` 54 s, `a_cut_leaves_nothing_drawn_inside_it` 50 s, `a_tree_a_few_pixels_tall_is_a_few_hundred_triangles` 49 s. Fewer or younger trees.
3. Studio: `tree-space-walk.test.ts` 70 s, `tree-space.test.ts` 54 s, of which one drag over 500 species is 39 s.
4. Three.js: 86 to 107 s of drawing in each of three jobs; perhaps one of two trees shows both faults, not checked.
5. Setting up each browser job takes 26 to 40 s, six times; keep Chromium in the cache.

Drawing tests, 495 s of tests over 692 tests:

1. `forest::far_cover` 197 s in 25 tests, 40 % of the whole. The gliding tree 29 s, Scots pine 20 s, umbrella thorn 15 s. Thorn, cypress, hawthorn and cherry ask one question of four species.
2. `a_frame_makes_the_programs_it_needs_and_no_other` 15 s, mostly compiling shaders.
3. `element_steps` 10 s in one test, `smooth_bark` 9 s in two; smaller pictures.

## Open Questions

- Whether starting a process and opening the card is what the many short drawing tests cost. Not measured.
