# Result: gift tree designer with trunk face carving

Every sheet below was inspected image by image. Raw stills stay in ignored `raw/`.

## Native render proof (R5)

`native-carving-sheet.jpg`, from `CARVING_STILLS=<dir> cargo test --profile ci -p telperion-render --test trunk_carving` (synthetic face from `tests/common/face.rs`, 480 × 480 each):

| top row | single tree, uncarved control | single tree, carved | single tree from behind, carved (byte-identical to uncarved; test asserts it) |
| --- | --- | --- | --- |
| bottom row | forest hero, uncarved control | forest hero, carved | forest mid LOD, carved |

The face reads in relief and burn under the sun, shadow and sky light; uncarved trees and the carved tree's far side are unchanged, and the forest neighbour stays uncarved (asserted).

## Live browser proof (R3, R4, R5)

`live-desktop-sheet.jpg` (1280 × 900) and `live-phone-sheet.jpg` (390 × 844), from `npm run test:gift` against `wrangler pages dev dist-site --binding LOCAL_DEV=true` with local D1, offline designer, headless Chromium on the RTX 3080 (Vulkan WebGPU). The MergeFoundry browser has no WebGPU adapter (FRICTION.md).

Desktop, left to right, top to bottom: a chip grows a weeping willow live; a synthetic portrait carved on the trunk with the camera flown to it; the planted certificate with snapshot, dedication and clue; `/landscape?gift=<id>` with the finder ("Cool … Getting warmer"); after "Take me there", the planted willow in its valley clearing with the face carved ("Hot!"); the face step at Style 0.9 (wood-burned). Phone: design, grown oak, face step (face lifted above the sheet), certificate, valley finder under the HUD.

Run result: 0 page errors, 0 console errors; reply, clue and finder link returned.

## Defects the live run found and fixed

- `/gift/* /gift.html 200` was 308'd to `/gift` by Pages, dropping the token: now `/gift/* /gift 200`.
- The finder read the clearings before the render Wasm loaded and crashed `/landscape?gift=…`: it mounts once the renderer is ready.
- The finder covered the HUD; the desktop panel stretched to full height; the empty stage framed the scale figure's legs; the phone face step hid the carving under the sheet; phone step pills wrapped. All fixed and re-shot.
