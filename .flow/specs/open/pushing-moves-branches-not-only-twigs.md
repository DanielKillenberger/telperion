---
id: pushing-moves-branches-not-only-twigs
title: Pushing moves branches, not only twigs
---

# Pushing moves branches, not only twigs

## Goal

Push branches in the Studio moves the branch under the hand, with everything on it. Owner, 22 Dec 2026: "push branches is apparently not pushing the branches now just the twigs..?", "at least on the spruce".

## Findings (host, 22 Dec 2026, on master 5b27c9cec)

- `crates/telperion-core/src/wind.rs` caps the limbs that bend on their own at `MAX_LIMBS = 384`. `wind/rig.rs` picks them by depth, then by reach and girth. Everything else moves rigidly with its nearest chosen ancestor and only gets the twig flex.
- Counted on the default presets, limbs with their own hinge against all, by radius:

| Species | wood runs | 20 mm and more | 10 to 20 mm | 5 to 10 mm |
|---|---|---|---|---|
| Norway spruce | 58,332 | 152 of 152 | 190 of 333 | 26 of 1,891 |
| Scots pine | 26,844 | 82 of 168 | 91 of 268 | 106 of 585 |
| Oregon white oak | 5,868 | 39 of 44 | 247 of 562 | 80 of 1,476 |
| European beech | 19,978 | 106 of 109 | 183 of 273 | 92 of 2,924 |
| Silver birch | 14,738 | 54 of 64 | 102 of 145 | 210 of 1,698 |

- So a pushed side branch on the spruce often has no hinge. This does not explain a thick bough that stays still, since all of those have one. Stiffness, the contact's force, and what the ray hits are unchecked.
- `ccab236ea` (#299) changed how wood is divided into runs, and `047db27e4` (#243) added the twig flex. Whether either made this worse is unknown. The owner says "now", so it once worked better.

## Acceptance Criteria

- **R1** The fault is reproduced on the Norway spruce and measured: how far the pushed branch and its twigs move, by branch radius. The change that caused it is named, or it is shown that it never worked.
- **R2** A test fails on the base and passes with the fix.
- **R3** On the spruce, a stroke across any branch a person can see and aim at bends that branch from its own base, with its side shoots and needles, and it springs back. Thicker wood moves less, by its stiffness.
- **R4** The same on Scots pine, oak, beech and birch.
- **R5** No joint opens while pushed.
- **R6** The processor cost per step and frame time are stated before and after, in the Studio and in the forest.

## Boundaries

- AGENTS.md, "No artificial limits": a larger fixed number is not the fix. Solving only the limbs that a contact or the wind really moves is one route.
- No species branch.
- The Unreal plugin shares this solver. Its behaviour is checked, not redesigned.

## Decision Context

- Owner, 22 Dec 2026: "pls address all these issues in parallel".

## Open Questions

- None.
