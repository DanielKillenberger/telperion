---
id: a-thick-twig-ends-as-wide-as-drawn
title: "A thick twig ends as wide as drawn"
after: [a-cut-holds-on-every-seed]
---

# A thick twig ends as wide as drawn

## Goal

A twig the saw went through is as wide at its end, and in the same place, once the tree is grown again.

## Cause

Twigs are not stored. They are laid from their limb's key at every drawing, and a cut keeps only how long each one is. But a thick twig swells at its foot and bends towards what goes on past the saw. That part is gone when the tree is grown again, so the end came out thinner. Limbs, living and dead, already keep how they were drawn at their end. Twigs did not.

It shows on trees with stout twigs, near a fork: a twig of 2 cm on laurelin of seed 6, sawn at 11 m, and telperion of seed 3, sawn at 13 m.

## How it works

Before any wood goes, the cut asks how each twig it ends is drawn there, as it does for limbs. An end that is drawn a micrometre or more off its plain wood keeps its width and its place beside that wood. So does an end whose drawn twig met another side of the cut than its wood does, however near. All others keep nothing more than before.

It must be asked first. A cut goes through limbs and then through twigs. Asked after the limbs, telperion's twig stood on a bearer that had already lost its end, and still missed.

A twig sawn a second time is asked as it is shown then, with the end the first cut gave it. By an edge of two sides the drawn twig can go in through another side than its wood; its face lies in the side it met.

## What was measured on 30 Dec 2026

How near the worst end of a tree comes to the bar of the width test, which is 1:

| Tree | Before | Now |
|---|---|---|
| Laurelin, seed 6 at 11 m | 1.46 | under 1 |
| Telperion, seed 3 at 13 m | 2.79 | under 1 |
| Yoshino cherry, seed 7002 at 2.5 m | 1.41 | under 1 |

- **Time of the grower's part of a cut**, sawn at 0.7 of the height: oak of 60 years 79 ms before, 94 now; beech of 40 years 122 before, 154 now. A cut that ends no twig takes as long as before.
- **What a saved tree keeps more**, at the same cuts: 25 records on the oak and 36 on the beech, of 184 bytes in memory, for 203 and 418 twigs.

## Not cured here

The 30 Dec run reported nine remaining width misses on shifted seeds. Recovery did not repeat that survey. The [open follow-up](open/a-cut-end-by-a-fork-is-as-wide-as-drawn.md) records gaps in the seed list.

## Acceptance Criteria

- **R1** `a_thick_twig_ends_as_wide_as_it_was_drawn` holds for both trees with the bar the width test has (host).
- **R2** All other width tests hold as they were, with their bars and seeds (host).
- **R3** A tree never cut is identical to the bit.
- **R4** A twig sawn again a little shorter, and one sawn by an edge, end as they were drawn too: `a_thick_twig_sawn_again_ends_as_wide_as_it_was_drawn`, `a_face_lies_in_the_plane_the_drawn_twig_met`.
- **R5** Saved files from before still open: the record was already part of a saved cut.

## Decision Context

- Host, 30 Dec 2026: written down for twigs as for dead limbs, with the red test first.
- Builder: a micrometre, because the ends far from any foot are drawn as they grew but for rounding. Keeping a record for each would be 8 to 11 times as many.

## Independent QA, 31 Dec 2026

Opus 5.6 returned **PASS** on `fb1529b088a10cdb23e91012204ebbdc2682e3d9`, recovered by Astra 6.3. Daniel requested independent QA and skipped code review. R1, R2 and R4 passed. R3 covers two uncut samples. R5 has indirect in-memory evidence only. No older file was opened. See the [checks and limits](../evidence/a-thick-twig-ends-as-wide-as-drawn/RESULT.md). The cut timings above are historical.

## Friction

- The five-minute wait for a protected measurement led to reserved CPU windows for the two recovery runs.
- Three minutes of compiler contention on CPUs 0–3 led to using disjoint cores 8–11.
- An incorrect filter cost one extra Cargo invocation. The working filter is `mesh::cut::width_tests`.
- After the log reader exited with status 143, about 20 seconds of test work lacked a summary. Direct file redirection preserved the complete run.
