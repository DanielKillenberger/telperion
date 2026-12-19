# Broadleaf spray routing

The 10 × 7 mm regression on 9a8fd210c failed at the fine index count (`left: 348`, `right: 480`). The same test on the fix passes with five blade copies, zero tile share at full opposite placement and grouped field area/reach. The first nominal-width experiment changed the core Rosemary mesh and failed two coverage checks. Its 26 × 6.6 mm blade rolls through −0.74, so measuring across its widest projected section gives an aspect near 5.50 instead of 3.94. The shared decision uses that projected width for rolled blades.

The focused core run passed 58 tests covering the regression, pinna, decussate, spray LOD, scale sprays, tiling and opposite attachment. Neither pinna width needed an assertion change. Both generation and render size guards passed, as did the no-default-features core check. The CI profile built headless and tune.

## Byte comparison

Built full meshes with seed 101 and compared serialized field bytes with `cmp` against 9a8fd210c4352a110973f1a6b0703935ffc3604b. Used the traversal from `tests/retire_bit_identity.rs` with little-endian output in place of hashing and included active fruit development bytes. All comparisons matched.

| Fixture | Age | Bytes |
| --- | ---: | ---: |
| Norway spruce | 40 | 33,842,569 |
| Scots pine | 76 | 29,412,945 |
| Spruce with flat 11 × 4.5 mm scales, appression 0.85, flattening 0.95 | 10 | 1,302,076 |
| Core Rosemary overlay | 7 | 3,238,456 |
| Core Rosemary with unrolled 28 × 2.5 mm blades | 7 | 3,105,568 |
| Render stool Rosemary overlay | 12 | 7,436,071 |

Local handoff only. Combined managed review and hosted checks follow preset integration.
