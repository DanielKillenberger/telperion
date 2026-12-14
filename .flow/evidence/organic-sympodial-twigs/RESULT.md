# Result: organic-sympodial-twigs

14 Dec 2026. Base `d834c2460`, branch `feat/organic-sympodial-twigs-3`. This replaces the result of the first build (checkpoint `e853d255b`), which the host rejected on its macro close-ups, and includes the fixes of review round 1.

## Outcome

Carried twigs are laid as straight internodes of about 17 cm joined by smooth bends at a 20 cm radius, steered so that no internode turns from the last by more than a rate of 2.9 rad a metre. On the six species no joint breaks the drawn curve's heading (it broke by 18° at every crisp joint before) and no shoot turns more than 47° within 8 cm of itself (100° before, on the willow). Measured from its own collar to its tip, at most 3% of a broadleaf's shoots of 15 cm or more are ruler straight, where about half were on the maple, oak and beech. Forks follow the same law and have a joint from 15 cm, so 88% to 100% of the five broadleaves' forks have one (19% to 31% before on the maple, oak and beech).

The cost is wood: 7% (spruce) to 90% (beech) more whole-tree wood triangles than the base at full detail, and none at the coarse floor. Leaf area is within 2.2% of the base on every species (birch -2.2%, spruce +0.9%).

## Measured, age 40, seed 42

`cargo test --profile ci -p telperion-core --test organic_twigs report_six -- --ignored --nocapture`, on the base in its own worktree and `target/` with this build's measuring code, and here. Each cell is base → this build. Every shoot is measured from its collar: a primary from its first node on the limb, a fork from the node of the shoot it leaves.

| | Japanese maple | Oregon white oak | Silver birch | European beech | Weeping willow | Norway spruce |
|---|---:|---:|---:|---:|---:|---:|
| Break of heading at a joint | 18.0° → 0.0° | 17.9° → 0.0° | 18.0° → 0.0° | 17.4° → 0.0° | 18.0° → 0.0° | 18.0° → 0.0° |
| Most turn within 8 cm of a shoot | 31.1° → 27.6° | 24.8° → 28.9° | 51.0° → 36.0° | 19.9° → 25.0° | 99.7° → 46.5° | 32.9° → 23.1° |
| Most turn at one node | 18.0° → 15.4° | 17.9° → 15.3° | 18.0° → 18.0° | 17.4° → 13.5° | 18.0° → 18.0° | 18.0° → 17.0° |
| Shoots of 15 cm or more | 5,861 → 7,086 | 4,564 → 5,670 | 7,871 → 9,310 | 12,402 → 15,790 | 2,849 → 2,779 | 30,842 → 31,200 |
| Of those, bowing under 1% | 47.7% → 1.3% | 54.8% → 1.7% | 4.2% → 0 | 56.3% → 2.9% | 0.5% → 0 | 49.3% → 59.6% |
| Median bow of a primary, of length | 0.046 → 0.081 | 0.024 → 0.068 | 0.134 → 0.157 | 0.019 → 0.063 | 0.153 → 0.180 | 0.053 → 0.051 |
| Median tortuosity of a primary | 1.004 → 1.018 | 1.001 → 1.012 | 1.048 → 1.069 | 1.001 → 1.011 | 1.069 → 1.100 | 1.006 → 1.006 |
| Forks with a joint | 765/3,930 → 4,621/5,229 | 684/3,115 → 3,881/4,279 | 4,334/4,664 → 6,103/6,103 | 2,579/8,296 → 11,110/11,817 | 359/379 → 302/309 | 4,994/21,136 → 2,023/21,494 |
| Median twig radius over thinnest | 1.69 → 1.88 | 2.10 → 2.61 | 2.83 → 2.22 | 1.78 → 2.16 | 3.17 → 2.00 | 1.00 → 1.00 |
| Curve points, full detail | 29,122 → 45,970 | 21,010 → 35,160 | 46,904 → 59,531 | 57,213 → 98,285 | 30,515 → 30,115 | 129,893 → 125,065 |
| Curve points, coarse floor | 9,219 → 9,219 | 5,994 → 5,994 | 10,147 → 10,147 | 15,786 → 15,786 | 9,439 → 9,439 | 30,978 → 30,978 |
| Whole-tree wood triangles | 135,640 → 219,488 | 82,076 → 135,908 | 160,384 → 218,696 | 177,228 → 337,020 | 166,020 → 187,252 | 332,496 → 357,092 |
| Whole-tree wood vertices | 121,892 → 180,413 | 80,231 → 116,663 | 161,315 → 196,876 | 197,220 → 305,501 | 135,348 → 142,503 | 417,637 → 393,412 |
| Close wood triangles (0.25 of the distance) | 589,288 → 890,424 | 240,240 → 339,956 | 307,184 → 396,112 | 573,988 → 920,372 | 866,908 → 982,116 | 557,560 → 610,656 |
| Foliage instances | 20,665 → 20,665 | 30,711 → 30,711 | 37,288 → 37,288 | 55,889 → 55,889 | 24,880 → 24,880 | 44,521 → 44,863 |
| Leaf area (sum of squared scale) | 20,685 → 20,672 | 30,615 → 30,646 | 37,062 → 36,245 | 55,920 → 55,139 | 24,461 → 24,033 | 60,725 → 61,248 |
| Build, median of 5 | 0.065 → 0.084 s | 0.046 → 0.055 s | 0.071 → 0.082 s | 0.115 → 0.144 s | 0.077 → 0.073 s | 0.181 → 0.174 s |

Rows that move the wrong way and are kept:

- **Oak and beech turn more within 8 cm than before** (24.8° → 28.9°, 19.9° → 25.0°). Their shoots were nearly straight; they now curve at the 20 cm radius every species shares, which is 23° in 8 cm, plus one node's share.
- **More of the spruce's long shoots are straight** (49.3% → 59.6%) and fewer of its forks have a joint. A joint takes straight wood a rigid frond needs whole; the base split a fork of 28 cm or more into two straight halves and shrank its fronds to them. Splitting as early as a broadleaf's cost the spruce 9% of its leaf area (spec, Decision Context).
- **Leaf area falls 2.2% on the birch, 1.7% on the willow and 1.4% on the beech.** A bend takes length from the straight spans beside it and a spray is shrunk to its span (`foliage_pack.rs`).
- **The birch's and the willow's median twig radius over the thinnest falls** (2.83 → 2.22, 3.17 → 2.00): their shoots have more nodes toward the thin end, and the thinnest node is the same living tip.
- **The build's median time rises 15% to 29%** on the maple, oak, birch and beech, with the wood.

At their own preset ages the other presets hold their foliage: Scots pine 33,364 → 32,994 instances (leaf area 42,022 → 41,151, -2.1%), `ordinary`, Yoshino cherry, Telperion and Laurelin the same count and area within 0.2%, and the date palm, which has no carried twigs, the same count, area and curve.

Walking the oak's `sectionRoundness` at age 10 over 0, 0.25, 0.49, 0.50, 0.51, 0.75, 1 draws 3,004, 2,294, 1,509, 1,493, 1,447, 868, 667 sprays (base: 3,004, 2,271, 1,471, 1,463, 1,417, 805, 533), a move of 4.2% across the half against the test's 5% (base 3.7%).

**A needled tree with almost no twig reach loses sprays.** The spruce of `attachment_tests` with `twigReachM` walked to 0.05, seed 101, age 50: with its forks 423,037 → 411,261 sprays (-2.8%); with its forks turned off as well, 23,343 → 12,077. Its internodes are 1 to 3 cm, and a bend takes up to 0.3 of each from the straight wood a frond needs. No shipped preset is near it; the nearest, the Scots pine at reach 0.5, is the -1.1% above.

## Seen

RTX 3080, 1024×1024, seed 42, each preset at its own age, `--no-figure`. The base binary was built in its own worktree. Full-size stills are in `/tmp/telperion-gallery/organic-sympodial-twigs/{before,after}/`, 28 each: `<preset>-{whole,bare,closeup-bare,closeup-whole}.png` for the six species and `{oregon-white-oak,japanese-maple}-macro-{bare,whole}.png`. The stills of review round 1's build (`2aef0640c`) were not kept: by 23:04 the shared `after/` held another session's renders (`FRICTION.md`), so this build's stills are also in `/tmp/twigs3/after-r2/` with their checksums in `/tmp/twigs3/after-r2.md5`. The rejected checkpoint's stills are in `prior-e853d255b/`.

- [`macro-before-after.jpg`](./macro-before-after.jpg): oak and maple, a frame about 1.06 m across at the stem (`fov` 20, `distance` 3.0, `elevation` 4, oak `azimuth` 115 `targetHeight` 0.86, maple `azimuth` 250 `targetHeight` 0.8), bare above and in leaf below, base left of this build in each pair.
- [`closeup-bare-before-after.jpg`](./closeup-bare-before-after.jpg) and [`closeup-whole-before-after.jpg`](./closeup-whole-before-after.jpg): the six species at `{"fill":2.2,"targetHeight":0.72}`, base left of this build.
- [`whole-tree-before-sheet.jpg`](./whole-tree-before-sheet.jpg) and [`whole-tree-after-sheet.jpg`](./whole-tree-after-sheet.jpg): the six species whole, in leaf above and bare below, on the base and on this build.

I viewed at full size all 16 of this build's macro and close-up stills (the four macros, the six bare close-ups and the six in leaf) and the base's oak bare macro, and the five sheets, which hold all 24 whole-tree stills and every base macro and close-up. What they show:

- **Macro, bare.** The base's shoots are straight rods meeting at crisp V joints. Here every shoot curves along its length and forks leave as curved shoots. No elbow in the twigs and no straight hairline fork.
- **One hook in the oak macro is a view, not a bend.** Near the top centre a dark shoot draws a J. It is twig run 17753: 0.61 m long, 1.7 to 2.3 m from the lens and heading at it, so its length is seen end on. In the wood it turns 33° over its whole length and at most 16.8° within any 8 cm. A straight rod pointing at the lens was a dot; a curved one is a hook, and a real twig shows it too.
- **Macro, in leaf.** Every leaf sits on a shoot; I found none floating. A fork's base is bare for its first few centimetres, then leafy. The contact tests hold the same within 0.5 mm.
- **Close and whole.** The six crowns keep their form and density against the base in every pair. The willow still weeps, its curtain a little shorter and its crown a little wider than on the base. The birch's twigs hang in arcs where they hung in bent sticks.
- **Not as good as the reference.** The oak's twigs are still long and thin beside the reference photograph's short stout ones, and its longest shoots curve gently enough to read as nearly straight where they cross the frame. Their length and radius come from the oak's rows, which this spec does not touch.

## Found, not changed

- **Structural limb tips end in a hook.** On the oak, seed 42, at its preset age, 159 windows of drawn wood turn over 60° within 6 cm, all of them in wood of radius 4.3 mm or more, none in the twig layer; the list is the same on `d834c2460`. One is at `[-0.22, 9.28, -0.90]`, where a `Branch` node sits 8 mm behind its limb's tip. It shows in a macro still as a small curl at the end of a limb. It is in the structure, not in `twigs.rs`, and needs its own spec.
- **A twig's first edge runs inside its bearer.** A twig starts at a point along its bearer's segment and hangs from the node at the segment's end, so its first edge lies along the bearer, 1.7 cm at the median and up to 20 cm. On thick wood it is hidden. A few origins lie outside the drawn bearer (oak 3 of 1,795 by up to 4.6 mm, birch 47 of 3,207 by up to 38 mm). The same on `d834c2460`. The measurements above start at the twig's own first node, so this edge is in none of them.

## `generation_digest`, seed 42

`DIGEST_SEEDS=42 cargo run --profile ci -p telperion-render --example generation_digest japanese-maple oregon-white-oak silver-birch european-beech weeping-willow norway-spruce`:

```json
{"fieldOnly":{"field":"95907c0049ae3e87","leaves":"669b18c6d2d9c95b","plan":"bb0aff3aa34980e9"},"mesh":"2802220b19a1c7f5","pipeline":{"element":"203faaecc370af15","field":"95907c0049ae3e87","leaves":"7c8a7a76679654fa","plan":"bb0aff3aa34980e9","structure":"3d881cb3776f4e4a","tree":"935cf7735f2812e2","wood":"8fe0230794340b7b"},"preset":"japanese-maple","seed":42}
{"fieldOnly":{"field":"a162b98efb1db62b","leaves":"669b18c6d2d9c95b","plan":"db035b74d8bb3bc4"},"mesh":"41e49615f16f53d6","pipeline":{"element":"945ecfc269e49590","field":"a162b98efb1db62b","leaves":"f97d6e1a77026316","plan":"db035b74d8bb3bc4","structure":"d1c28d39abc6d9e3","tree":"d443b0b6ad50ae93","wood":"c182f1bcd59eb6a4"},"preset":"oregon-white-oak","seed":42}
{"fieldOnly":{"field":"da2bc822b8906a74","leaves":"669b18c6d2d9c95b","plan":"db2058aaf57fc7e5"},"mesh":"1d092fde8deb65b1","pipeline":{"element":"73ac0b1271143b07","field":"da2bc822b8906a74","leaves":"83d1064d05604264","plan":"db2058aaf57fc7e5","structure":"0013d13a736233e1","tree":"8b071b73c96f5153","wood":"4a029038081b236d"},"preset":"silver-birch","seed":42}
{"fieldOnly":{"field":"f494f4fe29fb71ca","leaves":"669b18c6d2d9c95b","plan":"dc8a8808aaa78ca4"},"mesh":"83d9ea9e5be99ad9","pipeline":{"element":"7bf1bf0f5792b5b1","field":"f494f4fe29fb71ca","leaves":"0487239f56025602","plan":"dc8a8808aaa78ca4","structure":"63ebbefd5f6eb1bb","tree":"b1a2900a55188914","wood":"2c039b3cc1476fba"},"preset":"european-beech","seed":42}
{"fieldOnly":{"field":"2092b57e2a5cf40e","leaves":"669b18c6d2d9c95b","plan":"f54fbe3b428f8f65"},"mesh":"cf606b9e3bd58d56","pipeline":{"element":"b6295525bea695f2","field":"2092b57e2a5cf40e","leaves":"25b1c93e67823740","plan":"f54fbe3b428f8f65","structure":"a3b049836ab540f3","tree":"5d7d9d82f8f62b73","wood":"8a3409440a370d20"},"preset":"weeping-willow","seed":42}
{"fieldOnly":{"field":"cd917559fa069779","leaves":"669b18c6d2d9c95b","plan":"c2dc3cfa4839f2f5"},"mesh":"373baabc836bd2bd","pipeline":{"element":"a135b818ba6cb724","field":"cd917559fa069779","leaves":"3c43f2cca4b91de1","plan":"c2dc3cfa4839f2f5","structure":"7fa88189761fc481","tree":"4f2972ff722ddce7","wood":"23fd1b3943f0401c"},"preset":"norway-spruce","seed":42}
```

## Verification

On `cad2e5552`, the three commits rebased onto `master` at `b722185ae` (PR #238 landed during the build). The six species' measurements and digests above are the same before and after the rebase and review round 2's fix.

- `cargo fmt --all -- --check` clean; `generation_limit_guard` 2 passed; `telperion-render --lib compile_size` 2 passed; `organic_twigs` 4 passed; `--lib twig_steer` 3 passed; `--lib attachment` 18 passed.
- `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py`: the package check passed (28 s), the node suite passed (557 tests) and the core without geometry passed (172 tests). Its test run did not start: the gate reruns the last failed set first, and two render tests fail (below).
- The whole workspace under the gate's own nextest profile, run directly inside the same queue (`cargo nextest run --no-fail-fast --cargo-profile ci --workspace --profile gate`): 1,226 run, 1,224 passed, 2 failed, 60 skipped.
- The gate in full on round 2's head before the rebase (`78d02d151`): 1,221 run, 1,219 passed, the same 2 failed; the test run took 491 s against 1,560 s.

**The local gate is not green.** Both failures are in `crates/telperion-render/tests/`, which this build may not touch. Both need a GPU and are skipped in CI, which has none.

- `forest::batched_forest_enforces_max_heroes_reports_memory_and_keeps_draws_low`: 15 draw calls against a bound of 14. It fails the same way on `d834c2460` without this change.
- `prefix_lod::crown_coverage_is_preserved_across_prefixes`: at a 6% foliage prefix the beech covers 1.517 times its full crown against a bound of 1.50. On `d834c2460` the oak and the beech both read 1.499, so the bound has no room over its own base. Here the oak reads 1.474 and the beech 1.517; with a fork's first internode leafy again the oak reads 1.506 and fails instead. Whether the bound moves or the renderer's prefix compensation does is the render crate's owner's decision, and is put to the host.

Review, `gpt-6.3-astra` on Main Codex: round 1 `NEEDS_WORK` (three lenses, on `2aef0640c`), round 2 `NEEDS_WORK` (on `78d02d151`), round 3 `SHIP` on `cad2e5552`. The QA stage is skipped: a generator spec with nothing UI-observable to drive.
