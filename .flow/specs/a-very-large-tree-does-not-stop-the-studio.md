---
id: a-very-large-tree-does-not-stop-the-studio
title: A very large tree does not stop the Studio
after: the-explorer-shows-trees-no-known-tree-resembles-and-soon
---

# A very large tree does not stop the Studio, and a sheet stands in four seconds

## Goal

While a tree of any size arrives on the Studio's stage, the page goes on answering: it scrolls, a button gives way at once. Today the page stands still for about 9 ms per megabyte of tree, two seconds for the largest seen.

## What is known, and how

Run on 27 Dec 2026. A grown tree reaches the page as one packet, and `submitStudio` takes it in one go on the page's own thread. In a browser, 198 MB held the page for 2.0 s; over 35 MB it is longer than 0.3 s. Of 116 of the explorer's new trees, 16 are over 35 MB, 14 of them slow growers.

One tree of 195 MB with 1.7 million curve points, natively, on a loaded machine: reading the packet 172 ms, checking it 17 ms, its wind 329 ms, packing points 71 ms and clusters 68 ms, asking how fine its wood is wanted 212 ms. No one step is the cause.

Read in the code: near trees of a landscape are already made ready off the page's thread and placed on the card in pieces (`forest/near_pack.rs`, `forest/hero_pool/place.rs`). The Studio's stage does not use it.

The explorer's sheets of twelve new trees stood in 6.6 s in the middle of ten sheets (3.1 to 11.1 s) on a machine at load 25; the aim was 4 s. While a large tree arrives no other tree of the sheet is drawn, so part of that wait is this same stop; how large a part is not measured.

The explorer's likeness reads structure and not outline. Of ten sheets judged by eye, four had two trees a passer-by could name, where one is allowed: umbrella thorns, a flowering cherry, a beech, an oak, a blue cedar, a cedar and a birch among them, most at a distance of 1.6 to 2.6 (`.flow/evidence/the-explorer-shows-trees-no-known-tree-resembles-and-soon/RESULT.md`).

Not tried: how much of `submit_inner` can be made ready in the worker as it is.

## Acceptance Criteria

- **R1:** While a tree of 200 MB arrives on the stage, the page never stands still for longer than 0.1 s on this machine, and 0.3 s at phone size slowed four times. Measured in a browser on a real card, before and after.
- **R2:** The picture of a tree is the same as before, for a small, a large and a flowering tree.
- **R3:** The first picture of a small tree comes no later than before.
- **R4:** Memory while a large tree arrives does not rise above what it is today.
- **R5:** Twelve new trees of the explorer stand within 4 s in the middle of ten sheets, on this machine when it is quiet.
- **R6:** The explorer's likeness also weighs a tree's outline, so that at most 1 of 12 trees on a sheet reads as a known kind, judged by eye on 10 sheets. It is checked on the 49 pairs the likeness was checked on, and on the twelve trees counted in that spec's RESULT.md.

## Boundaries

- The Studio and the landscape share one way of making a tree ready; no second one is written.
- No tree is thinned or refused for its size.

## Decision Context

- 27 Dec 2026: found while the explorer's sheets were made faster. The same day the host moved that work's two missed aims here: no stop over 0.3 s, and twelve trees in 4 s; and the outline, for the sheets with two known-looking trees.

## Open Questions

None.
