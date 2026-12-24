---
id: a-shoot-keeps-its-steps-of-32-and-128-triangles
title: A shoot keeps its steps of 32 and 128 triangles
after: [every-library-tree-opens-and-turns-smoothly-in-the-browser, needle-steps-take-the-same-light]
---

## Goal

A Norway spruce shoot is drawn with 6, 64, 480, 580 or 2,336 triangles. Between 64 and 480, and between 6 and 64, there is nothing. In the film's Unreal forest most distant spruce shoots are about 26 pixels wide and take 64 triangles, but the ones a little nearer take 480, so letting the plugin choose cost 14 ms more. The film therefore fixes its conifers by hand: most copies to the 6-triangle card, some to 64 triangles, and the single trees behind the glade to a mesh of its own with 40. They read as broad straight bars. This closes both gaps, in the core's one list of steps, for every tree made of shoots.

## Acceptance Criteria

- **R1:** Norway spruce has steps of 32 and 128 triangles, and Scots pine one of 32. Below its finest level, no shipped tree's shoot jumps by more than four times where a step exists that fits between.
- **R2:** Every level that was there keeps its triangles and its error, on all shipped trees and on the library.
- **R3:** The new steps keep the cover and the light of the finest shoot within the limits of `element_steps`: cover 5 %, light 6 % over all suns and 8 % under one.
- **R4:** The film draws its distant conifers with their own shoots at the step the plugin chooses, without its three overrides, and the time is given with occlusion culling on and the light at 24, as the owner chose on 24 Dec 2026. At 1080p nobody can tell that a background spruce is simplified (owner's bar, 24 Dec 2026). The film's own files are not changed; the change goes to its owner as a patch.
- **R5:** Stills of a spruce and of the film before and after show no worse shoot at the distance where a new step is drawn.

## Boundaries

- No texture and no card: a new step is made of parts of the shoot itself, by the rules `steps.rs` already holds.
- The film's light, sun and culling stay as they are.
- The light of needles thinner than a pixel is a fault of the shader, found on the way. It is the change `needle-steps-take-the-same-light`.

## Decision Context

**Why the steps were missing.** The core builds them for every shoot and then drops them. A step's error is how far its widened blades stand off the needles they replace: 12.9 mm for the spruce's 32 blades. The grower's level of 64 triangles is a pod of 16 spikes, and its error is a share of the shoot's own width: 5.4 mm. By those numbers the pod is nearer to the full shoot than twice as many blades, and the rule "each level nearer than every cheaper one" drops the blades.

**What was chosen.** The levels stay, and a gap of more than four times gets the step nearest its middle, with an error between its neighbours', as far along as its triangles are. For spruce: 32 triangles at 6.3 mm and 128 at 3.9 mm.

**What the new steps are made of.** Eight six-cornered blades, the 32 triangles the ladder already had, hide only 87 % of the sky from one side, where the test asks for 93 %. The new steps use spindles instead: two triangles from a needle's base over its middle to its tip, so 32 triangles draw 16 needles and 128 draw 64. Each is turned four times against all the others. They pass on every side.

**Where it stands.** On master and the needle light (`needle-steps-take-the-same-light`), without which the new spruce steps read up to 0.27 too bright under one sun, against the limit of 0.08. #357 came before both (host, 24 Dec 2026) and is on master. A pine step older than this change, 828 triangles, is still over the limit with it: 0.106. Not on the leaf-length change (#350), which waits for the owner. The turned parts come from there; only the spindles use them here, so the blades that were there lie as they did.

**A step that faces another way is left out.** A spray of flat scales faces two ways, and the 16 scales a step picks cannot be turned to make up for those left out, so its coarsest step read 0.102 under one sun. The core compares how the step's triangles face with how the finest level's do. Spruce and pine stand 0.01 to 0.04 off, the scales 0.15 to 0.18, and the limit is 0.1. The scales thereby keep the ladder they have on master, with two finer steps lost that had passed. No shipped species has such foliage.

**What was not.** Measuring the pod as the steps are measured would be more honest. It gives about 23 mm, moves the pod four times farther away and makes every distant needle tree several times dearer.

**Scots pine gets no step of 128.** Its 64 and 256 are four times apart, which is no gap by the rule. Its 128 was left out on purpose for its light in the change before this one.

## Open Questions

None.
