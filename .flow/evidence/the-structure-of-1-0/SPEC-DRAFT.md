---
id: the-structure-of-1-0
title: "One tree, one description, wherever you ask"
after: [the-size-row-acts-on-every-grown-tree-or-goes-away]
---

# One tree, one description, wherever you ask

Draft of 26 Dec 2026 for the host to publish. Survey and design: `.flow/evidence/the-structure-of-1-0/SURVEY.md` and `DESIGN.md`. The breaking parts (R3, R4) wait for the owner's word.

## Goal

At 1.0 somebody who opens Telperion knows within a page where to import what. A tree is described the same way in npm, C, Unreal and the site, a saved tree opens in all of them, and these seams are held by tests.

Owner, 26 Dec 2026: "work towards the high-level structure of this entire project, see where we can simplify and unify and consolidate, make the structure really clean so people know where to import, what is separate, have very clear seams, contracts be the same for one module and the other as much as possible and make sure on a high level this is all seamless for 1.0."

This is the child of `telperion-1-0` that makes its R4 true.

## Acceptance Criteria

- **R1 Saved trees.** The core opens every family the library, the gifts and the exports have stored, in npm, C, Unreal and `tune`, with one reader. For every stored family its result equals that of `library/hydrate.ts` before that file is deleted; each difference is listed with a reason. A family carries `format`. A missing row in a file with a format is refused by name unless the parameter table knows it is younger. A newer format is refused by name. Adding or removing a row without saying what it means for older trees does not compile. The bytes added to the npm Wasm are measured.
- **R2 npm, additive.** `build` takes `seed` and `age`; `open`, `blend` and `compile` exist on the engine; a refusal is a `TelperionError` with code and path; sight takes the forest's matrix; types reachable from an output can be imported. A program written for 0.6.2 compiles and runs unchanged on this version, except where it checks for `RangeError` or `TypeError`.
- **R3 npm names (owner decides).** `wood`, `foliage`, `flowers` everywhere. One published version knows old and new names. 1.0 knows the new ones, and the migration guide lists each pair.
- **R4 C and Unreal (owner decides).** No parameter is passed by position. A family is made from a preset or JSON, its rows are read and set by path, two are blended. For three species a tree grown through C has the bytes of the one grown through npm from the same family, seed and age on the same machine, or the difference is explained by a run. Every struct in the header is checked against Rust for size and offsets. The plugin refuses a library of another version. A packaged Unreal project still grows, cuts and moves a tree.
- **R5 Wind.** Two trees turned apart bend to the same side of the world in one wind, in three.js and in Unreal. The test is red on the base first; where it is green, the item is dropped and the survey corrected.
- **R6 The front page.** The README opens with the import table of `DESIGN.md`, Part A. Each row has one whole example that is compiled against the packed package. No page describes a part that is gone.
- **R7 Seams.** A test holds which TypeScript folder may import which; today's crossings are its list, and the list may only shrink. A test compares the exported names and types of the npm package with a committed file. Package, crates and plugin carry one version, checked.
- **R8 Lighter.** What no code, test, guide or person uses is gone: the old pictures under `experiments/`, unclaimed examples, unused C functions.

## Boundaries

- One pipeline, one grower. No tree's shape changes on purpose.
- No new layer between core and its users.
- No walls, cuts or neighbours for npm, no forest actor for Unreal, no `telperion/webgpu` entry here. Each is a feature with its own spec.
- The site's shared folder and the move of `packages/three` may come after 1.0 and do not hold it.
- `crates/telperion-render` and `crates/telperion-materials` are left to the lighting and bark work, apart from unclaimed examples.

## Children, in order

1. Fences up and dead weight out: R7 without the npm comparison, R8.
2. A saved tree opens everywhere: R1. Beside 1.
3. npm speaks one language and still knows the old words: R2, first half of R3, R5 for three.js. After 2 and `the-studio-blends-trees-by-the-core-s-rule`.
4. C and Unreal by name: R4, R5 for Unreal. After 2.
5. The front page: R6. After 3 and 4; takes over the texts of #365.
6. The promise: second half of R3, the npm comparison of R7. With the 1.0 release, after a published version that contains 3.
7. The site's shared code in one place. May follow 1.0.
8. The npm package in one folder, unused page functions out. May follow 1.0.

## Decision Context

- 26 Dec 2026, survey: the 0.6.2 package refuses four of four old library trees; the site opens them. It grows a cherry without flowers where the site grows 13,245. The C list changed its length twelve times in December while its version stayed 1.
- The upgrade belongs in the core and not in a shared TypeScript file, because Unreal and `tune` read saved trees too.
- Seed and age stay inside the family as well: every saved tree has them there.
- Declined: one combined three.js entry, merged crates, turning C's step order round. Reasons in `DESIGN.md`, Part E.

## Open Questions

For the owner: the six decisions in `DESIGN.md`, Part G.
