# Thick twig recovery, 31 Dec 2026

On fcbae18996cabfc5584185ddcc38ccb4a73693cb the resolved tree matches 44ea64a96 exactly and includes d9ff106a6. The reference is #615 at db5024cefcb0c7b8da69351668c5ee498af81c58. Its subsequent correction a202f6d8f changes only evidence and the collider spec.

## Uncut trees

The output of `cargo run --profile ci -p telperion-core --example artifact_digest -- <preset> <seed> 12` matched byte for byte by SHA-256 on the two revisions.

| Preset | Seed | SHA-256 |
|---|---|---|
| laurelin | 6 | 60258ab60026eedb0e618c72367761cf1366093536d959ba170ce8bb1b95e71d |
| telperion | 3 | 536aa6e1c402905b4eb94242962dee18e7bb42440cbe44e114126eeeac82a57d |

This samples two uncut trees. The nine other misses on shifted seeds remain tracked in `a-cut-end-by-a-fork-is-as-wide-as-drawn`. No thresholds or seeds changed during recovery.

## Narrow checks on the recovered tree

- All 31 `mesh::cut::width_tests` passed in 202.95 seconds together under the ci profile with four test threads. This includes the named thick twig, second cut and face at an edge.
- Four targeted checks passed for an uncut node's encoding, a tree without a saw, a previously saved stub and a cut tree grown again after two cuts. These exercise specific compatibility cases.
- The generation-limit guard passed all three active checks. Its inventory helper is ignored by design.
