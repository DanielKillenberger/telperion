# R4 coverage, 31 Dec 2026

Run `python3 check_coverage.py` here to test the repeated-piece case and recompute the six means and all seven outliers. Add `/tmp/leader/e2-today.txt /tmp/leader/e4-new.txt` on the survey machine to check the paired fixture against both original logs, row for row.

`coverage.txt` keeps only species, seed, step, body type, one-based occurrence within that key and the two covered lengths in metres. Each ZZK record represents a stump or individual stem body with more than 64 capsules before Unreal selection. The survey split off stems at 1 kg and excluded the loose group. It measured summed capsule axis lengths to the millimetre. The first cut was at step/26 of tree height. The second pass adds 100 to the step and is outside R4.

The logs have the same ordered keys and multiplicities for all 615 first-pass records. The survey emits stems in mesh order and logs no separate stem ID. Matching by occurrence assumes that order holds across the collider edit. Group means need no such assumption. The old unique-key filter discarded 40 pieces from 18 cuts, leaving 575 bodies and missing every outlier. The 19 ZZH totals independently sum to 160,177 and 160,281 colliders across 437 cuts.

Original log SHA-256 values, in command order

- `5eb80b931d5189eea420c9c498bb1efddb30f1e6112aa67e9bf95963f33f0a49`
- `6d61e6d0451756c304406a5e399be0d95590ac73142672be508373987f81395c`

## Drawing gate history and attribution, 31 Dec 2026

| Head | Measurement | Processor seconds (limit 1,020) | Outcome |
|---|---|---:|---|
| a202f6d8f | Initial run | 816 for 12 parts | Failed. Concurrent device requests lost the device and crashed inside NVIDIA's driver in part 8. Glide ran out of GPU memory in part 10. |
| a202f6d8f | After freeing browser GPU memory | 992 | Passed. The normal gate kept the 12 successful parts and measured 8 and 10 again with 7,266 MiB free at start. |
| b557ad14b | New keys after master integration | 1,122 | Failed the budget despite 775 passing tests. |
| b557ad14b | Host-authorized full measurement | 1,027 | Failed the budget despite 775 passing tests. Three low-priority Python jobs shared the CPU. |

The two heads have the same crates, Cargo inputs, gate and nextest configuration. Changes to the CI workflow and key script invalidated both drawing keys. The gate runs the render library, render integration tests and tune pictures. Their Cargo dependencies include core but exclude FFI. The new collider function's only identified production caller is in FFI. No call path from these tests to that function was found. This does not isolate the cause of the overrun.

In the full run the 27 far-cover cases accounted for 557.487 of 1,101.357 summed test seconds. These elapsed times overlap and cannot be assigned as CPU costs. The gate measures processor time for each entire partition. The host assigned duplicate setup and pixel reductions to `the-drawing-tests-grow-each-bare-birch-once`. No saving is assumed here.

Master at 7bde29abd includes #623's growth changes. That makes the earlier gate results historical. The 615-body fixture is a replay of the original logs. The 153 growth comparisons in #623 cover a different sample. Neither establishes new cut timings or a repeat of the original before-side survey.
