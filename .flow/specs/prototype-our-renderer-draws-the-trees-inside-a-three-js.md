---
id: prototype-our-renderer-draws-the-trees-inside-a-three-js
title: "Prototype: our renderer draws the trees inside a three.js scene"
---

## Goal

Find out whether Telperion's own renderer can draw the trees of a three.js game, inside the game's picture, with our control over how they are drawn. Owner, 25 Dec 2026: "i really wanted an efficient way to have unique trees generated on demand" and "i want ours to plugin to threejs in a way that still gives us control about how we render". Then: "yes and just go right into developing fully fledged 1.0 once prototypes confirms feasibility".

## What the code says (host, read 25 Dec 2026, nothing run)

- Our `Gpu` asks for its own adapter and device (`crates/telperion-render/src/device.rs`, `request_within`). The pinned wgpu has `Device::as_webgpu()`, `Queue::as_webgpu()` and `Texture::as_webgpu()`, which hand out the browser's own objects.
- three.js `WebGPURenderer` takes a `device` from outside (`WebGPUBackend.js`, `parameters.device`), and `ExternalTexture` wraps a browser texture.
- So the proposed order is: we make the device, three.js uses it, we draw colour and depth into textures, and three.js puts them into its picture with their depth. No copy through the processor.
- `ForestRenderer` draws a whole scene today: sky, ground, light, post and trees. `ForestRenderer::draw` takes a target and a viewport.
- 1,024 unique trees ran at about 15 ms at 1080p natively, and about 58 pictures a second in the browser, on older code. 4,000 were never tried.

## Acceptance Criteria

- **R1 One device.** A page runs three.js's `WebGPURenderer` and our forest on one device, with no validation error over 60 seconds and after a resize. If the proposed way does not work, the reason is shown and the next way is tried (a device handed to wgpu instead, for which the project's wgpu fork may be changed).
- **R2 One picture.** Moving three.js boxes and a three.js ground stand among at least 1,000 trees, each grown from its own seed. Boxes are hidden by branches and hide them correctly, near and far. Our sky, ground and post are off; the game's stay. Leaf edges against the game's scene are looked at close up.
- **R3 Light and shadow.** The game's camera and sun drive ours. Trees shade the game's ground and boxes, and a box shades a tree. If one of the two directions is too much for a prototype, it is shown for one tree and one box, with what the full way takes.
- **R4 Wind.** The trees move in our wind while the boxes move.
- **R5 Speed.** Whole pictures, three.js included, with shadows, on the RTX 3080, the card used by nothing else, from a high camera and from the ground: 1,000 trees at 1920 x 1080 and 2560 x 1440, then 4,000 trees. Median and 99 %, card memory, growing time in the browser, and script time. The bar for feasible is 1,000 unique trees at 2560 x 1440 with 99 % under 16.7 ms from the high camera; every miss is reported with where the time goes.
- **R6 On demand.** A tree is added from a seed while the scene runs, without a picture over 33 ms, and one that was removed grows back the same from its seed.
- **R7 Verdict.** RESULT.md says feasible or not, with pictures and a short clip, the size of the download, what broke, and the design proposed for the full version: the public interface, what of our renderer is reused, what is new, and in which pull requests.

## Boundaries

- A prototype on a branch: no pull request, no change to published entries, no full gate. Library code it needs changed is changed small and clean, so that it can be kept.
- No stand-ins, no copies of trees, no pictures of trees, no artificial limit on trees.
- WebGPU only. `telperion/forest` stays as the way for WebGL.
- The first user and their game are never named in the repository.

## Decision Context

- Why this and not unique trees through three.js's own meshes: the owner wants our control over drawing, and ours already has unique trees, streaming and wind.
- The host judges the verdict. If it is feasible the full version starts at once, without another question to the owner (their words above).

## Open Questions

None for the owner.
