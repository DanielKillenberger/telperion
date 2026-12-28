---
id: release-0-7-0-is-rehearsed
title: Release 0.7.0 is rehearsed and a game developer can read what to change
after: [release-0-6-0-with-the-tree-fixes-and-line-of-sight]
---

## Goal

The day 0.7.0 is published holds no surprises. The release check has run whole once, the package has been installed and used as a stranger would, and a game developer coming from 0.6.x finds in one short page what to change. Nothing is published, tagged or uploaded, and no version is raised.

## Acceptance Criteria

- **R1:** Every part of `npm run release:check` has run on one commit, in pieces that share the card. Each result is written down with its time, and each red one has its cause.
- **R2:** The packed file is installed in an empty project. Every import the README names runs from it, and one tree, a small forest, and the light, bark, marks and stalks up close are drawn on the card and looked at.
- **R3:** The public names of JavaScript, C and Unreal are compared with 0.6.2 as npm has it, and with its tag. Every name that is gone or renamed stands in `docs/migration-0.7.0.md`, with what an old saved tree does.
- **R4:** `CHANGELOG.md` has an opening for the release page and names every change R3 found.
- **R5:** Small obvious faults the rehearsal finds are mended here. Anything that changes what the product does goes to the host.

## Boundaries

- No Unreal build and no Unreal editor: that card and memory are given out separately. What it needs is listed.
- No engine or renderer change. No version, tag or release workflow.
- The guide is a draft until the release. Work that lands after it adds its own lines, and the affected checks run again.

## Decision Context

- Rehearsed on `28693f87d`. #471 and #472 landed meanwhile; the guide and the changelog cover them, the check's results do not.
- **The newest-three.js check was red for its limit.** One young oak with its maps and without them differed by 3.1 % in blue on three.js 0.188, at most 3 % allowed. Eight oaks by seed, on both versions: 1.1 to 2.1 % on 0.187, and each oak 0.8 to 1.0 points more on 0.188, 3.2 % at most. On the package of 0.6.2 the same step between the versions is there (2.3 % for the same oak). 0.188 mirrors the sky, 0.187 does not, and the test next to it already allows for that. So 0.188 is given 4 % and 0.187 keeps 3 %.
- **What the number hides.** With the leaves away, the wood alone differs more between maps and no maps than in 0.6.2: 12 to 17 % in red where it was 6 to 9 %. The wood is dark there and a small part of the picture. Not mended here: it is how the bark looks.
- Host, 28 Dec 2026: the grown trees' steps are not run to their end here, because growth still changes and the result would not count. They run once on the last commit before the release, in the parts that `the-grown-trees-steps-are-measured-in-parts-of-ten-minutes` builds. The 4 % for 0.188 is accepted for the reason above.

## Outcome

- **R1, but for the grown trees' steps** (stopped at 8 trees of 140 by the host's word). Green: the drawing tests afresh (220, 180 and 228 s with waiting for the card), the sky's bake, every shader through Tint, the steps of a bare tree. Red: the newest three.js, mended here, and the explorer's opening pictures, which were older than the engine. Drawn again they look the same; they are committed after the last engine change.
- **R2:** every example of the README's import table ran from the packed file, and bark, marks, leaves and stalks were looked at under both renderers.
- **R3, R4:** `docs/migration-0.7.0.md` and the changelog. All eleven trees of 0.6.2 are refused by `build` and opened by `engine.open`.
- **R5:** the README's line on saved trees and its first picture, the Unreal page's version of npm, the check on three.js 0.188.
- **Before the release:** lines in the guide for what still lands, the opening pictures, the steps, one version in `package.json` and `Telperion.uplugin`, and Unreal: `ue-visual-qa.sh`, its `--tree-checks`, `ue-release-zip.sh` and the zip in a blank project.

## Friction

- The release check could not share the card: 25 minutes for scripts of my own. Goes into the steps' spec.
- `--newest` stopped at the first red suite: 3 minutes. Goes into the steps' spec.
- A headless page drawing with `WebGPURenderer` in a loop is white in a screenshot, also without a tree; the canvas read right after a drawing is not. 15 minutes. A line in `docs/gpu-tests.md` with the steps' pull request.
