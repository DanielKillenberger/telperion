---
id: the-structure-of-1-0
title: "One tree, one description, wherever you ask"
---

# One tree, one description, wherever you ask

Drafted 26 Dec 2026, approved by the owner on 27 Dec 2026 with the six decisions below. Survey and design: `.flow/evidence/the-structure-of-1-0/SURVEY.md` and `DESIGN.md`.

## Goal

At 1.0 somebody who opens Telperion knows within a page where to import what. A saved tree opens in npm, C, Unreal and on the site. No door takes a tree as a numbered list. npm users change nothing.

Owner, 26 Dec 2026: "work towards the high-level structure of this entire project, see where we can simplify and unify and consolidate, make the structure really clean so people know where to import, what is separate, have very clear seams, contracts be the same for one module and the other as much as possible and make sure on a high level this is all seamless for 1.0."

This is the child of `telperion-1-0` that makes its R4 true.

## Acceptance Criteria

- **R1 Saved trees.** Every tree saved since the library began opens in every 1.x, in npm and Unreal too; its character stays, single twigs may differ (owner, 27 Dec 2026). The core opens a saved tree, a document with `schema_revision` or a bare family, and returns a complete current family. npm and C offer it; the site and the plugin use it. For every stored tree at hand, the older library candidates included, the result equals that of `library/hydrate.ts` before that file goes; each difference is listed with a reason. A newer document is refused by name. Reading a partly stated family keeps today's meaning. An old gift is changed, saved and opened again. An old link with a removed row keeps its other changes. A row that differs from the last release without a translation, or a line saying none is needed, fails a test. The bytes added to the npm Wasm are measured.
- **R2 C and Unreal by name.** No parameter is passed by position, and the numbered list is gone before the first plugin download (owner, 27 Dec 2026). A session starts from JSON or a preset's name; a batch of rows is changed in one call with one rebuild; a blend returns a family. For three species the family that reaches the grower is the same number for number from C and from npm, and counts and decoded places of wood, leaves and flowers agree. Every struct in the header is checked against Rust. The plugin refuses a library of another version. A packaged Unreal project grows, cuts and moves a tree.
- **R3 npm, added to.** `build` takes seed and age; `open`, `blend` and `compile` exist; a refusal by the core has a code, and the row where it is known; `MapInputs` and `Stalks` can be imported. A program written for 0.6.2 compiles and runs unchanged.
- **R4 Wind.** In three.js and in Unreal, two trees turned apart bend to the same named compass direction in one wind, also after a parent has been turned. The test is run on the base first; where it is green, the item is dropped and the survey corrected.
- **R5 The map.** The README and the site carry the import table of `DESIGN.md`, Part A, with only the entries that exist; `surface` and `organ` are explained there. Each npm row has a whole example, compiled against the packed package by the check that exists. One page states units and layouts of every output. No page describes a part that is gone. The exported names of the npm package are compared with a committed file.
- **R6 Lighter.** The old pictures under `experiments/` are gone from the tree and stay in the history (owner, 27 Dec 2026). The 16 example programs named nowhere stay for now. Package and plugin carry one version, checked.

## Boundaries

- One pipeline, one grower. No tree changes its shape on purpose.
- No promise of stability for the Rust interface at 1.0 (owner, 27 Dec 2026).
- No name leaves npm. `surface` and `organ` stay.
- No new layer between the core and its users, no handle for a family in C.
- No walls, cuts or neighbours for npm, no forest actor for Unreal, no `telperion/webgpu` entry here. One shape for a tree's place comes with that entry.
- The site's shared folder and the move of `packages/three` come after 1.0.
- `crates/telperion-render` and `crates/telperion-materials` are left to the lighting and bark work.

## Children, in order

1. The map goes up, dead weight goes out: R6, the table, its compiled examples and the stale pages of R5. Built first, in the pull request that brings this spec.
2. A saved tree opens everywhere: R1. After `the-size-row-acts-on-every-grown-tree-or-goes-away`.
3. C and Unreal by name: R2, R4 for Unreal (`c-and-unreal-read-a-tree-by-name`). After 2; agree with `the-film-s-unreal-forest-holds-30-pictures-a-second-at-1080p`, which works in the same files.
4. What npm lacks: R3, R4 for three.js. After 2 and `the-studio-blends-trees-by-the-core-s-rule`.
5. The promise written down: the rest of R5. After 3 and 4, with the texts of #365, as part of the 1.0 release.
6. After 1.0: the site's shared code in one place, with a test that no folder reaches across.
7. After 1.0: the npm package in one folder.

## Decision Context

- 27 Dec 2026, the owner said yes to all six questions of `DESIGN.md`, Part G:
  1. C and Unreal pass parameters by name. The numbered list goes, before the first plugin download.
  2. Every tree saved since the library began keeps opening in every 1.x, in npm and Unreal too. Its character stays; single twigs may differ.
  3. npm keeps the words `surface` and `organ`, explained on the page.
  4. No stability promise for the Rust interface at 1.0.
  5. The roughly 100 MB of old test pictures are deleted from the tree. They stay in the git history.
  6. The new renderer's entry is called `telperion/webgpu`, not `telperion/native`.
- 26 Dec 2026, survey: the 0.6.2 package refuses four of four old library trees; the site opens them. The C list changed its length 28 times since 14 Dec 2026 under one version number, and once kept its length while a row was exchanged for another.
- Opening belongs in the core and not in a shared TypeScript file, because C and Unreal open saved trees too.
- Opening and reading parameters are two operations, because a missing row means "older than this row" in one and "take the neutral value" in the other.
- Declined after review: renaming `surface` and `organ`, a family handle in C, a format number inside the family, one combined three.js entry, merged crates. Reasons in `DESIGN.md`, Parts E and I.

## Open Questions

For the builder of child 2, before anything is deleted: can the site's function load the core's Wasm for gifts?

## Goal log

- 27 Dec 2026: child 1 is on master (#416). 367 old pictures and their notes, 113 MB, are gone from the tree, the import table is in the README and on the site, and its examples are compiled by the package check.
- 27 Dec 2026: child 3 started beside child 2, which has the table for older trees. C opens older trees once that table is on master.
