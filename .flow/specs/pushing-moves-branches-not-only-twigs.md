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

## Findings (builder, 22 and 23 Dec 2026)

Numbers and commands: `.flow/evidence/pushing-moves-branches-not-only-twigs/RESULT.md`.

- A thick bough has a hinge, but it followed the hand at the pace it sways in wind, a period of several seconds. In a stroke of a third of a second it turned 1.1 degrees. This is so since the first push (#212).
- Of the spruce's side branches of 5 to 10 mm, 1 % have a hinge. The rest ride their bough and only their twigs flex.
- #243 made fine twigs jump at once, and #299 cut limbs into pieces that used up hinges. That these two explain the owner's "now" is an inference.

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
- Parent chat, 22 Dec 2026, approved the three changes: "the wood's own pace, stiffness by length and thickness, and hinges that appear where a hand reaches and go back at rest, with no fixed count". It asked for the pine branch as the base, and for the code that joined a branch's pieces to go if the pine branch made it unnecessary. It did, and wind is byte-identical to that base.
- Builder: a held limb follows the hand at 10 rad/s without overshoot, and swings at its own pace once let go.
- Builder: a push bends wood by the bending stiffness of its real taper and its species' own modulus. `NEWTONS` (400 a unit of push) sets the scale: a held push leans a thick bough about half a metre at its tip.
- Builder: branches wake in the Studio only. The forest, the package, Three.js and Unreal read the solver's 384 limbs as a fixed list, so they keep it; their boughs get the pace and the stiffness.
- Builder: a piece of wood shorter than five times its thickness does not bend as a beam, so a socket's stub gets no hinge of its own when a hand reaches it. Nor does a shoot up to 4 mm through that bears none: it bends as a twig of its branch.
- Parent chat, 23 Dec 2026, approved stepping a moving tree after its picture instead of before: the first version halved the pine to 28 pictures a second under the hand. The bar it set, within 5 % of master in three alternating pairs, is met.
- Builder: the brush pushes with a fixed force and does not grip, so a bough stops where its stiffness balances it, at 82 % of a 160 px drag on the spruce.

## Friction

Seven entries in `.flow/evidence/pushing-moves-branches-not-only-twigs/FRICTION.md`. Swept pieces read as branches: settled by the pine branch. The machine's queue: eased by smaller reservations. The command guard: a local setup matter. Joining that stiffened twigs: the joining is deleted. The inbox read late: a habit, no spec. The landscape benchmark's memory: a line for `docs/gpu-tests.md`, for the host. The live proof counted frame callbacks and not pictures: a count of drawn pictures, for the host.

## Open Questions

- None.
