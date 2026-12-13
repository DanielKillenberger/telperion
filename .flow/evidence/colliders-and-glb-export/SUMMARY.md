# colliders-and-glb-export: evidence

Measured 13 Dec 2026 at 2f238adec (after review rounds 1 to 3), `--profile ci`, seed and age as each preset ships. First measured 12 Dec 2026 before review; round 1's R13 (every kept run keeps capsules), R14 (thirty-two-bit indices for vertex 65,535) and R15 (rachises left out) changed the sizes and capsule counts below; joints and trunk capsules did not change.

## Khronos glTF validator

`telperion-export <preset-id> <out.glb>` (skin and colliders on), then `gltf-validator` 2.0.0-dev.3.10 (npm `gltf-validator`, `validateBytes`, `maxIssues: 50`) on each file. Each export took at most 2 s.

| Preset | GLB bytes | Errors | Warnings | Infos |
|---|---:|---:|---:|---:|
| ordinary | 9,110,188 | 0 | 0 | 50 (cap) |
| oregon-white-oak | 10,852,100 | 0 | 0 | 50 (cap) |
| norway-spruce | 50,362,336 | 0 | 0 | 50 (cap) |
| european-beech | 26,407,652 | 0 | 0 | 50 (cap) |
| silver-birch | 19,696,588 | 0 | 0 | 50 (cap) |
| date-palm | 8,236,808 | 0 | 0 | 8 |
| telperion | 142,929,604 | 0 | 0 | 50 (cap) |
| laurelin | 137,524,132 | 0 | 0 | 50 (cap) |

Every info is one of two kinds: `UNSUPPORTED_EXTENSION` (the validator does not implement `EXT_mesh_gpu_instancing`) and `UNUSED_OBJECT` on the instancing accessors and the materials a tree does not use, which follow from the first.

## Scaffold counts at the default `Fit`

Joints are the skin's; capsules are the nodes carrying `extras.telperion.collider`; trunk capsules are those on the run of the widest capsule. Curve runs are from the first measurement (growth did not change).

| Preset | Curve runs | Joints | Capsules | Trunk capsules |
|---|---:|---:|---:|---:|
| ordinary | 4,328 | 19 | 84 | 16 |
| oregon-white-oak | 5,049 | 28 | 162 | 23 |
| norway-spruce | 33,782 | 91 | 308 | 16 |
| european-beech | 12,978 | 58 | 256 | 21 |
| silver-birch | 7,740 | 31 | 154 | 17 |
| date-palm | 315 | 315 | 1,096 | 2 |
| telperion | 50,467 | 433 | 4,411 | 68 |
| laurelin | 47,813 | 430 | 4,333 | 68 |
