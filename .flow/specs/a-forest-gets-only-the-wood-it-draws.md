---
id: a-forest-gets-only-the-wood-it-draws
title: A forest gets only the wood it draws
---

## Goal

`telperion/forest` draws a tree's thin wood as gathered twigs and throws the same wood's own triangles away as soon as it is given them: in a spruce of 30 years 94 % of them, half of what one model weighs on the page. A page can now ask the core for the limbs alone. The owner said yes to this deletion on 27 Dec 2026.

## Acceptance Criteria

- **R1:** `engine.build` takes `surface: "limbs"` beside `steps` and gives the triangles the forest would have kept, with the whole tree's bounds; every other output is the same. Without `steps` it is refused by name.
- **R2:** A forest looks the same to the byte whether its models carry the whole wood or the limbs, near trees and their shadows among it.
- **R3:** The memory of a model on the page is measured before and after, and a spruce of 30 years takes at most 35 MiB, from 61.
- **R4:** The example forest and every documented forest ask for the limbs. `surface: true` works as before.

## Boundaries

- No default changes: `true` is the whole wood, for `buildThreeTree`, exports and every tree drawn alone.
- The core's own memory and time stay as they are (Decision Context).
- The renderer and the headless program do not change.

## Decision Context

- **Cut after the build, not left unbuilt.** The core sweeps the whole wood, then keeps the limbs before anything crosses to the page. The bark's joints, seams, girths and the bounds come from the whole tree, so building only the limbs would have to prove each of them unchanged. What the owner asked for, the page's memory, falls either way; the core's peak does not.
- **The caller asks.** The core cannot tell whether a page will also draw the tree alone, so the forest's documentation asks for `"limbs"` and the forest still takes whole wood, which it cuts itself.
- **One threshold.** The limit is `steps.twigs.under`, and the core judges a corner by the rounded girth the page gets, as `limbsOf` does, so both keep the same triangles.
- Figures: `.flow/evidence/a-forest-gets-only-the-wood-it-draws/RESULT.md`.

## Open Questions

None.
