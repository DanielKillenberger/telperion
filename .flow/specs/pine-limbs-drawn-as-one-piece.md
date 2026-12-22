---
id: pine-limbs-drawn-as-one-piece
title: Pine limbs drawn as one piece
---

# Pine limbs drawn as one piece

## Goal

A limb looks like one continuous branch from close up. Owner, 22 Dec 2026, with a Studio picture of the Scots pine: "found a bug with the scots pine what is this about?" Several limbs there are drawn as a row of straight sleeves, each stepping out over the next with an open edge at the joint. Limbs beside them are smooth.

## Findings (22 Dec 2026)

Evidence: `.flow/evidence/pine-limbs-drawn-as-one-piece/RESULT.md`.

- Reproduced on master `eb7b487aa`: Scots pine, age 76, at rest, no wind and no tool. Seed 1, which the Studio opens with, shows single cuts; seed 42 shows rows of sleeves as in the owner's picture.
- Cause: `grow/convert.rs`. Bending turns a bud's seat by the shoot's whole turn and the drawn stretch by half of it, so the shoot that carries a limb on from its tip read as a side bud just below the tip. The leftover beyond it had the full girth, the path rule followed it, the tube ended there with a cap, and the limb began again as a new tube. A tip that died, with a side bud carrying the limb on, left the same leftover.
- Eleven of the twelve shipped species had such cuts; the date palm had none.
- A second fault came out with it: wood beside or behind the eye was built as if 2 cm away, so a view from inside a crown could ask for more than its budget and leave whole limbs out. Master did it in 13 of 48 views inside Telperion.
- Refuted (host, on `5b27c9cec`): that the path rule in `crates/telperion-core/src/pipeline/surface/paths.rs` cuts these limbs. The cuts that probe found on the oak and the beech, on wood up to 12 mm, are where a leaf-bearing twig's path starts again (#299). Up close they read as collars, not steps.
- Refuted: the GPU surfacing, the close-up subdivision from #311, and a pose applied piece by piece. The sleeves are in the grown skeleton, at rest.

## Acceptance Criteria

- **R1** The fault is reproduced in a picture, with species, seed, age, wind and tool stated, and its cause is named from a run.
- **R2** A test fails on the base because of that cause and passes with the fix.
- **R3** The same view is smooth: no step, open edge or gap along any limb, at rest, in wind and while pushed.
- **R4** The oak and beech cuts are looked at up close. If they show as steps, the same fix covers them; if not, a picture says so.
- **R5** All shipped species are checked up close for the same fault. Frame time and vertex count are stated before and after.

## Boundaries

- No species branch. No smoothing that hides the step instead of removing its cause.
- Bark relief belongs to `bark-relief-that-is-clean-close-and-lasts-with-distance`; how far limbs bend belongs to `pushing-moves-branches-not-only-twigs`.

## Decision Context

- Owner, 22 Dec 2026: "pls address all these issues in parallel".
- Host, 22 Dec 2026: the depth rule for wood behind the eye belongs in this branch, since whole limbs would otherwise vanish from close views.
- A bud's place on its shoot is its distance along it. That one share makes the joint, grows it in spring and picks it.
- A tip that died in an earlier year is shed down to its last living bud, which carries the limb on. A cut keeps its stub.
- The twig joints from #299 stay: they show no step along a limb.
- Owner, 22 Dec 2026: `dist/telperion.wasm` may grow to 1,400,000 bytes, for this fix and the push, bark and flower-colour ones that follow. It is 1,338,203 bytes here.

## Open Questions

- None.
