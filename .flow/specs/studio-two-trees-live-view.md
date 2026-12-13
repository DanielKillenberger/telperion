---
id: studio-two-trees-live-view
title: "Play the Two Trees of Valinor together in Tree Studio"
after: [fn-232-the-two-trees-light-emission-cycle-dew, two-trees-tolkien-redesign, studio-ui-reorganization]
---

## Goal

A person presses **Two Trees** in Tree Studio and sees Telperion and Laurelin standing together on one ground under one sky, on the canvas the editor already has. Silver light falls across Laurelin; the light turns through a Mingling to gold, which falls back across Telperion; dew falls with it. They can hold any instant, scrub backwards, change the speed, jump to a named phase, walk the camera round both trees, stand any two shipped trees together, and go back to exactly the tree they were editing.

Daniel asked for it on 13 Dec 2026 and approved Plan A: one canvas and one GPU device, replacing the second-device modal of PR #207.

Baseline, `origin/master` at `62a2f94b2`:

- PR #205 named the drawer's tabs `Trees · Blend · Sculpt · All Traits · AI Fit · Scene`. The entry sits in the header, outside them.
- PR #206 replaced the Studio's RGB triples with colour pickers; nothing here adds a colour dial.
- PR #207 redesigned both presets and added `apps/studio/TwoTrees.tsx`, a modal that built a `WebPair` on a second GPU device with its own frame loop and three fixed phase buttons. It had already moved the shared draw into `crates/telperion-render/src/pair.rs` and fitted the pair's camera on both axes of the union box. This spec removes the modal and `WebPair`, and builds on the rest.

## Acceptance Criteria

- **R1 — One-click entry and exact return.** At 1280×900 and 390×844 a **Two Trees** action is in the Studio's header with the drawer open or closed. One press shows both shipped trees on the Studio's canvas, with **Growing the Two Trees…** painted before the work starts. **Back to Studio** restores the single tree, its parameters, seed, view, scene and camera.
- **R2 — One draw, one device.** The native still (`render_pair`) and the browser frame call the same `pair::draw`: one colour and depth target, MSAA resolved after the last layer, both opaque trees before either tree's dew. The browser acquires and presents one surface texture, and the page holds one live device before, during and after.
- **R3 — Light both ways.** With camera, scene and geometry fixed, a renderer test shows the first tree's light changing pixels on a neutral second tree, and the second's on a neutral first; two neutral trees add no light.
- **R4 — Clock and Mingling.** The named instants are derived from the shipped rows: on today's rows Silver Peak 0 s, First Mingling 7 s, Gold Peak 14 s, Second Mingling 21 s of a 28 s period. A test holds equal normalised gains at both crossings. The shown phase follows seeks, wraparound, speed changes and pause.
- **R5 — Dew.** Dew moves with presentation seconds and returns to the same picture on seeking back to the same instant. A held clock stays held while wind animates. Playback keeps unwrapped seconds, so dew does not reset when the light's period wraps.
- **R6 — Any two families.** `setPair` takes two ordinary families. The featured pair, the reversed pair, a luminous tree beside a neutral one and two neutral trees each draw. No renderer or generator code names a preset or carries its optical constants; the legend's phase names are Studio words, shown only for a counterphase pair whose lights have names.
- **R7 — Camera.** The opening pose holds both whole crowns on every edge at 1280×900, 390×844 and 375×812, tested on unequal bounds across portrait and landscape aspects. Orbit, zoom and **Frame both** work; a pose nobody moved is refitted when the canvas changes shape, and a moved one is left alone. Seeking and speed changes do not move the camera.
- **R8 — Bounded work.** `[inferred]` After the upload, seeks and playback submit no tree and build no mesh. The stage keeps one `requestAnimationFrame` handle, and a held, calm pair settles to none scheduled. Ten enter and exit cycles leave one live device.
- **R9 — Playability.** `[inferred]` On a hardware WebGPU browser at 1280×900, at least 120 playback frames: median interval at most 33.3 ms, p95 at most 50 ms, and p95 seek-to-frame at most 100 ms, with the browser and its compositing path recorded.
- **R10 — Refusals.** A family that will not parse, a non-finite time, and single-tree work asked of a pair (a non-whole view, contacts, a growth draw, a timing session, the wood report) are each refused by name. A refused pair leaves the previous picture up. Scenes or views that differ between the two renderers are refused by the shared draw.
- **R11 — Seen.** `[inferred]` Stills of the four phases, an overlapping view from each side, the chooser with two different trees and the return are captured at both viewports and looked at. A console error or a WebGPU validation error fails the proof; no hardware adapter makes it inconclusive.
- **R12 — Single tree unchanged.** Automatic light, growth and season playback, views, orbit, scenes and timing work as before after leaving the pair. `prefers-reduced-motion` opens the pair held at Silver Peak with every control available.

## Boundaries

Out: preset morphology and optics (`two-trees-tolkien-redesign`), tab names (`studio-ui-reorganization`), forests, more than two trees, cross-tree sun shadows, new particles or post-processing, a cached or prerecorded stand-in for growth, the **Export .glb** button (the header keeps room beside the entry for it), `package.json`'s version and `CHANGELOG.md`.

## Decision Context

- **Operator choices (Daniel, 13 Dec 2026).** Replace PR #207's modal with `Stage.setPair` on the one `WebRenderer`. Ship the **Choose trees** disclosure, outside the playback strip, for any two shipped presets, opening on Telperion and Laurelin. Put the entry in the header. Open held at Silver Peak under `prefers-reduced-motion`. Keep one frame loop. Keep wind independent of the held clock. Restore the exact editing context on the way back.
- **The pair lives on `Live`.** `Live` gains `peer: Option<Peer>` and `clock: Clock`. `setPair` parses both families before touching anything, uploads the second tree on a pending renderer, then replaces the first in place, so a refusal leaves the old picture. `setTree` releases the peer and gives back the view, the figure and the page's clock.
- **The stage owns playback.** `rust-stage.ts` advances held seconds in its existing frame callback, sends the latest time once a frame, and stops scheduling when held and calm. The scrubber is written through a ref, at most ten times a second, never by a Studio re-render.
- **Camera.** `fitted_pose` now solves all four frustum edges against each subject's own ellipsoid, offset from the common target; PR #207's fit used the union box, which is looser. A single subject solves exactly as before.
- **The dusk is PR #207's**, not the darker scene the draft took from fn-232's RESULT: it is the sky the redesigned trees were judged under and the one the replaced modal showed. It is Studio data laid over the current scene and taken off on the way back.
- **Phone header.** At 390 px the header's first row cannot hold a fourth item, so the entry sits on its last row beside the credit, at every drawer state. The pair's own controls are 44 px.
- **The branch brush presses one tree.** PR #209 landed on master while this was in review. Its brush reads one tree's bounds, so beside a second tree it is off: the stage lets a pressed branch go when a pair goes up and a drag orbits the pair, the Studio rests the brush without forgetting that Push was chosen, so the return has the mode it left (builder's call at the merge, 13 Dec 2026; `rust-stage.test.ts` holds the stage's half).
- **The hosted AI session waits for the return.** PR #208's relay stays connected under the pair, and its tools read and change the one tree being fitted. While the Two Trees hold the canvas every relay tool is refused by name (`two-trees`), with the step for the person: press Back to Studio. The same rule the relay already has for the local CLI bridge (`mcp-client.test.ts`).
- **`tests/browser/render.mjs` is not extended.** It is Chromium-only, and Chromium is refused a device on this desk (see Friction), so a flow added to it could not be run. The live proof was driven in headless Firefox instead; its method is in the evidence summary.
- **Checked before writing.** The four instants and the counterphase relation were read off the shipped rows by a test (`apps/studio/two-trees.test.ts`), not assumed. The pair's draw cost was separated from the page's: see R9 in the evidence.

Evidence: [RESULT.md](../evidence/studio-two-trees-live-view/RESULT.md).

## Open Questions

None.

## Digest

[inferred] The performance floors of R9, the work bounds of R8 and the still list of R11 come from the draft, not from Daniel. R9 is not met as written on this desk: the only browser that got a hardware adapter composites the page in software. The host kept its thresholds on 13 Dec 2026 and left R9 open, to be measured on a hardware-composited browser. Everything else is as he approved it on 13 Dec 2026.

## Friction

Reports of 13 Dec 2026 are in [FRICTION.md](../evidence/studio-two-trees-live-view/FRICTION.md), each with a proposed fix, for the host to dispose.
