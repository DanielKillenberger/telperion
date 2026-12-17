# Branch tip rosettes

17 Dec 2026 · Main Codex, gpt-6.3-astra high, operator-selected for the audit and implementation. Base eaac34859fa7c1b10d593ec9c22a5c5f1f67d63d.

I replayed the species-500-gap-audit Rank 5 standalone probe on NVIDIA GeForce RTX 3080 under `telperion-heavy 8 --threads 2`. The audit worktree (30750065-1fb0-4003-a2b5-670de07a11e8) supplied its base-built `raw/probe` and cases. [Inputs](https://github.com/DanielKillenberger/telperion/blob/99497c72f943edccb63f2549c516c15a4d8ed353/.flow/evidence/branch-tip-terminal-rosettes/probes.json) retain the preset, JSON pointer edits and camera overrides. For the numerical replay I emptied only the view arrays, ran `probe 4 4a 4z 5 5z 12 12a 12z` and compared all eight resolved family JSON objects to the audit originals. All matched.

| Probe | Curve runs incl. roots | Foliage instances | Implied heads |
|---|---:|---:|---:|
| Dragon’s Blood 4 | 16531 | 62 | 1 |
| 4a | 3672 | 384 | 3 |
| 4z | 36700 | 384 | 3 |
| Quiver 5 | 57 | 62 | 1 |
| 5z | 1165 | 896 | 7 |
| Joshua 12 | 729 | 190 | 1 |
| 12a | 1267 | 512 | 2 |
| 12z | 1764 | 512 | 2 |

Each case suppresses cauline placement and uses one blade per frond. Head counts divide instances by living plus skirt fronds. The original 12 includes 62 living and 128 dead. The z probes set opposite branching and sympodial abort to one together with other changes. They test the boundary, without isolating either trait. The audit reports bare lateral tips and a thick Quiver pillar (5, maximum diameter 0.844 m). Counts reproduce the shortage. Attachment and silhouette verdicts require the paired capture and per-tip checks.

## Paired placement experiment

All inputs retain the original family, seed 1 and age. The base captures use the unmodified generator. The active captures change only `/canopy/branchRosette` to 1. [proof.rs](https://github.com/DanielKillenberger/telperion/blob/99497c72f943edccb63f2549c516c15a4d8ed353/.flow/evidence/branch-tip-terminal-rosettes/proof.rs) uses the same 1024² camera in each pair, holding the before bounds, azimuth 115° and elevation 8°. The CPU build and Hero draw both consume the same family. The hero images below use the native RTX 3080. Each pair shows baseline left, active right.

| Case | Blades before → after | Heads before → after |
|---|---:|---:|
| 4 | 62 → 1,116 | 1 → 18 |
| 4a | 384 → 768 | 3 → 6 |
| 4z | 384 → 3,968 | 3 → 31 |
| 5 | 62 → 62 | 1 → 1 |
| 5z | 896 → 1,152 | 7 → 9 |
| 12 | 190 → 1,330 | 1 → 7 |
| 12a | 512 → 3,840 | 2 → 15 |
| 12z | 512 → 3,584 | 2 → 14 |

[Whole trees](overview.jpg) in table order. [Detail](detail.jpg) and [second seed](seeds.jpg) use 4a, 5z, 12z, then the unchanged Date Palm at its shipped seed 42. At seed 7 the three branching cases move from 5 to 8, 6 to 9 and 4 to 14 heads respectively.

**Visual assessment.** The Joshua shoot tips carry recognizable green tufts and brown skirts on both seeds. Some twig clusters remain naked. The flattened Dragon’s Blood crown in 4z is still dominated by fine wood. The stout Quiver 5 has no recruited tip and 5z bears most prominent heads low on separate trunks. The extra placements alone do not make repeated balanced forks convincing. [Six variants per target](fits.jpg) reduce physiological ageing per branch and vary readiness, apical control, crown arrest and cauline share with opposite branching at 1 and sympodial abort at 0.94. Rows show Dragon’s Blood, Quiver and Joshua. Vigorous arms often run out to one side. A synchronized fork response remains a research question outside this change.

**Forest.** [Eight trees](forests.jpg) at 17 and 8 m, driven by [forest.rs](https://github.com/DanielKillenberger/telperion/blob/99497c72f943edccb63f2549c516c15a4d8ed353/.flow/evidence/branch-tip-terminal-rosettes/forest.rs). The coarse meshes use 40% foliage and a 12 mm wood detail floor. The moving camera starts with eight Far trees and no Hero, then the first Hero appears at z=17 after on-demand submission. Three Hero trees are visible at z=8, where visible foliage rises from 4,137 to 4,836 instances over the hold.

**Cost.** In the causal pairs the CPU surface SHA and curve run count are identical, including all eight probes and three additional seeds. Extra placement costs three u32 words and one sky byte per blade. For 4z, 5z and 12z this adds 46,592, 3,328 and 39,936 bytes respectively. Single CPU mesh builds took 208 → 200, 45 → 45 and 30 → 31 ms respectively in the capture runs. The desk was shared, so these samples only indicate scale.

## Emergence by vigour

For the diagnostic only, set size variation to zero so each frond in a head has the same packed scale. The five counts include the original stem heads. Bins on the right count added branch heads at strength 1 in ascending scale ranges below 10%, 10–50%, 50–90% and at least 90% of mature size. The [Forest probe](https://github.com/DanielKillenberger/telperion/blob/99497c72f943edccb63f2549c516c15a4d8ed353/.flow/evidence/branch-tip-terminal-rosettes/forest.rs) checks divisibility into complete heads before binning.

| Case | 0 | 0.25 | 0.5 | 0.75 | 1 | New heads by scale |
|---|---:|---:|---:|---:|---:|---|
| 4 | 1 | 7 | 10 | 12 | 18 | 11, 4, 2, 0 |
| 4a | 3 | 5 | 5 | 6 | 6 | 2, 1, 0, 0 |
| 4z | 3 | 13 | 19 | 25 | 31 | 28, 0, 0, 0 |
| 5 | 1 | 1 | 1 | 1 | 1 | 0, 0, 0, 0 |
| 5z | 7 | 7 | 7 | 8 | 9 | 2, 0, 0, 0 |
| 12 | 1 | 3 | 3 | 5 | 7 | 1, 0, 0, 5 |
| 12a | 2 | 5 | 9 | 13 | 15 | 3, 4, 3, 3 |
| 12z | 2 | 3 | 8 | 12 | 14 | 3, 2, 5, 2 |

All 28 additional 4z heads and both additional 5z heads stay below one tenth of full size. Seven of the twelve new 12z heads reach half size. Keeping the 0.2 transition preserves weak emerging heads while vigorous shoots reach full size. Visible occupancy still depends on the grower providing strong arms.

## Verification

The base test stopped at ``called `Result::unwrap()` on an `Err` value: InvalidInput("unknown canopy trait")``. On the new wire, `test living_branch_tips_bear_both_green_and_withered_blades ... ok`. A separate bases-only test exposed a run of more than three rings when a terminal branch continued into a packed base. Starting the clothing on its own run fixed that failure. All six branch integration tests and eight catalogue identity tests pass.

The [Wasm replay](https://github.com/DanielKillenberger/telperion/blob/99497c72f943edccb63f2549c516c15a4d8ed353/.flow/evidence/branch-tip-terminal-rosettes/wasm.mjs) at field resolution 16 and limb order 2 returned the same planned and placed counts, a motion limb for every blade and identical packed placement words to native CPU and Hero for all eight probes. The comparison uses slot 5 and checks the length of slot 31. The native replay must run first to supply the words. Both generation-limit and compile-size guards passed, as did the short bent-arm insertion test.

**Live browser.** The built-in MergeFoundry browser reported no adapter on both pages, an inconclusive result. The [live replay](https://github.com/DanielKillenberger/telperion/blob/99497c72f943edccb63f2549c516c15a4d8ed353/.flow/evidence/branch-tip-terminal-rosettes/live.mjs) then ran on headless Chromium with the landscape harness Vulkan flags and the NVIDIA Ampere adapter (hardware). [Studio](studio.jpg) opened the 12z recipe at 19 years, seed 1, with 3,584 blades. At 1280×900, 390×844 and 375×812 the tips carry distinct green and brown tufts. [Landscape](landscape.jpg) streamed the default forest from four sprouted to all 256 mature trees, with 10,120 growth steps. Moving the camera raised Hero uploads from 46 to 52 and visible Hero trees from 14 to 16. No page or console errors occurred. The native eight-tree run above separately uses the active branch recipes.

**Review corrections.** The first round found that a lone lateral could share its parent’s branch key and that invisible new flushes could leave bare winter tips. The bearing walk now stops at the origin of a lateral or sprout, a fork, or another live terminal. It carries the bud at the preceding tip until the true continuation opens. Using the same lineage key as the grower distinguishes an epicormic sprout of equal order from a continuation. Coarse curves keep a crown’s path to the trunk. A change in surviving fork topology can still change the draw in another year because its lineage starts at the last fork.

The grown-tree regression uses three seeds at 6, 10, 14 and 19 years, winter and summer. It checks arm uniqueness, the actual pending continuation keys and coarse support independently of cauline foliage. It passed on 99497c72f. Replaying the native proof on this revision matched every earlier paired SHA line and Forest measurement. Recover the replay sources and frozen cases with `git archive 99497c72f .flow/evidence/branch-tip-terminal-rosettes/` or use the pinned links above.

## Zero-strength SHA-256

All 11 public families match on base and active code at their shipped ages, seed 42. Each line gives identity, view, CPU surface chunk payload, foliage data (element, reference, packed words and sky values of CPU and drawn meshes including flowers), then raw RTX RGBA. Date Palm includes a second view. The catalogue's four metadata digests change with the new wire. No preset was edited.

```
oregon-white-oak 0 f38fb5bef548c9e1b909c1af8287b9c52db0f5329d54089af845bab84fa05613 af2709602e0ab9047079260afa65bec31485f30a5ff23dbc88615f5056608dbc 3823b9cac58af49735faa2dcd13f4cf0d08dc3d81fc6ae5d87a74224a9de8fd1
norway-spruce 0 7ba90fe48db30b93853cfe1fe2ae1f76417ce4728c91d72771108bb647b2f0f9 ee87196d620bad4607d1bac4add238b5ab3cde222f1fac0a290abdfcc2badc38 464102a3c85585f45524aaede8b0503045a59e043f0f23c7babb1e02a95fe339
scots-pine 0 080c83ef1a115b7575fccc0bf8030d33c858b865789b60f13bb2a934c13f3af4 9ea14f38abfd4f41042ec2bb47b344f202c5d8f008a444bf1d35ae84c25c77a7 1745dc6a431839e6ee076bee2474c524405c7890549ab678282d08ee487cb4d9
japanese-maple 0 988730d71d628abd2e80cf1d206dfd6bd8af7a0ba7d819585b2db86a7c431716 2031543312be60fb84014f9fa46e18d0c0eb224e6ad823589ed13cf1782e9cc9 52f65a0df125edb89dcb0dda9224696da92a6a2c9d3f243fd1f4b08235e0c39a
european-beech 0 f0fce1bafc37eb740293f50d50a3c4887dd80545fd5f79f16e252bb5dfa916bf 5e52a0c70b8101454a0edd915ecf557fdb3d707d7239e5ab6a28b2a3c5d1b865 9f702918ecdc483c2a01146a7bb14a6ad1db495a502aecff71353533ebbe34e8
silver-birch 0 ea6f1b96da62c686200181a903b613eaf7a258eaa40d28bc3686405a0f6a87c1 f05cb92c78de280e8119411a42ed96f1d65f9184208fe0a9eb7aa72fbc4fa83f fc224ca0bf2924cdfed6efab6b4ca9b9cad272956904f300b43b69e5cc16790a
weeping-willow 0 fa9737c726e413d390bce9efe5ca05f9791bb567af91b32cae920fe37a6ffa17 0c1f58aa50424988ed2e2276353ccef8920b15b253e15e608f99f47ae58ccf06 fb9349d0b1f4063a7a155903e8af8c23eef97909eb2e216e716a1e1a2c859dd0
date-palm 0 dc1f3db7b11bc114652d83956d94048f99ded2265093a5276976ced2b953e993 508fa76c99d47a3aa78f600ea89a6b468dc7d4e3a25bd1e4f005299777d3e740 9bfe52f935ee66835180058f5952fe57b20ba2378f93e6eb70d0859d4cd511fb
date-palm 1 dc1f3db7b11bc114652d83956d94048f99ded2265093a5276976ced2b953e993 508fa76c99d47a3aa78f600ea89a6b468dc7d4e3a25bd1e4f005299777d3e740 fd6d936bcfe23d3a8a7f7bb4539d126cd372acf82d96184ed4d9379459ca6cc1
yoshino-cherry 0 d022dce166e5d75204ccd743b4cab49429aa91c185d903d6d7d280bf59dbcaa6 a8ee700507089067f46e9651588918698b9e0e10f02b8416fe764762245b9bc2 cd4c1737155dac87337acb52f99a6bd6ac8d2612f9d784fe7777dec7e7808e71
telperion 0 aa8872233ae7ce35c3ed543aad3b2d7128697cc254a39e9ded85af8c31a9bed5 1863ced8d29e1015af5c97d0fcfa278fdf1d45f3e10177ace1e8cdfbb9735cc4 4a9dc1d6dc1eb9b270a48f5289b00580103d13cdceb661b8db25df7f045b6441
laurelin 0 9d820afe72779bacd4abb5c07db1b0486e52a2d2b472e788ceda9be77db3eca7 0551611d606205dc480559b132ad408c702f96ab19cf0264fe6a3e3cd67197ef 87a6e14eaa871e45c262d0c9bee88ead9998d2f3e45a946572064b2bbc62fcf4
```
