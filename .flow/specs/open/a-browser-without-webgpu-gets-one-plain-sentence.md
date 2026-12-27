---
id: a-browser-without-webgpu-gets-one-plain-sentence
title: A browser without WebGPU gets one plain sentence
after: [every-new-tree-in-the-library-is-free-for-anyone]
---

## Goal

A visitor whose browser has no WebGPU sees the explorer's pictures and one plain sentence, not the renderer's own words.

Host, 27 Dec 2026, from the live site: on a phone the box "Error: WebGPU is unavailable: No suitable graphics adapter found; noop support not compiled in, vulkan ..." with "Retry build" lay over the notice and the first picture, and `/studio/` said "Unknown route: /studio. Showing the default tree."

## Acceptance Criteria

- **R1 (sheet):** Without WebGPU the sheet shows its pictures and its one notice. No error box, no renderer words, no retry.
- **R2 (tree):** A tree opened there, from the sheet or by its link, is its picture where the sheet has one, one sentence, and the way back. Nothing on it that cannot work.
- **R3 (`/studio`):** `/studio` and `/studio/` open the Studio on its default tree and say nothing about it.
- **R4 (sizes):** R1 to R3 are walked at 1280x900, 390x844 and 375x812 without a graphics card, in CI.

## Boundaries

- Known trees keep their WebGPU help card with its folded details, which the owner accepted earlier.
