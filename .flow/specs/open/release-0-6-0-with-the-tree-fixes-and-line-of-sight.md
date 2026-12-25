---
id: release-0-6-0-with-the-tree-fixes-and-line-of-sight
title: Release 0.6.0 with the tree fixes and line of sight
after: [a-grown-tree-s-leaves-sit-the-way-its-species-says, a-game-can-ask-how-much-of-a-target-a-tree-hides]
---

## Goal

A game developer installs `telperion` 0.6.0 from npm and gets what has been finished since 0.5.0: the fast three.js forest, better bark, leaves and light, correct leaf sizes and positions, better distant trees, and line of sight. The rest follows in 1.0.

Owner, 25 Dec 2026: "can we not just do a intermittent release now with fixed trees and los? 0.6? and then we do the rest for 1.0?" This supersedes the sentence in `telperion-1-0` that 0.6.0 is never published. The criteria of 1.0 stay as they are.

## Acceptance Criteria

- **R1** The leaf stack (#350, #376, #352, #377, #356) and line of sight are on master, and master's CI is green.
- **R2** The packed file is installed in an empty three.js project. Following only the README, one tree, a small `ThreeForest` and one line-of-sight question work. Every stumble is fixed or named.
- **R3** The changelog and a migration guide from 0.5.0 cover every change a user meets, including that the same seed grows a different tree. Texts written for 1.0 in #365 are reused where they are true of 0.6.0 and claim nothing that is not in it.
- **R4** Known limits are listed in plain words: the forest's speed from the ground, its brightness at some steps, no wind in a forest, the shadow's edge.
- **R5** `package.json` and the lockfile say 0.6.0, and all size ceilings hold. The full gate ran once with `--full` on the release commit.
- **R6** Merging the version change publishes to npm and cannot be cleanly undone, so that pull request is merged only on the owner's word for it. Afterwards npm shows 0.6.0 as latest, the installed package matches the one tested, and the tag and GitHub release name the merged commit.

## Boundaries

- No new species in the library and no count of species claimed; that is 1.0.
- npm only. The Unreal zip is not part of it: its leaf material must be cooked again and #372 is not merged.
- No announcement or message to anybody without the owner's word for that text.
- No new features. What is not finished when R1 is met waits for 1.0.

## Decision Context

- npm has 0.5.0. A game that wants the forest today has to build master itself, which needs Rust.
- The tooling, packaging fixes and package tests were made in `release-0-6-0-for-npm-and-a-linux-unreal-plugin-zip`, which is finished and changed no version.
- Owner, 25 Dec 2026, about 02:00, for R6: "yes publish 0.6.0 and work towards 1.0,0 i'll review that before publishing". The host may merge the 0.6.0 version pull request once R1 to R5 are met, review and CI are green. 1.0 is published only after the owner's own review. npm only was the host's proposal in the same conversation, and the owner did not object.
- Owner, the same night: the leaf stack may be merged ("lgtm!"), and the thin crowns at 100 m are improved as a follow-up.

## Open Questions

None.
