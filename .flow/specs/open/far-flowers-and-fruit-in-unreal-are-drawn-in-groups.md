---
id: far-flowers-and-fruit-in-unreal-are-drawn-in-groups
title: Far flowers and fruit in Unreal are drawn in groups
---

## Goal

A cherry in full bloom, or in fruit, costs little more in Unreal than the same cherry without. Owner, 30 Dec 2026, on the figures below: "hm we really need more speed on fruit and flowers. 70ms per frame is way too slow?"

## What is known, and how

- Measured 30 Dec 2026 on a quiet machine, RTX 3080, Unreal 5.9, 1920 x 1080, nine Yoshino cherries of 40 years with 1.1 million flowers together, with the cheaper far flower of pull request #602, medians in ms a frame:

| | 15 m | 40 m |
|---|---|---|
| no flowers, no fruit | 23.5 to 25.5 | 13.6 to 14.5 |
| in bloom | 74.1 | 72.1 |
| in fruit | 52.7 | 49.9 |

- The flowers cost about as much at 40 m as at 15 m, so what they cost does not fall with their size on the screen. The spec of #602 found the cost to follow the number of corners: about 1.7 ms for one corner on every flower, and little for triangles and pixels.
- The plugin draws each flower and fruit by itself at every distance. Our own forest renderer does not: it draws the core's groups, in which fewer, larger flowers stand for many (`a-tree-in-blossom-blossoms-at-every-distance-in-our-forest`; `crates/telperion-core/src/pipeline/steps.rs`).
- Unknown: how the cost splits between the depth, colour, motion and shadow passes; how many flowers are drawn that nothing can show (behind the crown, off the screen, in shadow only); what the core's groups cost and look like in Unreal.

## Acceptance Criteria

- **R1:** Before a cure is built, the cost of the flowers in bloom at 15 and 40 m is split by pass, with the number of flowers and corners each pass handles, and goes to the host with the order of work. Trials that switch off one thing at a time (shadows, wind, motion vectors) give the most each could save.
- **R2:** `[host]` On the same nine cherries, camera and card, flowers or fruit add at most 4 ms a frame at 40 m and at most 8 ms at 15 m. A miss is reported with its numbers and its cause; the bar is not moved to meet the result.
- **R3:** The cost falls with distance: at 80 m the flowers cost less than at 40 m.
- **R4:** The crown looks the same. Mean colour within 2 of 255 and the share of bright pixels within a point of each flower drawn by itself, at 15, 25, 40 and 80 m, sun behind and ahead, in bloom and in fruit; and large pictures side by side for the host.
- **R5:** No popping and no added flicker while the eye walks from 80 m to 5 m, in wind and still. The season plays the same near and far.
- **R6:** No single frame grows by more than 5 ms when nine trees change group or season.
- **R7:** The same nine cherries are measured in the browser's forest at the same distances and size, with and without flowers, and reported here. If flowers are dear there as well, that becomes a spec of its own.

## Boundaries

- The groups are the grown tree's own flowers, by the rule its leaves and the forest renderer already follow. No pictures of crowns, no stand-ins, no flowers left out of the near tree.
- No species is named. Parameters stay as they are.
- The gain is in the plugin or the core, for every user, not in the settings of one scene.
- The cost of the trees without flowers is not part of this.

## Decision Context

- 30 Dec 2026, host: #602 stays in 0.8.0, since it is cheaper than what users have today. This follows for 0.9.
- 30 Dec 2026, host: corners of the single flower are nearly used up (45 to 25), so the number of flowers drawn has to fall next. R1 comes first because the share of the shadows is not known.
- The figures of R2 are the host's choice; the owner may move them.

## Open Questions

- Whether the core's groups serve Unreal as they are, or need more steps between one flower and the first group.
