---
id: wood-never-goes-missing-while-its-buffer-grows
title: Wood never goes missing while its buffer grows
after: [lighting-the-forest-s-leaves-takes-half-the-card-s-time]
---

# Wood never goes missing while its buffer grows

## Goal

No picture of the forest lacks a trunk or branch because the room for the wood was too small in that picture.

## What is known, and how

Measured on 26 Dec 2026 with 1,000 trees at 2560x1440 (`.flow/evidence/the-forest-does-no-work-twice-while-nothing-changed/RESULT.md`). When a tessellation output turns out too small it is made larger, and until then the pictures lack the wood that came last. In one run on the ground this happened 7 times before #394 and 29 times with it; from above once and 8 times. Each buffer keeps the most it ever held, so it happens as a view is first seen and not again.

Not known: how many pictures each growth takes, how much wood is missing in them, and whether a person sees it.

## Acceptance Criteria

- **R1:** First it is measured what is missing, for how many pictures, with the worst picture kept.
- **R2:** A test turns a camera through a forest whose buffers start too small and finds no picture with less wood than the same picture drawn with ample room. It is red on master.
- **R3:** Card memory for the 1,000 trees does not rise by more than 0.05 GB, and the slow turn is not slower by more than 0.2 ms.

## Boundaries

- No new cap on wood. A device that lacks the memory is refused by name, as today.

## Decision Context

- 26 Dec 2026, host: #394 was merged with this named, because it saves 8 to 9 ms while turning and the fault is older than it.
- A candidate, not tested: a group whose new wood does not fit keeps showing its last wood for that picture.

## Open Questions

None.
