---
id: release-0-8-0-is-rehearsed
title: Release 0.8.0 is rehearsed and its text is ready
after: [release-0-7-0-is-rehearsed]
---

## Goal

The pull request that raises the version to 0.8.0 takes minutes. The package has been installed and used as a stranger would, a project written for 0.7.0 has been moved by the guide alone, and the changelog says first what a user must change. Nothing is published, tagged or uploaded, and no version is raised.

## Acceptance Criteria

- **R1:** The packed file is installed in an empty project and used by the README alone: the first tree, the small forest, a cut with its list of pieces, and a saved tree opened. The pictures are looked at.
- **R2:** A project that runs on 0.7.0 from npm is moved by the guide alone, and runs. The public names of JavaScript, C and Unreal are compared with `v0.7.0`; what a user must change stands in the guide.
- **R3:** The guide is `docs/migration-0.8.0.md`, and every link to it holds.
- **R4:** The unreleased part of `CHANGELOG.md` has an opening for the release page, then what a user must change, what looks different, and what is new. No entry is lost, and no entry claims a number the repository has no record of.
- **R5:** `scripts/ue-release-zip.sh` is read against `docs/unreal-plugin.md`, and run when the host gives it the card and the processor.
- **R6:** Wrong texts are mended here. A fault in code goes to the host with the smallest case that shows it.

## Boundaries

- No version, tag, publication or dispatched workflow. The pull request for the version waits for the owner.
- No engine, renderer or plugin change, but for the leaf's old map numbers, which the host asked for on 30 Dec 2026.
- No speed is compared: the computer is shared.
- The guide and the changelog describe master. #606, #605, #596, #601 and #602 bring entries of their own; they were sorted in on the merged head.

## Decision Context

- **#608 is the release itself** (host, 30 Dec 2026): it raises the version, so that one head is tested once. It stays a draft and is merged only on the owner's yes, because the merge publishes. This replaces the first boundary's word on the version; no tag, publication or dispatched workflow is made here.
- Rehearsed on `dd7f66232`; `96285831d` (#575) changes the website alone. The text describes `b03d27a5f`, which has #605 with #596, #606 with #601, and #602 with #610 and #611. There the package was built again, the eleven trees and their kept leaves measured again, and the zip built and opened.
- **A tree saved with 0.7.0 needs `open`.** `build` takes the file and says nothing, but a leaf row that is missing gets its default, and `lobeBluntness` is 0, a pointed lobe. The smallest case, in Node: `build(old)` bears 29,640 leaves for the oak as 0.7.0 saved it, `build(open(old))` 25,580, and `build(old)` with `lobeBluntness` 1 as many. Of the eleven trees the oak, the Japanese maple (99,279 for 98,373) and the weeping willow (392,195 for 389,655) differ. The guide says so.
- **Eight numbers and statements of the changelog were put right against their records.** Unreal shows fruit and cones since #587, which two older entries denied. Fruit hopped 16 cm on a forked fan palm, and 1 cm on a coconut. The forest's memory was read in MiB and written as GB. The windmill palm's fans were looked at from 150 m, not from 120 to 210. An umbrella thorn bears 41 % more leaf, not a third. A sugi was fitted at `sideBudBreak` 0.15, not 0.3. Unreal has one background worker fewer than threads without hyperthreading. "Twice as fast at 120 pictures" had no record.
- **The engine's file is not 5 % smaller for who updates.** 0.7.0 on npm has 1,987,794 bytes, 816,543 as gzip; `b03d27a5f` 1,970,614 and 862,752. The work of #541 and #557 paid for what was added since.
- **The beech's plainer leaf (#533) stood in no entry.** It has one now, and so have the Studio's wind (#546), the tree maker (#526, #531, #535, #561) and #575.
- The order is what must change, what looks different, what is new, what it costs, and what is not in the npm package, which 0.7.0 had last too.

- **The zip cannot be built from `dd7f66232` (R5).** `TelperionFruit.cpp` calls `GetTransientPackage()` without including `UObject/Package.h`, which the target of a packaged game refuses. The script stopped, left no zip and removed its work folder. Script and page agree otherwise. With that one include, on a throw-away commit, the script goes through in 11 minutes on two threads: editor, Development and Shipping compile and its checks pass. The include came with #602, which adds a source file of its own, so the zip was built again on the merged head.
- **A leaf's 20 map numbers kept from 0.7.0 are filled up to today's 24** (host, 30 Dec 2026), as a bark's 12 of 0.6.2 are. They were refused. Given the bare 20 and baked at 256 texels, the leaves of all eleven trees are what 0.7.0 baked, to the byte. The maple's lobe depth is raised with it, by the one rule `open` has for such leaves. A leaf that stands between side lobes and rays, as a London plane's (`palmate` 0.52), gets the new outline here as it does through `open`; none of the eleven has one, and it was not baked.
- **Two limbs that may push apart after a cut** (host, 30 Dec 2026): one grew through the other. The entry, the Unreal page and `a-sawn-bough-is-parted-where-it-was-cut` said they pass close by, which a later measurement of that builder refuted. Mended in all three.
- **`build` stays silent on a tree of 0.7.0.** The host asked for the way of `open` where a family carries an older `schema_revision`. It carries none, and the number is 1 in both versions, so `build` cannot tell its age; the guide's sentence is the answer.
- **One bare oak's top may miss by 5 pixels in the release check, not 3** (owner, 30 Dec 2026: "Yes, 5 pixels for this tree only; improve the check after 0.8.0 (recommended)"). `winter` was red: 4 of 28 pixels at 1.13 m, 4 of 82 at 0.40 m, 5 of 166 at 0.20 m. Of twenty seeds 6 miss on 0.7.0 and 10 since #541, whose strong shoots leave more oaks with one lone twig, thinner than a pixel, at the top; the steps are not the cause. The table and the better check are in `a-step-keeps-its-tree-s-top-and-outline-on-ten-seeds`.
- **Three steps of trees of 40 years are allowed a little more** (owner, 30 Dec 2026: "Yes, these three entries only (recommended)"): 3 pixels at the top of the oak at 0.80 m and of the cherry at 0.28 m, not 2, and 2.3 for the outline of the birch at 1.13 m, not 2. The oak and the cherry are the one outlier of ten; the birch's outline is rougher on all ten seeds than in 0.7.0, which the same spec is to cure.
- **One more step of the cherry, with WebGPURenderer alone** (owner, 30 Dec 2026: "Yes, 4 pixels for this one cherry step in WebGPU (recommended)"): the top at 0.28 m reads 4 of 145 on the shipped tree of 40 years and 1 on the nine others. All five allowances hold for the shipped seed alone.
- **The cure for cut trees comes into this release** (host, 30 Dec 2026): `a-cut-twig-bears-what-it-has-room-for`, reviewed on its own. It changes no tree that was never cut, so the steps, the bake and the explorer's pictures, all of uncut trees, were not drawn again after it.
- **Trees in full bloom can fill the card's memory in Unreal** (host, 30 Dec 2026): measured by another builder in a packaged game, and told in the changelog and the Unreal page with the two settings that help. The cure is for the next version.

## Outcome

- **R1:** the packed file in an empty project, built with vite and drawn in headless Chromium on the card, because the session's browser draws in software and never came back from the page's loop. The first tree, the forest of 300 spruces, an oak felled at 1.2 m (a piece of 695 kg and one of light twigs, which fell; an empty list where the plane met no wood) and trees saved with 0.7.0, opened. Four pictures looked at, no error of Telperion's in the console.
- **R2:** a TypeScript project that compiles on 0.7.0 from npm, with steps, a cut and an opened tree, stops at `tree.cut` alone and compiles after the guide's change. All eleven trees saved with 0.7.0 were built with and without `open`. Of the C and Unreal headers nothing is gone but what the guide names; no C or Unreal project was built.
- **R3, R4:** the guide, the changelog, and `release-page.mjs` run on the opening as 0.8.0. Links with their headings checked in seven documents, none dead.
- **R5:** the zip built from `a0a873d6f`, whose plugin and library are this head's, passes its script's checks. Unpacked into a project made from Unreal's Blank template and played in the editor, 30 Dec 2026: an 18-year oak and a cherry saved with 0.7.0, with fruit set, stood 12 s after Play began, the cherry bore its fruit in June, and the oak sawn at 1 m fell beside a stump with a face of cut wood. The log has no error of the plugin's but for a cut asked for upside down, which it refused by name. The project was not packaged as a game. That zip was made before the version was raised and carries 0.7.0 in its name, so it is not the one to publish.
- **R6, stumbles mended:** the README did not say that a tree can be cut, no page said whether `fall(seconds)` wants a step or a running time, and nothing told somebody with a saved tree to go through `open`.
- **The release's own checks, on the head that raises the version, 30 Dec 2026:**
  - Unreal's picture check passes in every row. Of the twelve groups of tree checks ten pass (Blossoms 5, FarFlowers 15, Fruit 10, Picture 5, Levels 28, Families 11, Wind 4, Pose 11, Years 115, Cuts 73 lines). Start fails in one line of 53, "and the tree stands in it", a season set while the tree still grows; `b65e9ced2`, master, fails the same one. Autumn fails in one of 7, the oak's ray-traced shadow, as in `an-oak-s-ray-traced-shadow-thins-with-its-crown`.
  - The zip named 0.8.0, built from `3f3a3b41e` (sha256 `daffe27fb46eb26a1a16d18c6202616dde3eca21701d39b5fbde3d6dd6add6e0`), opens in the Blank project: the cherry of 0.7.0 bears fruit and the sawn oak falls. Packaged as a Linux game the project opens its level at once, and the oak and the cherry stand soon after, the cherry from a JSON file inside the package. No cut was tried in the packaged game.
  - The tree maker's twenty starts were read with this engine, and again on `3f3a3b41e` with the cure in, where only the engine's number changed; the trees are the repository's own. A parameter's step is scaled by its range over all starts, so one changed tree changes every reading. The explorer's opening pictures are drawn anew: the same 59 trees, their twigs finer.

## Friction

- The card was taken by others for minutes at a time: 5 minutes of waiting for one run of four pictures. Nothing here would have removed it.
- Unreal got no device from the card nine times, about an hour in all, while a browser of this run and then another builder's program had theirs open outside the lock ("State in use" in the kernel's log). A lock held for a program's whole life, not for each picture, would have removed it.
- The maker's library was behind the repository's trees, so the first twenty readings were of eight wrong trees: 40 minutes. `docs/tree-maker.md` says it now.
