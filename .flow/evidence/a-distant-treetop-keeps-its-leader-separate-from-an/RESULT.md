# Separating the leader of a wide stick, 31 Dec 2026

The untreated age-40 willow, seed 2, had a mixed group on its clothed
3.2 m step. The stick measured 1.275788 m across a chord of 0.519321 m.
Its endpoint stayed on the tree but its drawn top rose 0.560999 m above
the full tree, beyond the existing 0.533333 m allowance.

## CPU proof

Base `6cccb428c2fa26cd5df31455c3e789f22882b640` is master without #626.
The assertion on two sticks in
`wood::tests::only_a_stick_wider_than_its_chord_gives_the_leader_its_own_run`
failed at test-only `fe51d7205` with one stick. It passed on
`842954a71ef5145b0c44e3278ff404126e65decb`, including the equality case,
the two stretches of the leader and the tied neighbours in their original
order. The shared fitting callback in shoots still asks only to keep or halve.

The unchanged round leader, longer side twig and drooping tip controls
and both species tests passed on each side. The species tests ask for at
least seven seeds of twelve at or below 1 and none above 2.7. Each seed
takes its worst score over all steps with and without foliage.

| Species | Passing seeds | Mean score | Worst score | Remaining misses |
|---|---|---|---|---|
| Willow, age 40 | 8 → 11 | 0.9570 → 0.9187 | 1.0613 → 1.0613 | 1 |
| Silver birch, preset age | 10 → 10 | 0.9405 → 0.9405 | 1.0722 → 1.0722 | 1, 8 |

## Method

An uncommitted diagnostic in each arm used the step tests' `grown`,
`strays`, `top` and `drawn_top` on seeds 1–12. It rebuilt bare steps on
the same curve and checked accepted stretch indices against a bitmap,
recording ordered memberships, raw leader diameter and chord, the final
leader run and endpoint height. Each face's cross product was tested for
finite, nonzero length and dotted with its stored corner normals. The
projection ratio compares mean summed absolute projected wood face area
across eight horizontal views. It counts overlap and measures potential
raster work. No runtime or GPU timing conclusion follows from it.

The raw directory holds the temporary trace, comparator and logs locally.
This checkout has no `space_hash.rs` example. The trace compares position
and index checksums for step wood and foliage within this run.

## Where the height came back

The 109 clothed and 109 bare willow steps changed nine and one times
respectively. Of 119 clothed and 119 bare birch steps, only one clothed
step changed. All 445 others kept their measurements, checksums and
ordered memberships. None of 24 warmup fits triggered.

Each arm accepted every input stretch once. Each split replaced a single
mixed group by two with the same combined membership and one leader
holding the top stretch. The leader run and apex height stayed fixed,
and no split added a box-halving retry. No seed's worst score rose.
Willows 2, 10 and 11 recovered. Willow 3 improved within its limit.

All 11 changes reduced absolute drawn height error. Eight increased
outline error, most on willow 8 by 0.03051 m. Five reduced least cover,
most on willow 11 by 0.01419 at 2.263 m. Its 3.2 m visible wood ratio
fell from 0.95061 to 0.91519. No coverage threshold was crossed.

W denotes willow and B silver birch. All are clothed unless marked bare.
Step size, height error and outline error are in metres. Cover and visible
wood are ratios to full detail. Projection is the new area divided by base.

| Tree and step | Height | Outline | Mean cover | Least cover | Visible wood | Wood triangles | Projection |
|---|---|---|---|---|---|---|---|
| W2 1.6 | 0.19139 → 0.02749 | 0.43477 → 0.42921 | 1.00998 → 1.01271 | 0.98565 → 0.99715 | 1.01042 → 1.02398 | 288 → 294 | 1.03556 |
| W2 2.263 | 0.27687 → 0.02763 | 0.64138 → 0.63907 | 1.00645 → 0.99988 | 0.94477 → 0.94464 | 1.04650 → 1.04372 | 126 → 132 | 0.9899 |
| W2 3.2 | 0.56100 → 0.02797 | 0.75058 → 0.77326 | 1.02502 → 1.00788 | 0.95101 → 0.95389 | 0.99786 → 0.94841 | 48 → 54 | 1.09048 |
| W2 bare 3.2 | 0.29549 → 0.00115 | 0.59338 → 0.60459 | 1.00007 → 0.99557 | 0.92498 → 0.93553 | 0.99048 → 0.99234 | 414 → 420 | 1.02631 |
| W3 3.2 | 0.51437 → 0.01630 | 0.84632 → 0.86693 | 1.01635 → 1.00967 | 0.95937 → 0.94713 | 1.00753 → 0.96578 | 72 → 78 | 1.08285 |
| W8 3.2 | 0.21991 → 0.00797 | 0.78614 → 0.81665 | 1.01133 → 1.01159 | 0.94942 → 0.97437 | 1.02763 → 1.01562 | 66 → 72 | 1.02743 |
| W9 3.2 | 0.28574 → 0.00078 | 0.83039 → 0.84163 | 1.00810 → 1.00056 | 0.96028 → 0.96230 | 1.00069 → 0.98272 | 102 → 108 | 1.08117 |
| W10 3.2 | 0.54616 → 0.01377 | 0.85934 → 0.87804 | 1.00756 → 0.99773 | 0.94231 → 0.92965 | 1.02556 → 0.99752 | 90 → 96 | 1.12357 |
| W11 2.263 | 0.38319 → 0.01775 | 0.49741 → 0.50916 | 1.01012 → 1.00065 | 0.96930 → 0.95511 | 0.99130 → 0.96933 | 150 → 156 | 1.01778 |
| W11 3.2 | 0.47087 → 0.00897 | 0.66477 → 0.64348 | 1.01665 → 0.98946 | 0.95175 → 0.95834 | 0.95061 → 0.91519 | 60 → 66 | 1.00366 |
| B3 4.525 | 0.12589 → 0.02733 | 0.70126 → 0.70784 | 1.02762 → 1.02148 | 0.98880 → 0.97798 | 0.93219 → 0.95055 | 24 → 30 | 1.04687 |

Every changed step gained one stick and six wood triangles. Across all
outputs, wood went from 2,867,300 to 2,867,366 triangles. Foliage stayed
at 3,767,034. The largest projection increase was 12.36% on willow 10.

Every wood triangle had finite, nonzero area. On every changed step
both arms had positive face dot products at all three corners. Elsewhere
35 triangles in 16 outputs had a nonpositive dot with the sum of corner
normals. Counting any nonpositive corner gave 143 triangles in 73 outputs.
The counts matched per output. These pre-existing discrepancies alone
cannot distinguish a shading-normal issue from winding.

## Matched views for host QA

Use each row above with the same seed, age, foliage state, centre, light,
background and pixel alignment for full detail, base and candidate. Lock
the named step. Frame at 6 divided by step size in pixels per metre,
using the same eight horizontal views as the test, spaced 22.5° apart
starting at 0°. Keep native pixels alongside enlarged nearest-neighbour
crops. Inspect the tip on willow 2 with and without leaves, the outline
on willow 8, the least cover and dark wood on willow 11, the projection
gain on willow 10 and the four-to-five-stick change on birch 3.

## Verification and scope

The generation inventory guard passed on base. It flagged two comparisons
on the candidate. Commit `315ca27d6` records why each preserves grown
wood. The guard then passed all three active checks, with its inventory
helper ignored. The renderer's compile-size and shader validation guard
passed its three active checks, with the measurement helper ignored.
Rustfmt and diff whitespace checks passed.

The ci runs used CPUs 6 and 7, nice +10, one build job, two Rayon workers,
one test thread, the 1,024 MiB gate and a 120 s test timeout. Peak reported
Rust test RSS was 150 MiB. The pressure watcher never stopped a job.

The camera preflight used isolated ci Wasm builds and the public TreeEngine
on both revisions. The wood and foliage triangle counts of all 11 rows
matched their native counterparts on each side. The preflight peaked at
442 MiB. The usual winter preset changed base willow 2 to 396 wood triangles.
Asking for steps forces leaf placement even without a foliage output.
For this one bare comparison, both scratch Wasm builds therefore pass
`None, None` for the crown and organ in the same `steps::build` call on
the original curve, retaining the family's bark ages. The full reference
omits leaf and flower geometry. No shipped source changes season or
substitutes a bare tree.

## Matched stills, 31 Dec 2026

[Worst outline changes](outline.jpg) and [largest drops in cover](cover.jpg)
show each step at native resolution and enlarged 2×. Each row selects
the greatest change in that direction across its eight angles. The
reference is the full tree from the base build. Camera and sun matched
exactly in the two arms. Headless Chromium drew WebGL through ANGLE
Vulkan on an RTX 3080, starting with 7,234 MiB free and no competing
compute job. The driver warned of stalls during pixel readback. These
stills provide no timing proof.

The browser harness used a 64 px square, four samples per pixel, and the
same 6 px per group on each side. Its outline is the mean displacement
of occupied row ends shared with full detail, counting quarter-covered
pixels. Cover divides summed alpha by the same full-resolution view's
summed alpha. This diagnostic differs from the CPU sampling grid and
the ten-seed browser release protocol.

* Of 88 views, 67 reduced absolute top-row error, 15 tied and six went
  from zero to one pixel. Four losses were W8 (0°, 112.5°, 135°, 157.5°),
  one bare W2 (22.5°) and one B3 (157.5°), all at their coarsest step.
  The candidate was always within one pixel of full detail.
* Outline error increased in 36 views and fell in 43. W3 at 112.5° rose
  most, from 1.15625 to 1.5 px. Cover decreased in 46 views and rose in
  33. W2 at 3.2 m and 0° fell most, from 105% to 97.06% of full. The
  lowest candidate cover, bare W2 at 135°, was unchanged at 86.74%.
* In both inspected sheets the changes are visible in a few crown-edge
  pixels. At 135° W2's 3.2 m top leans right and W3 at 112.5° has a
  shorter central spike. W11's right-hand extension remains visible at
  67.5° in both coarse versions. Bare W2 remains sparse relative to full.
  The host inspected both sheets and accepted the edge differences for
  more consistent height. Outline error still depends on the view.

Base `6cccb428c2fa26cd5df31455c3e789f22882b640` and candidate
`315ca27d60bf80943792c27eaf7e1d25cbfdf25b` supplied the Wasm modules.
The harness ran at `134ffac1d263842ef99148aeec9b8281921120e5`, which
adds only evidence and the spec link. Local module SHA-256 values follow.

```
73ce776ed110440ea745f6d3f5e639e17573548fccba0132afc7dfe6eb11954d  base.wasm
6aadecbc0d9aa87977e70c74a88f61b36684d792c95d4cb2a8be6e23deadfd2e  head.wasm
18e847711950c8f85709d20f5cbe542dd2440127b8ae7dcd5cbd1a7799cf2407  bare-base.wasm
025edafc5107d19c1c31ed172fcc956f3c95a5a920dd856f8399f93297121ffb  bare-head.wasm
```

## Drawing gate and outcome QA

On 31 Dec 2026, both guards and independent Opus 5.6 outcome QA passed
on `f0be89fdaaf13a86b21fdce94d513e3bd3e51404`. The host reported the
QA verdict. Each guard passed three active checks and ignored one helper.

On that clean commit, `python3 scripts/gate.py --full` ran all 14 parts
fresh. All 775 tests passed (762 renderer, three tuning pictures and ten
isolated timing tests), along with 15 graphics card checks. The parts
summed to 875 seconds and used 813 of the 1,020 processor seconds allowed.
Including compilation, the command took 657.415 seconds elapsed and
1,547.940 CPU seconds. It ran on the RTX 3080 with 6,801 MiB free at launch,
the normal 4 GiB shader cache and CPUs 0–5, 8 and 9 at nice +10.

GitHub Tests and fresh outcome QA on the final head remain pending.
