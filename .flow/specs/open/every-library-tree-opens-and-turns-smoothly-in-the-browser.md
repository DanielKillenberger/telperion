---
id: every-library-tree-opens-and-turns-smoothly-in-the-browser
title: Every library tree opens and turns smoothly in the browser
---

## Goal

Every tree the library offers opens in the Studio without losing the graphics device, and turns without becoming a slide show.

Measured on 23 Dec 2026 on branch `species/two-hundred` (f23581fad, on the owner's MacBook, not pushed), production build, Chrome with WebGPU on an M3 Max, 1440 x 900 at Retina density: 4 of 191 species end in "the GPU device was lost" (70 French tamarisk, 150 Monterey cypress, 151 Western red cedar, 152 Hinoki cypress), and 30 of the others need more than 100 ms per frame while turning, the worst 1 to 2 seconds (135 Cedar of Lebanon, 132 Alpine krummholz pine, 20 Common gorse). Built-in trees are touched too: Yoshino cherry 127 ms, Scots pine 94 ms. The full table is that branch's `STUDIO.md`, evidence folder `the-library-opens-with-over-two-hundred-species`.

## Acceptance Criteria

- **R1:** The cause of the lost device is named from a run, not from reading: which pass, which buffer or how much time on the card. The cause of the slow turning is named the same way, for the worst three trees and one built-in tree. Before a fix is built, both go to the host with the numbers.
- **R2:** The four crashing species open and turn in Chrome on the M3 Max at Retina density, in three runs each.
- **R3:** On the same machine and view, no species of the 191 needs more than 50 ms per frame while turning, or the result names each one that does, its number before and after, and why.
- **R4:** At rest every tree draws as it does now: the finished still is compared before and after for the four, the worst three and three built-in species, close and whole.
- **R5:** A machine that cannot draw a tree is told so in plain words and the page stays usable; the device is never lost without a message.
- **R6:** No species branch, no tree-specific limit, and no cap on how much a tree may grow (AGENTS.md, "No artificial limits").
- **R7:** The desktop's RTX 3080 numbers for the four, the worst three and three built-in species, before and after.

## Boundaries

- The renderer, not the species: no parameter row of a species changes to make it cheaper.
- No stand-ins or impostors (owner, 22 Dec 2026).
- Publishing species belongs to `the-library-opens-with-over-two-hundred-species`.

## Decision Context

- Set by the host, 23 Dec 2026, from the owner's aim that the library opens with about 200 species and that people add their own: a tree anyone can add can hit the same crash.
- The species builder suspects how very many tiny leaves are drawn, because fewer pixels help much. Removing flowers or halving leaflets did not solve it. Neither is proven.
- R1 answered (23 Dec 2026, `R1.md` in this spec's evidence folder): one cause for both. A shoot, compound leaf or fused flower had no step between a card and thousands of triangles, so one frame drew up to billions and took over 5 s, which kills Chrome's GPU process. #327 made the Cedar of Lebanon heavier (43,645 to 50,540 shoots), not #323.
- Build (host, 23 Dec 2026): one rule in the core for every shoot, compound leaf and flower, on current master. "These are coarser steps of the plant's own organ, not stand-ins, so the owner's rule holds; keep it that way (no cards, no picture of a crown, no thinning to a sample)."
- "No thinning to a sample" is about the crown (host, 23 Dec 2026, asked after the first review round): every shoot, leaf and flower of the tree is drawn at its own place at every distance. Within one shoot, compound leaf or flower a coarser step may draw fewer, wider blades, computed from its own needles, as a conifer's middle levels do since #315. Its limits: used only while no blade is more than half a pixel off, a long needle a quarter; the same sky hidden; mean colour within 6 %, measured on the plant without sky and ground; and a still at native pixels and a slow approach show no change a person sees, on a long-needled pine, the tamarisk and the cherry flower. One that shows tightens the threshold.
- A flower's card (fn-246, owner) stays where it was: below 4 px across. No step brings it nearer.
- The picture wins over 50 ms (host): a species over it is named with its reason. A step may differ in triangles, not to the eye, compared at native pixels standing still and while the distance changes slowly. Needles too broad or lost yellow fail. Each step keeps the finest level's covered area and mean colour, by a test.
- How the 6 % is measured (host's rule, the builder's measure, 23 Dec 2026): on the plant alone, wood removed, from above before black ground, in every channel, of the plant's brightest one, over a low, a high and a facing sun together; and within 8 % under each. Before the sky the measure itself read up to 8 % on a plant of one flat colour, so an earlier list of failures was partly its own error; before black ground, with a mask drawn through the same leaf path, it reads none. Two faults were real and are fixed: only cheap levels were shaded by what stands beside them on the screen, and a flat blade took a low sun otherwise than the round needles it stands for.
- The steps faced the wrong way (found 23 Dec 2026 on the stills of 151 and 152, after review round 5): every blade showed its underside where its part shows its upper face, which the colour test's plants, alike on both sides, did not catch. Fixed in the core, with a test of the winding. Which blades show one side alone now follows each part's own side, so a cedar's undersides stay. A flat spray of scales, dark above and pale beneath, joins the colour test: 48 % too green with the fault, within 3 % now over three suns. Under one sun it stays up to 10 % off (bound 11 %, the other plants 8 %).
- On Monterey cypress (150) the whole tree stands up to 6 of 255 lighter than on master, and gorse (20) up to 7 darker at some distances. On the cypress the finest level itself drifts there: more than half its pixels take their normal from outside a triangle smaller than a pixel. Drawn at four times the resolution it agrees with the step within 4 % over three suns.
- A long needle counts as long by its own width, not its blade's: a step of few broad blades escaped the quarter pixel. The pines lose their coarsest step by it.
- No coarser step while turning than at rest (host).
- The threshold rests on a measurement, and the result says what the next finer choice costs (host).
- R5 is a message, not a scheduler (host): a tree taking over 5 s is told in plain words.
- Unreal and the forest take the new steps too; the Unreal files that would need a recook are listed, not recooked on the Mac (host).
- R7 runs on the desktop by the host's arrangement, from the pushed branch (host).
- 50 ms is the host's choice: about 20 pictures a second on a strong laptop. The owner may move it.

## Friction

Each entry of the build's FRICTION.md and what became of it. The proposals are the host's to spec.

- **First probe measured the default beech.** Proposed: a "first picture drawn" mark in the page.
- **`families.tar.gz` lacks species 136.** Belongs to `the-library-opens-with-over-two-hundred-species`: add its file. 136 was not measured here.
- **No pass timing in the page.** `hook.js` is kept with the evidence. Proposed: a debug readout.
- **Two-minute commands, git over SSH.** The session's own setup; no repository change.
- **Two sessions on one card.** Answered by the one queue (#334), which says who holds it.
- **The browser module's size ceiling was found late.** Fixed here by one shared ranking. Little room is left under 1,400,000 bytes.
- **The before build was made three times.** Master moved; no change proposed.
- **The named reviewer was not on the account.** The host chose `gpt-6-astra`. A fault of the target list, outside this repository.
- **The colour measure needed a control.** Fixed: the plant stands before black ground.
- **A reversed blade passed five review rounds.** Fixed: a winding test, and a plant dark above and pale beneath.
- **A shader Chrome refuses and the native tests accept.** The shader is fixed. Proposed: a test that compiles every shipped shader with Chrome's rule for derivatives.

## Open Questions

- None.
