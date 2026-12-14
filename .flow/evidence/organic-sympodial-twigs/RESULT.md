# Result: organic-sympodial-twigs

14 Dec 2026. Base `d834c2460`, branch `feat/organic-sympodial-twigs-3`. This replaces the result of the first build (checkpoint `e853d255b`), which the host rejected on its macro close-ups.

## Outcome

Carried twigs are laid as straight internodes of about 17 cm joined by smooth bends at a 20 cm radius, steered so that no internode turns from the last by more than a rate of 2.9 rad a metre. On the six species no joint breaks the drawn curve's heading (it broke by 18° at every crisp joint before), no shoot turns more than 47° within 8 cm of itself (100° before, on the willow), and under 0.1% of shoots are ruler straight (1.5% to 3.5% before on the maple, oak and beech). Forks follow the same law, so 55% to 64% of the three broadleaves' forks have more than one node (19% to 31% before).

The cost is wood: 12% to 74% more whole-tree wood triangles than the base at full detail, and none at the coarse floor. Leaf area moves by -3.7% (birch) to +7.6% (spruce).

## Measured, age 40, seed 42

`cargo test --profile ci -p telperion-core --test organic_twigs report_six -- --ignored --nocapture`, on the base in its own worktree and `target/`, and here. Each cell is base → this build.

| | Japanese maple | Oregon white oak | Silver birch | European beech | Weeping willow | Norway spruce |
|---|---:|---:|---:|---:|---:|---:|
| Break of heading at a joint | 18.0° → 0.0° | 17.9° → 0.0° | 18.0° → 0.0° | 17.4° → 0.0° | 18.0° → 0.0° | 18.0° → 0.0° |
| Most turn within 8 cm of a shoot | 31.1° → 27.6° | 24.8° → 28.9° | 51.0° → 36.0° | 19.9° → 25.0° | 99.7° → 46.5° | 32.9° → 23.1° |
| Most turn at one node | 18.0° → 15.4° | 17.9° → 15.3° | 18.0° → 18.0° | 17.4° → 13.5° | 18.0° → 18.0° | 18.0° → 16.2° |
| Shoots bowing under 1% | 1.49% → 0.04% | 2.06% → 0.06% | 0 → 0 | 3.49% → 0.02% | 0 → 0 | 0 → 0.02% |
| Median bow, of length | 0.047 → 0.078 | 0.039 → 0.073 | 0.123 → 0.144 | 0.032 → 0.066 | 0.147 → 0.172 | 0.066 → 0.067 |
| Median tortuosity | 1.048 → 1.065 | 1.065 → 1.080 | 1.095 → 1.120 | 1.062 → 1.074 | 1.090 → 1.123 | 1.046 → 1.048 |
| Forks with more than one node | 765/3930 → 2896/5229 | 684/3115 → 2512/4279 | 4334/4664 → 4260/6103 | 2579/8296 → 7617/11817 | 359/379 → 194/309 | 4994/21136 → 2977/24338 |
| Median twig radius over thinnest | 1.69 → 1.89 | 2.10 → 2.66 | 2.83 → 2.28 | 1.78 → 2.18 | 3.17 → 2.01 | 1.00 → 1.00 |
| Curve points, full detail | 29,122 → 41,550 | 21,010 → 31,496 | 46,904 → 54,264 | 57,213 → 88,065 | 30,515 → 29,831 | 129,893 → 136,021 |
| Curve points, coarse floor | 9,219 → 9,219 | 5,994 → 5,994 | 10,147 → 10,147 | 15,786 → 15,786 | 9,439 → 9,439 | 30,978 → 30,978 |
| Whole-tree wood triangles | 135,640 → 202,692 | 82,076 → 126,608 | 160,384 → 199,064 | 177,228 → 308,548 | 166,020 → 185,796 | 332,496 → 387,448 |
| Whole-tree wood vertices | 121,892 → 167,816 | 80,231 → 109,688 | 161,315 → 182,152 | 197,220 → 284,147 | 135,348 → 141,411 | 417,637 → 424,711 |
| Close wood triangles (0.25 of the distance) | 589,288 → 835,360 | 240,240 → 322,100 | 307,184 → 369,476 | 573,988 → 858,404 | 866,908 → 977,844 | 557,560 → 649,832 |
| Foliage instances | 20,665 → 20,665 | 30,711 → 30,711 | 37,288 → 37,288 | 55,889 → 55,889 | 24,880 → 24,880 | 44,521 → 48,305 |
| Leaf area (sum of squared scale) | 20,685 → 20,632 | 30,615 → 30,647 | 37,062 → 35,707 | 55,920 → 54,141 | 24,461 → 24,060 | 60,725 → 65,313 |
| Build, median of 5 | 0.070 → 0.077 s | 0.055 → 0.053 s | 0.073 → 0.081 s | 0.124 → 0.128 s | 0.072 → 0.075 s | 0.169 → 0.201 s |

Three rows move the wrong way and are kept:

- **Oak and beech turn more within 8 cm than before** (24.8° → 28.9°, 19.9° → 25.0°). Their shoots were nearly straight; they now curve at the 20 cm radius every species shares, which is 23° in 8 cm, plus one node's share.
- **Leaf area falls 3.7% on the birch and 3.2% on the beech.** A bend takes length from the straight spans beside it and a rigid spray is shrunk to its span (`foliage_pack.rs`). The spruce gains 7.6% area and 8.5% instances, because its internodes are now even and more fronds fit whole.
- **The willow and the birch have fewer multi-node forks.** Their internodes are longer (30 and 47 cm), so more of their short forks are one internode.

Against the rejected checkpoint `e853d255b`, full-detail curve points fall on every species (maple 46,687 → 41,550, oak 34,717 → 31,496, birch 83,120 → 54,264, beech 97,111 → 88,065, willow 43,261 → 29,831, spruce 137,899 → 136,021) and whole-tree wood triangles on every species but the spruce (352,668 → 387,448).

## Seen

RTX 3080, 1024×1024, seed 42, each preset at its own age, `--no-figure`. The base binary was built in its own worktree. Full-size stills are in `/tmp/telperion-gallery/organic-sympodial-twigs/{before,after}/`, 28 each: `<preset>-{whole,bare,closeup-bare,closeup-whole}.png` for the six species and `{oregon-white-oak,japanese-maple}-macro-{bare,whole}.png`. The checkpoint's stills are beside them in `prior-e853d255b/`; their cameras could not be recovered.

- [`macro-before-after.jpg`](./macro-before-after.jpg): oak and maple, a frame about 1.06 m across at the stem (`fov` 20, `distance` 3.0, `elevation` 4, oak `azimuth` 115 `targetHeight` 0.86, maple `azimuth` 250 `targetHeight` 0.8), bare above and in leaf below, base left of this build in each pair.
- [`closeup-bare-before-after.jpg`](./closeup-bare-before-after.jpg) and [`closeup-whole-before-after.jpg`](./closeup-whole-before-after.jpg): the six species at `{"fill":2.2,"targetHeight":0.72}`, base left of this build.
- [`whole-tree-after-sheet.jpg`](./whole-tree-after-sheet.jpg): the six species whole, in leaf and bare, this build.

I viewed the four after macros and the base's oak and maple bare macros at full size, the four sheets, and at full size the willow whole pair, the birch bare close-up and the spruce close-up in leaf. What they show:

- **Macro, bare.** The base's shoots are straight rods meeting at crisp V joints. Here every shoot curves along its length and forks leave as curved shoots. No elbow and no straight hairline fork.
- **Macro, in leaf.** Every leaf sits on a shoot; I found none floating. The contact tests hold the same within 0.5 mm.
- **Close and whole.** The six crowns keep their form and density. The willow still weeps, its curtain a little shorter and its crown a little wider than on the base; a first version of the turn limit had rounded the crown out and lost the curtain, which is why the limit is a rate (spec, Decision Context).
- **Not as good as the reference.** The oak's twigs are still long and thin beside the reference photograph's short stout ones. Their length and radius come from the oak's rows, which this spec does not touch.

A curved shoot that points at the lens looks hooked, where a straight one did not. In a first macro framing 1.6 m from the stem two dark hooks stood out on the oak; both were one shoot (twig run 13055) 0.5 to 0.9 m from the lens, heading within 9° of the view ray and turning 3° to 9° a node. The macro camera now stands 3 m back with a 20° lens, where shoots that near are rarer and less magnified. It is a property of the view, and a real twig shows it too.

## Found, not changed

- **Structural limb tips end in a hook.** On the oak, seed 42, at its preset age, 159 windows of drawn wood turn over 60° within 6 cm, all of them in wood of radius 4.3 mm or more, none in the twig layer; the list is the same on `d834c2460`. One is at `[-0.22, 9.28, -0.90]`, where a `Branch` node sits 8 mm behind its limb's tip. It shows in a macro still as a small curl at the end of a limb. It is in the structure, not in `twigs.rs`, and needs its own spec.
- **A twig's first edge runs inside its bearer.** A twig starts at a point along its bearer's segment and hangs from the node at the segment's end, so its first edge lies along the bearer, 1.7 cm at the median and up to 20 cm. On thick wood it is hidden. A few origins lie outside the drawn bearer (oak 3 of 1,795 by up to 4.6 mm, birch 47 of 3,207 by up to 38 mm). The same on `d834c2460`.

## `generation_digest`, seed 42

`{"fieldOnly":{"field":"6b8c2688b61e3af5","leaves":"669b18c6d2d9c95b","plan":"e22efbfee3ddb6c2"},"mesh":"3085434cf74b8bef","pipeline":{"element":"203faaecc370af15","field":"6b8c2688b61e3af5","leaves":"28b886a8d77efc18","plan":"e22efbfee3ddb6c2","structure":"3351ee81e4495976","tree":"29cedec585e30ebf","wood":"ed5da8fbbdad7f4d"},"preset":"japanese-maple","seed":42}
{"fieldOnly":{"field":"f0625ff8613a8496","leaves":"669b18c6d2d9c95b","plan":"5d9de0889db2e9e5"},"mesh":"5d5258ff82a855ec","pipeline":{"element":"945ecfc269e49590","field":"f0625ff8613a8496","leaves":"6e4c16f9437acd6e","plan":"5d9de0889db2e9e5","structure":"6616dd810b036539","tree":"1b2a885af3252b53","wood":"f3e20c4c637c8bb3"},"preset":"oregon-white-oak","seed":42}
{"fieldOnly":{"field":"7e9d0f99075949f3","leaves":"669b18c6d2d9c95b","plan":"765fb818e5876a50"},"mesh":"e2212d50cd03b51e","pipeline":{"element":"73ac0b1271143b07","field":"7e9d0f99075949f3","leaves":"cc2f3fe034c5caa9","plan":"765fb818e5876a50","structure":"15ffbe0bc905a9b8","tree":"ddd631d7c8818c6d","wood":"c613dc1f0a2aa3c0"},"preset":"silver-birch","seed":42}
{"fieldOnly":{"field":"a021e6aed0b7cbcf","leaves":"669b18c6d2d9c95b","plan":"b1935aaadc063b99"},"mesh":"0fb45e74e0a00247","pipeline":{"element":"7bf1bf0f5792b5b1","field":"a021e6aed0b7cbcf","leaves":"b9a1748f39818a31","plan":"b1935aaadc063b99","structure":"0f802bf3aa9c45d6","tree":"de7b3e6a855c1ffd","wood":"f2323b11a2fc2ccc"},"preset":"european-beech","seed":42}
{"fieldOnly":{"field":"b2f0ac036de2f06f","leaves":"669b18c6d2d9c95b","plan":"1b02388dd7e8a8bd"},"mesh":"95b5b54780a2e799","pipeline":{"element":"b6295525bea695f2","field":"b2f0ac036de2f06f","leaves":"c734d6baf220a71b","plan":"1b02388dd7e8a8bd","structure":"92cd9c2c53a8b862","tree":"a09455f1974ac35a","wood":"f94ae12da363cd35"},"preset":"weeping-willow","seed":42}
{"fieldOnly":{"field":"53db163cf172e736","leaves":"669b18c6d2d9c95b","plan":"5895472efa73bdd6"},"mesh":"9be2fe33e1468c63","pipeline":{"element":"a135b818ba6cb724","field":"53db163cf172e736","leaves":"d7708e131a97c044","plan":"5895472efa73bdd6","structure":"711cd4e6ba2a2d05","tree":"222cf569e38bbe26","wood":"fdfb1dd627d29ad5"},"preset":"norway-spruce","seed":42}_SEEDS=42 cargo run --profile ci -p telperion-render --example generation_digest <the six presets>`:

```json
{"fieldOnly":{"field":"6b8c2688b61e3af5","leaves":"669b18c6d2d9c95b","plan":"e22efbfee3ddb6c2"},"mesh":"3085434cf74b8bef","pipeline":{"element":"203faaecc370af15","field":"6b8c2688b61e3af5","leaves":"28b886a8d77efc18","plan":"e22efbfee3ddb6c2","structure":"3351ee81e4495976","tree":"29cedec585e30ebf","wood":"ed5da8fbbdad7f4d"},"preset":"japanese-maple","seed":42}
{"fieldOnly":{"field":"f0625ff8613a8496","leaves":"669b18c6d2d9c95b","plan":"5d9de0889db2e9e5"},"mesh":"5d5258ff82a855ec","pipeline":{"element":"945ecfc269e49590","field":"f0625ff8613a8496","leaves":"6e4c16f9437acd6e","plan":"5d9de0889db2e9e5","structure":"6616dd810b036539","tree":"1b2a885af3252b53","wood":"f3e20c4c637c8bb3"},"preset":"oregon-white-oak","seed":42}
{"fieldOnly":{"field":"7e9d0f99075949f3","leaves":"669b18c6d2d9c95b","plan":"765fb818e5876a50"},"mesh":"e2212d50cd03b51e","pipeline":{"element":"73ac0b1271143b07","field":"7e9d0f99075949f3","leaves":"cc2f3fe034c5caa9","plan":"765fb818e5876a50","structure":"15ffbe0bc905a9b8","tree":"ddd631d7c8818c6d","wood":"c613dc1f0a2aa3c0"},"preset":"silver-birch","seed":42}
{"fieldOnly":{"field":"a021e6aed0b7cbcf","leaves":"669b18c6d2d9c95b","plan":"b1935aaadc063b99"},"mesh":"0fb45e74e0a00247","pipeline":{"element":"7bf1bf0f5792b5b1","field":"a021e6aed0b7cbcf","leaves":"b9a1748f39818a31","plan":"b1935aaadc063b99","structure":"0f802bf3aa9c45d6","tree":"de7b3e6a855c1ffd","wood":"f2323b11a2fc2ccc"},"preset":"european-beech","seed":42}
{"fieldOnly":{"field":"b2f0ac036de2f06f","leaves":"669b18c6d2d9c95b","plan":"1b02388dd7e8a8bd"},"mesh":"95b5b54780a2e799","pipeline":{"element":"b6295525bea695f2","field":"b2f0ac036de2f06f","leaves":"c734d6baf220a71b","plan":"1b02388dd7e8a8bd","structure":"92cd9c2c53a8b862","tree":"a09455f1974ac35a","wood":"f94ae12da363cd35"},"preset":"weeping-willow","seed":42}
{"fieldOnly":{"field":"53db163cf172e736","leaves":"669b18c6d2d9c95b","plan":"5895472efa73bdd6"},"mesh":"9be2fe33e1468c63","pipeline":{"element":"a135b818ba6cb724","field":"53db163cf172e736","leaves":"d7708e131a97c044","plan":"5895472efa73bdd6","structure":"711cd4e6ba2a2d05","tree":"222cf569e38bbe26","wood":"fdfb1dd627d29ad5"},"preset":"norway-spruce","seed":42}
```

## Verification

Recorded in the commit that follows the gate.
