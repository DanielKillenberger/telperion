# Species tuning harness: result

`tune` is built, its 25 tests pass, a patch takes under a tenth of a second
without pictures and two thirds of a second with its sheet, and seven
targets measured from the shipped silver birch were recovered from
`ordinary` in 4 iterations, then in a fifth after the generator changed
under the session. Machine: RTX 3080 (driver 620.85.02), Ryzen 9 5950X,
rustc 1.98.1, `ci` profile, 13 Dec 2026, on the branch with master's 0.3.0
merged in (generator digest `d169d563332c97ba`).

## R15 Timings

Measured from outside the process by [timings.py](timings.py): the baseline
preset at seeds 1, 2, 3, ten patches of each kind per age, each of a
different value.

| Age | Build per seed | Nodes | Metrics-only patch, median / worst | Default patch with sheet, median / worst |
|---|---|---|---|---|
| 12 | 2.0 to 2.3 ms | 503 | 0.007 s / 0.009 s | 0.477 s / 0.501 s |
| 25 | 9.1 to 9.6 ms | 2,349 | 0.023 s / 0.027 s | 0.531 s / 0.548 s |
| 40 | 27.5 to 35.7 ms | 6,970 | 0.070 s / 0.076 s | 0.633 s / 0.655 s |

Every tree builds in under 100 ms, so each row is inside R15's bars of 2 s
and 10 s. Also measured: a probe of the recovery session's HEAD at age 40
(the 322 rows open without a source, each stepped both ways at one seed)
takes 1.9 s over three runs; the three picture tests take 3.2 to 7.2 s
together. Before the merge, on the branch as cut at efa323d19 (digest
`43ba3a636bbc79f5`), the same script measured medians of 0.011, 0.031 and
0.099 s without pictures and 0.80, 0.81 and 0.98 s with the sheet.

## R16 Recovery exercise

Only `tune` ran the generator. A reference session measured the shipped
silver birch at its own age, 40, seeds 1, 2, 3. Each target is that
session's lowest to highest seed, widened to at least 2 % either side of the
mean ([recovery-brief.json](recovery-brief.json); its reference image was
the reference session's `whole.png`). The recovery session started from
`ordinary` at the same age and seeds.

| Iteration | Set | Distance | Targets inside |
|---|---|---|---|
| 0 | the base, `ordinary` | 21.69 | 0 of 7 |
| 1 | the birch's 16 stated `/traits/wood` rows, under `--source` naming `silver-birch.values` (fn-384 Rung 2B) | 21.69 | 2 (branch count, crown width) |
| 2 | `/element/length` 0.052, `/element/width` 0.037, scaled from a sweep of the length | 3.00 | 3 |
| 3 | `/element/length` 0.063, `/element/width` 0.0362, from sweeps of both at iteration 2 | 0.62 | 3 |
| 4 | `/traits/form/apicalControl` 0.62, `/traits/form/twigForkProb` 0.9, `/element/width` 0.0364 | 0 | 7 of 7 |

| 5 | `/element/width` 0.0376, from one sweep, after the generator changed | 0 | 7 of 7 |

Iteration 4 came from one probe of the form rows and three sweeps at
iteration 3: apical control at 0.62 brought height, girth and leaf area in
and cost 17 % of the branches, and the probe showed twig forking moves the
branch count and nothing else. The distances of iterations 0 to 4 are the
ones each step was chosen on, under the generator the branch was cut with.

Master's #188 (leaf sprays attached to woody shoots) was merged in after
iteration 4 and changed the generator. `probe` and `sweep` refused the stale
HEAD and `eval` measured every iteration again: the birch's own numbers
stayed inside the targets taken from it, and iteration 4 kept five of seven,
its leaf's median length and width just below their ranges (0.03871 and
0.03116 m, distance 0.39). One sweep of the width showed 0.0376 brings both
in, and iteration 5 met all seven. The table below is iteration 5 and
`ordinary` under the merged generator.

| Target | Range | `ordinary` | Recovered |
|---|---|---|---|
| `height_m` | 15.064 to 17.133 | 12.005 | 16.553 |
| `crown_width_m` | 13.312 to 15.267 | 10.779 | 13.437 |
| `dbh_m` | 0.40228 to 0.45207 | 0.31056 | 0.43114 |
| `leaf_area_m2` | 32.274 to 40.837 | 79.438 | 38.573 |
| `branch_count` | 7,565 to 9,340 | 4,622 | 7,609 |
| `foliage_length_m.median` | 0.038891 to 0.040478 | 0.074900 | 0.039000 |
| `foliage_width_m.median` | 0.031668 to 0.032961 | 0.052370 | 0.032210 |

The ledger is [recovery-ledger.jsonl](recovery-ledger.jsonl) and the final
sheet [recovery-sheet.jpg](recovery-sheet.jpg): the reference birch, the
recovered point, its parent, and the point at three seeds.

What the exercise does not show. The seven numbers are met; the picture is
not the birch. The recovered trees have brown bark, stiff twigs and an
excurrent habit where the birch has white bark and weeping twigs, because
bark, twig droop and habit were no target and no row for them was moved.
The physiology rows were copied from the shipped file under a citation, not
found by tuning: that is the guard working as designed, and it carried two
of the seven targets by itself.

## Checks run

- `cargo test --profile ci -p telperion-tune`: 25 passed (protocol 7,
  session 6, edges 2, explore 3, promote 4, pictures 3), the pictures drawn on the
  RTX 3080.
- `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` at 3ac223d99:
  green, 1,341 passed and 53 skipped, the test run 234 s against 1,560 s.
  Green again at 61a64edf5 and at 324fb5f15, where only `rust-tune`'s key
  had moved: its 25 tests in 15 s, the other suites on their receipts.
  After master was merged in (bbb9eff82) the 25 tests pass again; the
  `--full` gate on the final head is reported in the pull request.
- `npx vitest run scripts/ci-key.test.mjs scripts/gate.test.mjs`: 33 passed.
- A new preset promoted in place (`recovered-birch`, then removed): core
  compiled with the registration and a session started from the new preset.
  `cargo fmt --check` failed on the registry, which is why `promote`'s reply
  names the format command.
- `tune look birch-recovery`, opened in the Studio on `npm run dev` through
  the MergeFoundry browser: the Studio accepted the look ("look
  birch-recovery ... round 4 ... over ordinary"), which means its own
  overlay of the file equals the family core wrote. That browser has no
  WebGPU adapter, so the tree was not drawn there: inconclusive for the
  picture, which this change does not touch.

## Review

Three rounds by `gpt-6.3-astra` on Main Codex, another family than the
writer's. Round 1 put three reviewers on 3ac223d99, one lens each
(correctness, contracts, integration): 21 findings, 13 after the ones two
lenses shared are counted once, all fixed in 61a64edf5 with a test each.
The ones that changed what `tune` does: the physiology guard now also holds
in `sweep`, `probe` and `promote`; `promote` adds to the registry however
rustfmt left it; a preset id and its names are checked at `init`; a patch
takes its number exclusively. Round 2 held three open (the id `self`, null
brief fields, ledger lines written whole), fixed in 324fb5f15. Round 3:
`SHIP`, with this file's stale test count as its one nit. None declined.
