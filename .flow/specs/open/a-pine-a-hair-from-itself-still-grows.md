---
id: a-pine-a-hair-from-itself-still-grows
title: "A pine a hair from itself still grows"
---

## Goal

Every point of the tree space grows a tree. Today a Scots pine moved by a millionth towards a broadleaf is sometimes refused, and so is the pine by itself when its needles live 2.9999999 years in place of 3. The owner wants every point to grow.

## Acceptance Criteria

- **R1:** The shipped Scots pine with `/traits/wood/leafYears` at 3 less 1e-7, 5e-7, 1e-6, 2e-6 and 4e-6 grows with seeds 1 to 12. Today seed 1 is refused at the first three and seed 9 at the first.
- **R2:** The Scots pine moved by 1e-8, 1e-7, 1e-6, 1e-5 and 1e-4 towards each other shipped species grows with seeds 1 to 12.
- **R3:** `[inferred]` On those trees no triangle of the wood collapses (`dropped` is 0), so the limit is not merely missed by less.
- **R4:** `[inferred]` No shipped preset's tree changes.

## Boundaries

- The limit on collapsed triangles is not raised and not removed: it is right that it names a fault upstream.
- Not built yet. Written down while mending "Exported flower stalks stand where the Studio draws them".

## Decision Context

All run on 61eb5ea9b, 27 Dec 2026, on a Mac with an M3 Max.

**The message:** `invalid input: surface triangles collapsed in float32 = 92`. The limit is four times the trunk's sides, 80 for the pine.

**Which trees:** a millionth of the way from the pine, seeds 1 to 12 and 42, eleven targets, 143 blends. Three are refused:

| Seed | Towards | Collapsed |
|---|---|---|
| 9 | silver birch | 92 |
| 9 | ordinary | 90 |
| 12 | Yoshino cherry | 84 |

All the others towards a tree that sheds its leaves pass by luck: they lose 54 to 58 triangles on average. Towards the Norway spruce and the date palm none collapses. On branch `a-young-tree-grows-on-after-its-first-year` 6 of 130 were refused and 1 of 130 on its base, with the same average, so the seedling did not make it worse.

**How near:** seed 9 towards the silver birch, collapsed triangles by the share of the way:

| 1e-9 | 1e-8 | 1e-7 | 1e-6 | 1e-5 | 1e-4 | 1e-3 | 1e-2 |
|---|---|---|---|---|---|---|---|
| 0 | 48 | 82, refused | 92, refused | 48 | 2 | 0 | 0 |

**One row does it.** Of all rows that move, only `/traits/wood/leafYears`, from 3 to 2.999998, collapses anything when moved alone. No blend is needed: the shipped pine is refused at 2.9999999 with seed 1 (90) and seed 9 (90).

**What collapses:** thin shoots with three rings of 4 to 9 sides, some 46 on seed 9. Two of the rings stand so close that one side of both falls on the same 32-bit number, and the two triangles between have no area.

**Why:** `leaf_persistence` (`twig_steer.rs`) reaches 1 at three years, and `crookedness` is what is left of it. `twigs.rs:908` turns the end of a shoot of one internode as soon as `crookedness` is over 0, in a room that shrinks with it. At 2.9999999 years that room is far under a micrometre long, and a 32-bit number at 9 m holds steps of about one micrometre. Checked in a scratch copy: with `crookedness` alone held at 0 there, seed 1 grows and nothing collapses; holding any of the eleven other readers of `leaf_persistence` instead still ends in the refusal. The side twigs that shrink with leaf age (`fade`) were suspected first and are not it.

**Which other trees:** any point whose needles live just under three years, so also the spot on a walk from a six-year spruce to a broadleaf where it passes three. Not measured there.

## Open Questions

- **How should the bend come in?** *(owner: host)* Two ways: turn the end only once its room is longer than the mesh can hold, which makes the smallest step in the shape, far below what is seen; or let the wood's surface join two rings that stand closer than that, which would serve every other cause of such pieces too. The second treats the sign and not the cause, but it is the only one that covers causes not yet found.
