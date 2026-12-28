---
id: a-tree-near-by-draws-its-finest-twigs-without-full-detail
title: "A tree near by draws its finest twigs without full detail"
after: [a-birch-s-twigs-stay-fine-and-joined-at-middle-distance]
---

## Goal

In a forest only a few trees have full detail at a time. The others near the eye are drawn from their far packet, whose smallest box is a thirty-second of the tree. On a birch of 13 m at 14 m, in a picture of 1440 lines, that box is 63 pixels wide and a drawn twig strays by up to 5 pixels from the real one. The finest size, a sixty-fourth, exists and strays by one, but only a tree with full detail carries it. A tree near by should draw it before it has full detail, and without it.

## What is known

- The finest size in every packet costs 34 % more memory for 1,024 trees of the forest bench (1,278 to 1,713 MB) and was turned down (host, 28 Dec 2026). So it has to come with nearness.
- Drawn widths of twigs at 14 m, before the joined twigs, without and with the finest size: birch 2.4, 1.9 and 1.4 pixels, oak 2.2, 1.7 and 1.4, willow 1.9, 1.3 and 1.2, spruce 3.7, 3.5 and 2.4. A twig itself is 1.1 to 1.3 pixels wide.
- The near packet (`NearDetail`, `forest/hero_detail.rs`) holds all five sizes already, beside the tree's own twigs and leaves.

## Acceptance Criteria

- **R1** `[inferred]` A tree nearer than where its boxes of a thirty-second are 32 pixels wide draws the finest size, whether it has full detail or not, for as many trees as the first open question allows.
- **R2** `[inferred]` No step as the finest size arrives or leaves, by the bar of `a_birch_one_walks_up_to_takes_no_step`.
- **R3** `[inferred]` Cost before and after on the forest bench: GPU time, card memory, and time to pack and to upload.

## Boundaries

- No species case and no second kind of gathered twig.

## Open Questions

- **How many near packets fit on the card beside 1,024 trees?** *(owner: host)* Trees of the bench took 1,456 MB before any near one, of the 1.5 GB aimed at.
- **What do they cost** to pack, send and hold, whole or with the finest twigs alone? *(owner: host)*
- **How does the finest size fade in** when it comes without the tree's own twigs, whose blend it follows today? *(owner: host)*
