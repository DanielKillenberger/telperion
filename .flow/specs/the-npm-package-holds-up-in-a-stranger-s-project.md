---
id: the-npm-package-holds-up-in-a-stranger-s-project
title: "The npm package holds up in a stranger's project"
---

## Goal

Someone who installs `telperion` in their own TypeScript and three.js project gets no puzzling failure from the package itself. Four stumbles were found on 24 Dec 2026 by following the README in an empty folder (`.flow/evidence/telperion-1-0/FIRST-TEN-MINUTES.md` on branch `release-1-0-texts`).

## Acceptance Criteria

- **R1** A tree that needs the TSL materials (the Yoshino cherry is the shipped case), drawn by `WebGPURenderer` without `{ tsl }`, is refused at the first point where the package can know the renderer, by a named error that says which option to pass.
- **R2** The type declarations of every package entry compile in a project with `module: nodenext`, and in one with `moduleResolution: bundler`. A test compiles a small consumer of the packed tarball both ways; it is red on today's master for nodenext.
- **R3** `@types/three` is named as an optional peer with the range that matches the supported three.js versions.
- **R4** No link in the README that npm shows is dead: links to files outside the tarball point to the repository. A cheap check in the package test keeps it so.
- **R5** Every size ceiling holds.

## Boundaries

- No version change and nothing is published.
- The README's text and order belong to the 1.0 texts pull request (#365); here only its links change, and that pull request takes them in.
- No new option, no change to generated trees.

## Decision Context

- 24 Dec 2026, host: all four are fixed before 1.0, because a published package cannot be taken back and the first ten minutes decide whether somebody stays.
- 24 Dec 2026, host: the README stays one file for GitHub and npm. A second, shorter one would drift.
- Measured by the builder of #364 and #365, not checked again by the host. Reproduce each stumble before fixing it.
- 24 Dec 2026, R1 corrected after a run on three.js 0.187 and 0.188 with a real `WebGPURenderer`: `buildThreeTree`, `tree.ready`, `renderer.init()` and `scene.add` pass, and `renderer.compileAsync` and the first `render` already refuse with a named error. `buildThreeTree` gets no renderer, and three.js first hands it over in the mesh's `onBeforeRender`, where the check sits. The host's answer: R1 counts as met; the message now shows the call to write, and `packages/three/README.md` names `compileAsync`. Refusing at build would refuse every WebGL user, and a renderer option is a new option.
- 24 Dec 2026, builder: the declarations get their `.js` endings after `tsc`, in `scripts/build-declarations.mjs`, so no source import changes. The eight README links to reports that were removed point to the last commit that had them.

## Open Questions

None.
