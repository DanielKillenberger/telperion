# R4 coverage, 31 Dec 2026

Run `python3 check_coverage.py` here to test the repeated-piece case and recompute the six means and all seven outliers. Add `/tmp/leader/e2-today.txt /tmp/leader/e4-new.txt` on the survey machine to check the paired fixture against both original logs, row for row.

`coverage.txt` keeps only species, seed, step, body type, one-based occurrence within that key and the two covered lengths in metres. Each ZZK record represents a stump or individual stem body with more than 64 capsules before Unreal selection. The survey split off stems at 1 kg and excluded the loose group. It measured summed capsule axis lengths to the millimetre. The first cut was at step/26 of tree height. The second pass adds 100 to the step and is outside R4.

The logs have the same ordered keys and multiplicities for all 615 first-pass records. The survey emits stems in mesh order and logs no separate stem ID. Matching by occurrence assumes that order holds across the collider edit. Group means need no such assumption. The old unique-key filter discarded 40 pieces from 18 cuts, leaving 575 bodies and missing every outlier. The 19 ZZH totals independently sum to 160,177 and 160,281 colliders across 437 cuts.

Original log SHA-256 values, in command order

- `5eb80b931d5189eea420c9c498bb1efddb30f1e6112aa67e9bf95963f33f0a49`
- `6d61e6d0451756c304406a5e399be0d95590ac73142672be508373987f81395c`
