---
id: interactive-limb-contact-response
title: Interactive per-instance limb contact response
---

## Goal

A player or actor brushing past a tree should push its branches aside, and the branches should spring back when it has passed, while the trees beside it keep swaying in the wind as before. Consumers of the renderer (`apps/studio`, `apps/grove`, outside engines) drive this with one call that names where the actor is and how hard it pushes. The response comes from the existing hierarchical spring-damper wind solver (`crates/telperion-render/src/wind.rs`), so a pushed limb moves with its own compliance, natural frequency and damping, and its children ride on it through the same parent-to-child cantilever composition the wind uses.

## Acceptance Criteria

- **R1 (contact on the wind solver):** `WindSolver` holds a set of contacts, each a sphere (centre, radius) with a push vector, in the tree's own space. A contact adds a moment to every simulated limb whose deformed chord passes inside the sphere, in the same force units the wind's drag uses and through the limb's own `compliance`, `max_rad` saturation, `omega0` and `zeta`. Children of a pushed limb follow it through the existing composition; when the contacts are cleared, the spring-damper returns the limbs to the wind's target, or to rest in calm. No species or depth branch is added.
- **R2 (strict dormancy):** With no contacts set, and with contacts that reach no limb, every `LimbPose` is bit-identical to the solver without this change; a calm tree with no contacts stays at the exact rest poses (`LimbPose` bytes equal to those `set_tree` wrote).
- **R3 (calm push and settle) [inferred]:** A contact on a calm tree (`wind_strength == 0`) deflects it; once the contacts are cleared and the motion has decayed below a settle threshold, the solver returns to exactly the rest poses and dormancy, so a calm tree costs nothing again.
- **R4 (per-instance isolation in the forest):** `ForestRenderer::set_contacts` takes world-space contacts; each resident detailed (hero) tree receives them in its own local frame through its placement, so only trees whose limbs the spheres reach respond. Pushing tree A leaves tree B's limb poses bit-identical to a run without contacts.
- **R5 (invalid input):** A contact with a non-finite centre or push, or a radius that is not finite and positive, is refused with `RenderError::InvalidInput` naming the contact, and the previous contact set stays in force. A packed contact array whose length is not a multiple of seven is refused the same way at the binding.
- **R6 (browser exposure):** `WebRenderer.setContacts(Float32Array)` and `WebForestRenderer.setContacts(Float32Array)` take contacts packed as seven floats each (`cx, cy, cz, radius, px, py, pz`). `@telperion/render` exports a `Contact` type and `packContacts`, and its `Renderer` gains `setContacts(contacts)`. No existing signature changes. The single-tree `frame()` keeps animating while a contact holds or its motion is settling.
- **R7 (verification):** Unit tests prove R2 (zero-contact bit identity, calm identity), directional deflection and damped spring recovery (R1, R3), forest isolation (R4) and invalid-input refusal (R5). Bit identity against the base commit is measured once and recorded in evidence. The two guards and `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` pass, and independent review returns `SHIP`.
- **R8 (calm pushes are drawn) [inferred]:** The vertex shaders that evaluate limb poses (single-tree wood, foliage and shadow; forest wood, foliage and shadow) open for a tree a contact has moved in calm, and stay shut for every other calm tree, so a still tree draws exactly as before.

## Boundaries

- Mid and Far forest trees (the one-cantilever `FarWindState`) take no contacts; only resident hero slots have per-limb solvers. An actor close enough to touch a tree is in its hero range.
- No collision of foliage cards or twigs below the simulated limbs (`MAX_LIMBS`); they follow their limb as they do in wind.
- No app UI; apps get the call, not a demo control.
- No change to `telperion-core`, the generator, package versions or `CHANGELOG.md` (a `release/0.3.0` PR is in flight).

## Decision Context

- **Contact model.** A contact is a force in the wind drag's units, applied where the sphere meets the limb's deformed chord, weighted by `(1 - d/r)^2` with `d` the chord's distance from the centre. The wind's drag acts at a limb's midpoint, so a push at chord fraction `s` carries `2s` times the wind's moment for the same force: zero at the collar, twice at the tip. The torque joins the wind's before the existing `saturate_vec(…, max_rad)`, so a push can never bend a limb past what wind can. Rejected: a kinematic displacement target (ignores compliance and frequency, which the request asks the response to use), and a one-shot velocity impulse (an actor brushing past is a held contact that moves each frame; a consumer re-sets the contacts per frame).
- **Load does not travel up to ancestors.** The wind solver gives each limb only its own load, and a twig's collar moment on a trunk is tiny against the trunk's stiffness; contact follows the same model, and propagation runs down the chain through composition. Adding up-chain load transfer would make contact and wind two different mechanical models.
- **Dormancy is held by structure.** The contact term is computed only for limbs a contact reaches, so the arithmetic of untouched limbs is the existing arithmetic, operation for operation. In calm the solver steps only after a contact reaches a limb at rest, so a far contact does not wake it.
- **Per-instance by space, not by id.** The forest takes world-space spheres and each hero tree tests them in its own frame. An id-addressed push would need consumers to know forest indices and would still need the spatial test inside the tree.
- **Validation refuses, never clamps.** An invalid contact is an input the solver cannot represent (`docs/principles.md`, "Never a fallback path"); a finite push of any size is already bounded by `max_rad` saturation and the existing hard clamp.

- **The shaders gated sway on wind strength (found while building).** Every limb-evaluating vertex shader ran only while the scene's `wind_strength` was above zero, so the first browser run integrated a calm push and drew nothing (0 pixels changed). The single tree now carries a `contact` row in its frame uniform (`posed`, set from `WindSolver::contact_moved`) and the shadow light carries it in `caster.w`, its padding; the forest gates on the tree's own limb range (`wind_meta.y`), which the CPU now writes in calm only for a hero a contact has moved. Rejected: overloading `wind.z` (the forest's sky, water and undergrowth read it as strength) and opening the forest gate for every hero in calm (identity poses would still move vertices by float rounding).
- **Contact arithmetic is `f64`.** A push of 1e30 per axis overflowed `f32` in the length and turned the bend NaN; in `f64` any finite `f32` input squares and sums safely, so no push cap is needed (AGENTS.md, "No artificial limits").
- **Settling.** A calm tree returns to exact rest once every limb is within 1e-4 rad of rest and slower than 1e-3 rad/s: half a millimetre at the tip of a 5 m bough, measured 25.7 s after release in the browser. A micro-radian threshold kept a calm oak animating about twice as long for invisible motion.
- **Calm after wind, and still shadows (review round 1).** Wind dropping to zero resets a tree's limbs to rest unless a contact is moving them (`WindSolver::calm`), so a sphere that reaches nothing no longer keeps old wind poses, and a forest scene change in calm (a sun move) no longer snaps a pushed hero back. The single tree's sun key and the forest's shadow plan treat a contact-moved tree as moving, as wind is, so cached shadows follow the push and are drawn once more when it settles. The forest shadow light's `caster.y` says per pass what moves (review round 2): the wind's strength, `-1` in a calm pass following a push, where only trees carrying limbs bend, and `0` in the wide cascade, which stays still as before in wind and in calm. Contact centres and pushes are held in `f64`, so a forest turning a valid world contact into a yawed tree's frame cannot overflow `f32`.
- **Contacts move with the wind clock.** A consumer keeps calling `setWindTime` (or the single-tree `frame()`, which does it) while a contact holds or settles; with nothing moving, the call does no stepping.

## Evidence

`.flow/evidence/interactive-limb-contact-response/RESULT.md`: base-commit hash comparison, unit and GPU tests, the review fixes, the gate, and both headless live browser runs.

## Friction

Each FRICTION.md entry and its disposition (the file is removed on close, `docs/evidence-retention.md`, "Closed specs"):

- **2026-12-12, heredoc edits refused by the command guard (3 min).** Local tooling on the owner's machine: reported, not specced.
- **2026-12-13, no WebGPU in the MergeFoundry session browser, and `tests/browser/render.mjs` opens a window unless `RENDER_HEADLESS=1` (15 min).** The session browser's missing adapter is local setup: reported, not specced. The harness's visible-window default is a repository fix whose cause the entry names and which changes no product behaviour (launch headless with the landscape test's Vulkan flags, plus a page hook that hands a script the initialised bindings); proposed to the host as its own spec, not built here to keep this change to the contact response.
- **2026-12-13, the first gate run ended with exit 144 and no output after the queue's "go" (about 10 min).** Cause unknown; the next run on the same tree ran normally. Reported, not specced.
- **2026-12-13, the delegated worktree had no `node_modules`, so `vitest` and the gate's package check could not start until `npm ci` (2 min).** MergeFoundry worktree provisioning, local setup: reported, not specced.

## Open Questions

None.
