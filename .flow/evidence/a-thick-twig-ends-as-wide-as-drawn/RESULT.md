# Thick twig recovery, 31 Dec 2026

On fcbae18996cabfc5584185ddcc38ccb4a73693cb the resolved tree matches 44ea64a96 exactly and includes d9ff106a6. The reference is #615 at db5024cefcb0c7b8da69351668c5ee498af81c58. Its subsequent correction a202f6d8f changes only evidence and the collider spec.

## Uncut trees

The output of `cargo run --profile ci -p telperion-core --example artifact_digest -- <preset> <seed> 12` matched byte for byte by SHA-256 on the two revisions.

| Preset | Seed | SHA-256 |
|---|---|---|
| laurelin | 6 | 60258ab60026eedb0e618c72367761cf1366093536d959ba170ce8bb1b95e71d |
| telperion | 3 | 536aa6e1c402905b4eb94242962dee18e7bb42440cbe44e114126eeeac82a57d |

This samples two uncut trees. The historical report of nine other misses on shifted seeds is tracked in `a-cut-end-by-a-fork-is-as-wide-as-drawn`. No thresholds or seeds changed during recovery.

## Narrow checks on the recovered tree

- All 31 `mesh::cut::width_tests` passed in 202.95 seconds together under the ci profile with four test threads. This includes the named thick twig, second cut and face at an edge.
- Four targeted checks passed for an uncut node's encoding, a tree without a saw, an in-memory simulation of a previously saved stub and a cut tree grown again after two cuts. These exercise specific compatibility cases.
- The generation-limit guard passed all three active checks. Its inventory helper is ignored by design.

## Independent QA on the replacement branch, 31 Dec 2026

Opus 5.6 returned **PASS** on `fb1529b088a10cdb23e91012204ebbdc2682e3d9` against `fe387af76`. Astra 6.3 recovered #618. Daniel chose independent QA and skipped code review.

- **R1, R2 and R4 met.** All 31 `mesh::cut::width_tests` passed, including Laurelin seed 6 at 11 m, Telperion seed 3 at 13 m, the second cut and the face at an edge. The named width cases use stiff, light test wood (`moe_gpa = 40.0`, `rho_green = 100.0`). These are numeric geometry checks. The existing thresholds and seeds stand.
- **R3 sampled.** Both uncut artifact digests above matched again between the updated base and the QA commit at age 12.
- **R5 indirect.** The saved-stub case models the earlier state in memory. No older file was opened.
- The 31 width checks, four compatibility and uncut checks and the storage-reuse regression passed together (36 total). The generation-limit and render compile-size/shader guards each passed three active checks. Each has one intentionally ignored helper or measurement.

The cut timings are historical. This run establishes no new timing or rendered fidelity result. The nine shifted-seed misses were reported on 30 Dec and were not rechecked. The open follow-up records incomplete seed accounting. The verdict covers the named cases only.
