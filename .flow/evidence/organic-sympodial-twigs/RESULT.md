# Result: organic-sympodial-twigs

15 Dec 2026. Branch `feat/organic-sympodial-twigs-3` on `master` at `b722185ae`. This is the third result of the spec. The first (checkpoint `e853d255b`) was rejected by the host for elbows and hairline forks. The second (`580dad913`) was rejected by the independent visual gate on 14 Dec 2026 as wire: long thin nearly straight rods. This one is the second geometry pass the host then asked for.

## Outcome

A broadleaf's carried twigs are now jointed every 9 cm, fork into compact shoots that fork again into spurs, are two to three times as stout for their length, and leave thick wood through a collar. On the maple, oak and beech the median run of near-straight wood fell from 14 to 15 cm to 8 cm, the median shoot from 77 to 110 diameters long to 32 to 39, and 38% to 44% of all shoots are spurs of 10 cm or less where there were none. The willow and the birch keep their arches with shorter straight runs. The spruce and the Scots pine keep their look: their stills show no difference from `master` that I can see, the spruce drawing 2.5% more sprays and 8% more whole-tree wood triangles, the pine 0.7% fewer sprays.

It is nearer the reference and not there. The oak reads as crooked woody twigs with spurs. The maple still reads as a dense fan of fine jointed lines. Every twig is straight between its nodes, because a rigid spray needs straight wood under it, and at a frame 40 cm across that shows ("Seen").

The cost is wood. Against the rejected build, whole-tree wood triangles rise 30% to 38% on the oak, birch, beech and willow and fall 6% on the maple. **Against `master` they rise 46% (willow) to 162% (beech).** The willow's leaf area is 4.7% under the rejected build's and 6.3% under `master`'s.

## Measured, age 40, seed 42

`cargo test --profile ci -p telperion-core --test organic_twigs report_six -- --ignored --nocapture`. Every shoot is measured from its own collar to its tip. Form rows are the rejected build → this build; `master` was not measured with them. Cost rows are `master` (`d834c2460`, the same at `b722185ae`) → rejected → this build.

| | Japanese maple | Oregon white oak | Silver birch | European beech | Weeping willow | Norway spruce |
|---|---:|---:|---:|---:|---:|---:|
| Longest near-straight run of a shoot, cm, median | 14.3 → 8.5 | 14.6 → 8.0 | 26.0 → 16.0 | 15.4 → 8.2 | 52.1 → 21.0 | 19.7 → 19.9 |
| the same, ninth decile | 20.1 → 11.0 | 20.7 → 11.6 | 35.4 → 21.7 | 22.3 → 11.0 | 61.2 → 32.9 | 31.5 → 31.7 |
| the same, longest in the tree | 42.2 → 36.6 | 49.0 → 34.0 | 72.2 → 50.3 | 66.1 → 31.0 | 163.9 → 90.5 | 81.0 → 81.0 |
| Turn of heading per 6 cm window, median | 2.5° → 5.9° | 0° → 7.5° | 0° → 0° | 0° → 7.2° | 0° → 0° | 0° → 0° |
| the same, ninth decile | 10.5° → 16.2° | 9.1° → 17.4° | 12.8° → 9.4° | 8.5° → 17.0° | 14.4° → 10.4° | 6.3° → 5.9° |
| the same, most | 20.7° → 22.3° | 19.6° → 23.3° | 30.4° → 22.1° | 17.9° → 22.9° | 35.7° → 24.5° | 17.1° → 17.2° |
| Length over base diameter, median | 110 → 39 | 77 → 32 | 168 → 116 | 97 → 38 | 231 → 208 | 93 → 94 |
| the same, ninth decile | 244 → 99 | 190 → 69 | 410 → 266 | 242 → 90 | 579 → 537 | 167 → 168 |
| Tip diameter, median, mm | 1.53 → 2.44 | 2.17 → 2.84 | 1.29 → 1.61 | 1.77 → 2.74 | 1.20 → 1.66 | 2.16 → 2.16 |
| Twig node diameter, median and thinnest, mm | 2.50, 2.27 | 3.51, 2.70 | 2.31, 1.39 | 2.98, 2.64 | 2.11, 1.49 | 2.16, 2.16 |
| Shoots off a limb, off a shoot, off a fork | 2,477 5,229 0 → 2,477 4,874 1,834 | 1,795 4,279 0 → 1,795 5,679 1,864 | 3,207 6,103 0 → 3,207 7,887 1,103 | 4,705 11,817 0 → 4,705 15,620 4,594 | 2,494 309 0 → 2,494 667 11 | 11,499 21,494 0 → 11,499 21,527 0 |
| Their median lengths, cm | 50 22 → 31 12 6 | 51 23 → 48 11 4 | 96 44 → 98 35 14 | 55 25 → 52 12 5 | 141 68 → 141 57 31 | 48 21 → 48 21 |
| Share of shoots 10 cm or less (spurs) | 0.1% → 38.5% | 0 → 44.2% | 0 → 2.1% | 0 → 38.0% | 0.2% → 0.2% | 1.9% → 1.9% |
| Most turn within 8 cm of a shoot | 27.6° → 30.5° | 28.9° → 31.7° | 36.0° → 22.5° | 25.0° → 30.2° | 46.5° → 24.5° | 23.1° → 22.5° |
| Shoots of 15 cm or more bowing under 1% | 1.3% → 0.8% | 1.7% → 0.3% | 0 → 1.7% | 2.9% → 0.3% | 0 → 0.1% | 59.6% → 59.8% |
| Median bow of a primary, of length | 0.081 → 0.058 | 0.068 → 0.062 | 0.157 → 0.153 | 0.063 → 0.050 | 0.180 → 0.216 | 0.051 → 0.048 |
| Curve points, full detail | 29,122 → 45,970 → 48,232 | 21,010 → 35,160 → 50,014 | 46,904 → 59,531 → 89,980 | 57,213 → 98,285 → 137,573 | 30,515 → 30,115 → 54,321 | 129,893 → 125,065 → 125,073 |
| Curve points, coarse floor | 9,219 all three | 5,994 all three | 10,147 all three | 15,786 all three | 9,439 all three | 30,978 all three |
| Whole-tree wood triangles | 135,640 → 219,488 → 206,740 | 82,076 → 135,908 → 179,012 | 160,384 → 218,696 → 299,040 | 177,228 → 337,020 → 464,604 | 166,020 → 187,252 → 243,228 | 332,496 → 357,092 → 357,772 |
| the same, against `master` | +52% | +118% | +86% | +162% | +46% | +8% |
| Foliage instances | 20,665 all three | 30,711 all three | 37,288 all three | 55,889 all three | 24,880 all three | 44,521 → 44,863 → 45,625 |
| Leaf area (sum of squared scale) | 20,685 → 20,672 → 20,423 | 30,615 → 30,646 → 30,675 | 37,062 → 36,245 → 37,190 | 55,920 → 55,139 → 55,122 | 24,461 → 24,033 → 22,910 | 60,725 → 61,248 → 62,250 |
| Build, s | 0.065 → 0.084 → 0.084 | 0.046 → 0.055 → 0.064 | 0.071 → 0.082 → 0.121 | 0.115 → 0.144 → 0.212 | 0.077 → 0.073 → 0.099 | 0.181 → 0.174 → 0.187 |

The first two build times of each cell are medians of five from the earlier results; the last is one run on a machine busy with other builds.

Rows that move the wrong way and are kept:

- **The wood.** Nodes at 9 cm for 17, two more orders of shoot and a collar. The maple alone fell, its leaders ending in their pairs. What it would take to spend less is under "Open".
- **The willow's leaf area, 6.3% under `master`.** Its whips are laid node by node where they arch, and a long willow spray is shrunk to the short straight wood there.
- **A stiff primary bows less from its chord** (0.081 → 0.058 on the maple). It no longer sweeps one way; it crooks about its line, which the turn-per-window rows show instead.
- **The stiff broadleaves turn 2° to 5° more within 8 cm.** The bound is 32° and the oak is at 31.7°.
- **The spruce draws 1.7% more sprays** than the rejected build; its wood is the same to eight points.

At their own preset ages (`master` → this build, seed 42): Scots pine 33,364 → 33,137 sprays, leaf area 42,022 → 41,425 (-1.4%); `ordinary` the same count, area -1.4%; Yoshino cherry the same count, area -1.9%; weeping willow (age 51) the same count, area 36,625 → 34,151 (-6.8%); Japanese maple (age 48) area -1.1%; Telperion +0.2% and Laurelin -0.3%; the date palm, which has no carried twigs, unchanged to the point. Curve points about double on every broadleaf preset (`ordinary` 20,506 → 50,422, cherry 15,647 → 37,079, Telperion 135,328 → 262,700, Laurelin 191,044 → 400,376).

**The Scots pine was nearly shipped 16% thinner.** It is the one preset between one and five leaf years (three). With leaf persistence running to five years it was laid half as stiff leafy wood and drew 27,874 sprays. Persistence is whole at three years now (`747a93fe2`); it drew 33,144 then, and 33,137 since its forks leave by the phyllotaxis. Found by the all-preset line above, not by any test (`FRICTION.md`).

Measured and not taken: nodes at 8 cm (straight run 7.3 to 7.7 cm at the median, 7.1% to 8.5% more whole-tree triangles than at 9 cm, no difference at a 1 m frame), and a crook gain of 1.6 (median bow 0.054 → 0.055).

## Seen

RTX 3080, 1024×1024, seed 42, each preset at its own age, `--no-figure`. Stills: `/tmp/telperion-gallery/organic-sympodial-twigs/after/`, 30, also in `/tmp/twigs3/after-r3/` with checksums in `/tmp/twigs3/after-r3.md5` (the shared directory was overwritten by another session once; it matched its checksums when this was written). All 30 were rendered again after review round 5, and the willow's, the spruce's and the birch's after rounds 6 and 7 on the final head. Against the stills of `747a93fe2`, before those rounds: 18 of the 30 are the same to the byte, the birch's differ in up to 4 pixels, the willow's in up to 35, and the four spruce stills in 0.8% to 1.6% of their pixels, scattered over the whole tree. The spruce's last change moved its sprays by one and its pixels by 0.7% to 1.3%; I take that for the camera's framing following the tree's bounds, which I did not measure. `before/` holds `master`'s 28 and `/tmp/twigs3/after-r2/` the rejected build's.

- 28 as before: `<preset>-{whole,bare,closeup-bare,closeup-whole}.png` at the default camera and `{"fill":2.2,"targetHeight":0.72}`, and `{oregon-white-oak,japanese-maple}-macro-{bare,whole}.png` (`fov` 20, `distance` 3.0, `elevation` 4; oak `azimuth` 115 `targetHeight` 0.86, maple 250 and 0.8).
- 2 new: `oregon-white-oak-spray-sky-bare.png` (`{"azimuth":90,"elevation":-20,"targetHeight":0.97,"fov":14,"distance":1.6}`) and `japanese-maple-spray-sky-bare.png` (`azimuth` 0, `targetHeight` 0.95, the rest the same). The frame is about 40 cm across at the tree's axis. The camera looks at a point on the axis from 20° below, so the spray in frame is the one that happened to stand clear there, chosen from about twenty candidates.

Sheets beside this file: [`macro-before-after.jpg`](./macro-before-after.jpg) (`master`, rejected, this build; oak and maple, bare then in leaf), [`sky-spray.jpg`](./sky-spray.jpg) (the reference photograph, the oak, the maple), [`closeup-bare-before-after.jpg`](./closeup-bare-before-after.jpg) and [`closeup-whole-before-after.jpg`](./closeup-whole-before-after.jpg) (`master` left of this build), [`whole-tree-before-sheet.jpg`](./whole-tree-before-sheet.jpg), [`whole-tree-after-sheet.jpg`](./whole-tree-after-sheet.jpg), [`scots-pine-closeup-before-after.jpg`](./scots-pine-closeup-before-after.jpg).

I viewed every one of the 30 stills of this build, at full size or on these sheets, the rejected build's macros beside them, and the two sky sprays beside `S4-robur-frosted-twig-spray.jpg`. What they show, the shortfalls first:

- **Against the reference, both sky sprays fall short.** The photograph's twig is stout and knobby: a thick axis, spurs 2 to 4 cm long that curve up and end in swollen buds, bark relief throughout. The oak spray here has the pattern (a leader that changes direction at its forks, spurs to one side, tips turned up) drawn in smooth even tubes a third as thick for their length, with straight spurs, flat ends and no buds. Its longest stretch crosses a third of the frame in four internodes that read as nearly one line.
- **The maple sky spray is a fork diagram.** Y forks at opposite pairs and a visible turn at each node are right for a maple, and are what changed. But the internodes are straight, thin and even, and the lower half of the frame is a mesh of such lines. Closer to the top shoots (`/tmp/twigs3/sky5/japanese-maple-0.97-270.png`) single internodes fill the frame as straight rods.
- **Maple macro, bare: improved, still fine lines.** Against the rejected build there are Y forks, fewer long leaders, stouter wood and less of a quill fan. The crown top still reads as a dense tangle of thin lines radiating from the limbs. I would not be surprised if the gate says "needles" of it again.
- **Oak macro, bare: the clearest gain.** The rejected build's long hairlines are jointed twigs that change direction, carry short spurs and stand visibly thicker. Three or four long shoots at the frame's right still run nearly straight for 30 cm.
- **Beech close-up, bare.** The outer crown reads as flat zig-zag sprays with short side shoots, where it read as antennae.
- **Willow close-up, bare.** Smooth arches over the top, no polygonal corner. One short upright shoot stands above the crown at the right of the whole-tree stills.
- **Birch.** Hanging arcs as before, more of them forked.
- **In leaf.** All six crowns keep their form and density on the whole-tree and close-up sheets; I found no floating leaf in the two macros in leaf. The willow's curtain is no thinner to the eye for its 6% of area.
- **Spruce and Scots pine.** No difference I can see from `master`. Their forks leave by the phyllotaxis since review round 5, where they left by a keyed side: I viewed the spruce's four stills and the pine's two close-ups beside those of `747a93fe2`, and the spruce's again after the level-off arc widened to 1.13 m in round 7, and could not tell them apart in form or density.

## Found, not changed

- **Structural limb tips end in a hook**, in wood of radius 4.3 mm or more, the same on `master` (the first result measured 159 windows over 60° within 6 cm on the oak). It needs its own spec.
- **A needled tree with almost no twig reach loses sprays.** Measured on the first build and not again on this one: the spruce of `attachment_tests` with `twigReachM` walked to 0.05, seed 101, age 50, drew 2.8% fewer sprays with its forks and half with them turned off. No shipped preset is near it.
- **A twig's first edge runs inside its bearer**, 1.7 cm at the median, the same on `master`. Every measurement above starts at the twig's own first node.

## `generation_digest`, seed 42

`DIGEST_SEEDS=42 cargo run --profile ci -p telperion-render --example generation_digest japanese-maple oregon-white-oak silver-birch european-beech weeping-willow norway-spruce scots-pine`:

```json
{"fieldOnly":{"field":"88bd066f30a18b7a","leaves":"669b18c6d2d9c95b","plan":"19b8703babdacc01"},"mesh":"e6053ee0c9f1a4d3","pipeline":{"element":"b91e3ec327774b2c","field":"88bd066f30a18b7a","leaves":"9b06dc11ce520822","plan":"19b8703babdacc01","structure":"c7a63a2d775575bb","tree":"cacac737c82660c2","wood":"92d96fc79cf069bf"},"preset":"japanese-maple","seed":42}
{"fieldOnly":{"field":"036be661d32ba666","leaves":"669b18c6d2d9c95b","plan":"7c91fdd76e5ca577"},"mesh":"2d19e8a06ce51706","pipeline":{"element":"945ecfc269e49590","field":"036be661d32ba666","leaves":"bbadcc0237c8a824","plan":"7c91fdd76e5ca577","structure":"5f648714a5561234","tree":"dc21727abcfef550","wood":"4b00aee37ba5c3c3"},"preset":"oregon-white-oak","seed":42}
{"fieldOnly":{"field":"08f25dacd3a4e3f9","leaves":"669b18c6d2d9c95b","plan":"e1b926080ef727c3"},"mesh":"13fa5bfc68a35658","pipeline":{"element":"90f6a86a87f7a97d","field":"08f25dacd3a4e3f9","leaves":"d3ce6812eb5d2cde","plan":"e1b926080ef727c3","structure":"72182f2e8cfe197d","tree":"fc2b2bc1865dba9c","wood":"8e44732e217a9176"},"preset":"silver-birch","seed":42}
{"fieldOnly":{"field":"0a0f912e977e1523","leaves":"669b18c6d2d9c95b","plan":"110785b68b331fba"},"mesh":"ea5a8811645c6380","pipeline":{"element":"aee25f6af126450a","field":"0a0f912e977e1523","leaves":"166a041af5ec2c49","plan":"110785b68b331fba","structure":"ec3f53b8c31aa442","tree":"0bf751bdd450f1fa","wood":"d0e00ba0e8a78a5c"},"preset":"european-beech","seed":42}
{"fieldOnly":{"field":"670ac51bf0c2426a","leaves":"669b18c6d2d9c95b","plan":"28ffebf8e2c2e165"},"mesh":"9a5f5e9bebb278da","pipeline":{"element":"4989552176e7ac8e","field":"670ac51bf0c2426a","leaves":"5463de246ca1a08b","plan":"28ffebf8e2c2e165","structure":"ea97bfdc67445acd","tree":"4b00301e5322cdb5","wood":"55a4684c3298426b"},"preset":"weeping-willow","seed":42}
{"fieldOnly":{"field":"bae0b7f0fdd0a9dc","leaves":"669b18c6d2d9c95b","plan":"72e4eb6aa71a8743"},"mesh":"38434d639f25a3a4","pipeline":{"element":"a135b818ba6cb724","field":"bae0b7f0fdd0a9dc","leaves":"203bd7d4eeebc8dd","plan":"72e4eb6aa71a8743","structure":"e388a0e409637eb8","tree":"c0350c1316114daa","wood":"763fddbd54bed226"},"preset":"norway-spruce","seed":42}
{"fieldOnly":{"field":"ac3a48060a3b02f6","leaves":"669b18c6d2d9c95b","plan":"968571e19d1a8a75"},"mesh":"e1130f46a0e78f0c","pipeline":{"element":"825b394f6f3ad976","field":"ac3a48060a3b02f6","leaves":"e5ac328fe267c014","plan":"968571e19d1a8a75","structure":"f39317ff32f3a48e","tree":"2cb415340592a518","wood":"a425e2b9e082073e"},"preset":"scots-pine","seed":42}
```

## Verification

On the final head: thirteen commits on the rejected `580dad913`, seventeen on `master` at `b722185ae`.

- `cargo fmt --all -- --check` clean; `generation_limit_guard` 2 passed; `telperion-render --lib compile_size` 2 passed; `organic_twigs` 4 passed and its report; `--lib twig attachment mesh_detail spray foliage_pack` 50 passed.
- The whole workspace under the gate's nextest profile, run directly inside the queue (`telperion-heavy 8 --threads 4 -- cargo nextest run --no-fail-fast --cargo-profile ci --workspace --profile gate`) on `b1d5e86ae`, the last commit that changes code: 1,230 run, 1,228 passed, 2 failed, 60 skipped, 282 s. The run before it, on round 5's code, had a third failure of mine: `generation_limit_guard` named two clamps I had not classified (`FRICTION.md`).
- One test changed after that run, in `575cefa94`: the bound test took its traits from a module built only with the `geometry` feature, so the core's lib tests did not compile without default features (review round 8, S12; reproduced, then fixed). `cargo test --profile ci -p telperion-core --no-default-features --lib`: 175 passed.
- `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py`, on `575cefa94`, the last commit that touches `crates/`: the package check ran its 30 s and the node suite its 557 tests without failing, and the core without geometry passed (175 tests). Its test run reran the last failed set first, the two tests below, and ran no suite after them; the direct run above stands in for it.

**The local gate is not green.** Both failures are in `crates/telperion-render/tests/`, which this build may not touch (host, 14 Dec 2026: documented here, fixed separately). Both need a GPU and are skipped in CI.

- `forest::batched_forest_enforces_max_heroes_reports_memory_and_keeps_draws_low`: 15 draw calls against a bound of 14, the same on `master`.
- `prefix_lod::crown_coverage_is_preserved_across_prefixes` **now fails at a different bound, and by this build's doing.** At a 25% foliage prefix the oak covers 1.307 times its full crown against a bound of 1.30; the test stops there. On `d834c2460` it reads 1.271 at 25% and 1.499 at 6% (bound 1.50), for the beech 1.193 and 1.499. The rejected build failed at the beech's 6% (1.517). The oak's full-crown coverage in that view fell from 0.0508 of the frame to 0.0471 (-7%) with its leaf area unchanged. The cause was not measured; the likely one is that more of its leaves sit on short spurs and overlap. So the bound is not only tight on its base; this build moves the reading by 0.036.

Review, `gpt-6.3-astra` on Main Codex: rounds 1 and 2 `NEEDS_WORK`, round 3 `SHIP` on `cad2e5552` (the rejected build), round 4 `NEEDS_WORK` on `fd96b6312` (S7 to S10), round 5 `NEEDS_WORK` on `a0a4c7895` (S9 and S10 resolved; S7 and S8 open), round 6 `NEEDS_WORK` on `181aaa709` (S7: an internode longer than the one before it; S8: a fork's side under pure needles), round 7 `NEEDS_WORK` on `fa0f92a35` (the decline of S8 accepted; S7: rounding lays an internode longer than meant), round 8 `NEEDS_WORK` on `631271d5d` (S7 resolved on a proved bound; S12: the new test did not build without geometry, fixed in `575cefa94`). Round 8 was the cap; the host allowed a ninth for S12 (15 Dec 2026), and round 9 is `SHIP` on `cdddffc5a`, with no new finding. The commit after it changes this sentence only, so it was not reviewed again. The QA stage is skipped: a generator spec with nothing UI-observable to drive.
