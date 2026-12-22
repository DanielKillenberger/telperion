---
id: photo-mode-in-the-studio
title: Photo mode in the Studio
---

# Photo mode in the Studio

## Goal

Frame a tree, press the shutter, get one high-quality picture. Asked for by a friend of the owner, 22 Dec 2026: "render a high-quality picture in a certain perspective. Maybe we could do path tracing and all kinds of expensive render strategies on the web UI".

## Proposed shape (host)

1. **Step 1, today's renderer:** camera controls (focal length, blur, exposure), sun position, hidden controls, PNG export at chosen size. Many slightly shifted frames are averaged for smooth edges, soft shadows and background blur.
2. **Step 2, path tracing:** written as WebGPU compute, since browsers give pages no access to ray tracing hardware. Runs in small slices, sharpens while the person watches, can be stopped at any time. One tree first, then small groups.

**Firm rule:** every leaf in the photo is the same unique leaf as in the live view. The outline is stored once and reshaped for each leaf from its seed, so exact copies would lose this. Two ways to test on one oak: build each visible leaf in full, or reshape a leaf when a ray reaches it.

## Risks

- Materials that look different in the two renderers.
- Noise in dense crowns; a denoiser is probably needed.
- Memory on phones. A device that cannot do step 2 keeps step 1.

## Acceptance Criteria

- **R1** Step 1 ships alone and exports a picture that matches the framed view.
- **R2** Before step 2 is promised, one oak is measured for speed and memory both ways.
- **R3** Step 2 passes a side-by-side check against the live view: same leaves, same bark, same colours under the same light.

## Decision Context

- Owner, 22 Dec 2026: "maybe actually let's park that for now".
- Host: start after the bark and limb fixes, since a photo shows those faults more clearly. A path tracer also gives a reference to check the live view against.

## Open Questions

- Whether step 1 gets its own screen or lives in the hidden-controls state.
