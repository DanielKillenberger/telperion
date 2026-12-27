---
id: a-shrub-with-opposite-shoots-builds-with-its-steps
title: "A shrub with opposite shoots builds with its steps"
---

# A shrub with opposite shoots builds with its steps

## Goal

Every point of the tree space builds, with the steps of detail as without them. Today a rosemary laid over the ordinary tree stops with `Maximum call stack size exceeded` when a game asks for its surface and its steps; without the steps it builds. Found by the builder of #443, 27 Dec 2026.

## Measured before

On master 490291c00, through the npm module's own Wasm, each build on a fresh engine:

- `crates/telperion-core/tests/rosemary.json` over the ordinary tree with `surface`, `foliage` and `steps`, seeds 1 to 30: 24 stop. With `steps` alone, seeds 1 to 40, none does.
- The smaller rosemary of the render tests, seeds 1 to 30: none stops.

**The cause is not depth.** Beside the surface the tree's twigs come gathered: one stick for all in a box, and where that is thicker than wood drawn as it is, those of boxes half as wide, until a twig is alone. Two opposite shoots leave their joint on the same first stretch, bit for bit. Together they are too thick and no box parts them, so `gathered` called itself for ever.

**A second way in, not yet met by a tree:** `halved` parts a box at its middle. Between two neighbouring 64-bit numbers the middle rounds to one of them, at times to the higher, and both points then fall in the first half: the same box again, for ever. The groups of leaves are parted down to single ones and could meet it.

**A third, in `telperion/sight`:** it passed every limb of a tree as arguments of one call, `Math.min(...)`. Node stops between 120,000 and 130,000 of them with the same message. No real tree was seen to have as many.

## Acceptance Criteria

- **R1:** The rosemary builds with its surface and steps at seeds 1 to 30; a test in the core and one through the npm module hold it.
- **R2:** `[inferred]` Twigs in one place end the parting at once, each a stick of its own width. No limit on depth or count is set.
- **R3:** `[inferred]` A box that holds two places some computable distance apart parts, also between neighbouring numbers; places nearer than that, under 1e-150 m, count as one and end the parting. A parting some 1,500 boxes deep runs on a stack of 1 MiB.
- **R4:** `[inferred]` The steps of the 11 shipped species at 6 and 14 years are the same byte for byte.
- **R5:** `[inferred]` A sight object is made of a tree with 150,000 limbs.
- **R6:** What else calls itself between the core and the packages is listed here with what bounds it.

## Boundaries

- How twigs are gathered, and at which width, is unchanged.
- An engine whose build was stopped by a fault inside the Wasm answers later builds with `unreachable`. That was seen here and is not mended: it is another matter.

## Decision Context

**Built:** `gathered` keeps the boxes still to do in a list, not on the stack, and stops where the twigs of a box have one middle. Each is then its own stick. One stick for both would be twice as thick as what is seen there, since they cover the same place.

**Results:** all 24 seeds build. The 58 other builds compared (22 of shipped species, 36 of the two rosemaries) have the same steps and twigs byte for byte. The Wasm grows by 1,753 bytes, 0.1 %.

**What calls itself (R6),** read from the call graph of both Wasm files, so that rings of several functions show too, and from the packages' TypeScript; calls through a pointer in the Wasm do not show:

| Where | Bounded by |
|---|---|
| `boxes::halves`, `Solid::part` | halving a side: the digits of a number, not the size of the tree |
| `twigs::grow_shoot` | three orders of twig |
| `samples::sample_unshaped` | the order of branching, which has no fixed limit: 10 was the deepest seen, on the 11 species and three shrubs of up to 80 years and 163,533 nodes |
| `params` and `serde_json` | the depth of the JSON, 128 at most |
| `limbs` in `src/sight` | halving the count of limbs: 17 for 150,000 |
| cells of leaves in `packages/three` (`near`, `clear`, `dispose`) | halving a side, down to one leaf: the digits of a 32-bit number |
| `lay` and `difference` in `packages/render/look.ts` | the depth of a family |
| sorting, freeing memory, panics | the standard library |

Outside a tree's build, `has_null` in the Studio's measures is bounded by its JSON.

In the packages' TypeScript the limbs were the only spread as long as a tree is large. The others hold a few items: two halves, three sides, a model's own meshes.

## Open Questions

None.
