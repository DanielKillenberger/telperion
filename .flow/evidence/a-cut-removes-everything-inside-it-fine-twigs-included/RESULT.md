# Result: a cut removes everything inside it

Measured 22 and 23 Dec 2026 against base `7050f9883`.

The film's cut shot, Sargent cherry at age 26 with everything above 3.0 m removed: the tallest drawn wood was 4.54 m and is now 3.00 m. Five years on it is 6.05 m before and 6.00 m after, by ordinary growth. `cut-cherry-before.jpg` and `cut-cherry-after.jpg` show the same cut from the same camera on the base and on this branch.

| Criterion | Result |
|---|---|
| R1 | `cut_twig_tests` failed 17 of its 18 cuts on the base, with wood up to 1.02 m inside. |
| R2 | All 18 cuts pass (four planes, a sphere and a box, on cherry, oak and spruce). No wood reaches past its own radius; tolerance 1 mm. |
| R2, distant views | Twigs drawn as straight chords end at the cut as well: 15 cuts, none past its own radius. The first version left one 7 cm inside. |
| R7 | A cut twig ends in a flat face and carries no bud. Untouched limbs' twigs agree to the byte; those left on a thinned limb within 1e-6 m and 4.2e-9 in relative thickness. |
| R4 | Over ten years no stub grows past its recorded length. New shoots are ordinary growth. |
| R5 | Studio: Yoshino at 40 years, plane 6.5 m, flat crown and no page error. C interface: wood 0.05 m over the plane, the slant of the trunk's cut face, against 1.20 m on the base. |
| R6 | `artifact_digest` is equal for all 12 presets, once the new `cut: false` fields are taken out of its debug text. Processor time ratio, median of 12 interleaved runs: oak 0.975, spruce 1.005, cherry 1.002, telperion 0.985. |

## Passes and time

A cut takes 3 to 13 passes. The largest tree tested is the spruce at 60 years, 43,313 segments.

| Tree | Passes | Whole cut |
|---|---|---|
| Spruce 60 y, planes at .3 / .6 / .8 | 13 / 13 / 11 | 255 / 241 / 160 ms |
| Oak 80 y, same planes | 3 / 11 / 11 | 4 / 136 / 257 ms |
| Cherry 26 y, same planes | 4 / 10 / 7 | 1 / 32 / 58 ms |

Drawing that spruce once takes about 640 ms, the oak about 240 ms. A cut of limbs alone took 37 to 61 ms on the spruce. In the Studio the preview took 818 ms from click to result at 40 years.

## The twig's key over ten years

A twig's key names the same twig ten years later. The stubs' median turn is at most 5.5 degrees and the largest 15.2 (cherry), 6.6 (oak) and 5.5 (spruce); uncut twigs turn by up to 25 to 28. Stubs still drawn after ten years: cherry 19 of 33, oak 20 of 36, spruce 3 of 3.

## Leaf carbon against leaves drawn

The share of leaf carbon that is drawn, relative to the uncut tree:

| Cut | Year 0 | Year 10 |
|---|---|---|
| Cherry, plane at .6 | 0.941 | 0.998 |
| Cherry, plane at .8 | 0.992 | 1.000 |
| Oak | 1.000 | 1.000 |

The spruce's needles are not drawn by leaf area even when uncut, so the ratio says nothing there. Its figures do not change with the twig record.

## A stripped limb

Every limb found with no foliage left was itself a severed stub. After ten years at the .8 plane, 1 of 15 lives on the cherry and 2 of 11 on the oak, each through a sprout. Limbs that only lost some twigs: about 25% wake a sprout in the first year, and 84 to 100% are alive after ten.

## Checks on the final code

- `scripts/gate.py --full` at `c74d87b99`: 1,532 of 1,537 Rust tests pass. The package check, the core without geometry and the 783 TypeScript tests pass.
- The five failures are render pixel tests: `bark_resolution`, `lobe_shade`, `petal_white`, `prefix_lod` and `thinning`. They fail on the base `7050f9883` on the same card with the same figures, they draw uncut trees, and CI skips them. They are left alone.
- The C++ harness, `site:build` and `studio:export:verify` pass.
- The Studio check was repeated after the review: preview 818 ms, flat crown, no page error.

## With pushing and the new bark (master `77d366704`)

- `what_a_cut_leaves_bends_and_stays_on` cuts the cherry, the oak and the spruce at 0.6 of their height, pushes up to 24 cut boughs and 24 cut twigs on each, and then blows a strong wind. The median turn is 5 to 11 degrees. No joint opens by 1 mm, and no foot stands outside the wood that bears it.
- Studio, Yoshino at 26 years cut above 3.0 m, then a cut bough pushed: `cut-bough-pushed.jpg` shows it at rest, under the brush and six seconds after. No page error.
- Local tests on `5a1ee4142`: all 982 tests outside the render crate pass, `eval_diff_and_sweep_draw_what_they_are_asked_for` only on a second run, since the first ran out of time on a cold shader cache. Of the render crate's 583 tests, 579 pass. `lobe_shade`, `petal_white`, `prefix_lod` and `thinning` fail with the figures the bark spec recorded before this merge. The 790 TypeScript tests, the package check and the core without geometry pass.
- Flower stalks (#322) merged after that without a conflict. The guards, the pins, the cut, wind and bloom tests, the C++ harness and the Studio export were run again on the result.
- A cut writes a new run flag in the mesh wire and a new end in the packed one, so TMW1 is now version 12 and TPK1 version 10.

## Limits

- The processor time ratios of R6 and the two cherry pictures were taken before the review fixes.
- The Studio check ran in headless Chromium, because the session browser has no WebGPU adapter.
- The Unreal plugin was not run. The C interface it draws from was tested.
