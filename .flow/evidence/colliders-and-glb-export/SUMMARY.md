# colliders-and-glb-export: evidence

Measured 12 Dec 2026 on the branch, `--profile ci`, seed and age as each preset ships.

## Khronos glTF validator

`telperion-export <preset-id> <out.glb>` (skin and colliders on), then `gltf-validator` 2.0.0-dev.3.10 (npm `gltf-validator`, `validateBytes`) on each file.

| Preset | GLB bytes | Errors | Warnings | Infos |
|---|---:|---:|---:|---:|
| ordinary | 9,109,840 | 0 | 0 | 50 (cap) |
| oregon-white-oak | 10,849,616 | 0 | 0 | 50 (cap) |
| norway-spruce | 50,358,372 | 0 | 0 | 50 (cap) |
| european-beech | 26,403,372 | 0 | 0 | 50 (cap) |
| silver-birch | 18,222,276 | 0 | 0 | 50 (cap) |
| date-palm | 8,236,808 | 0 | 0 | 8 |
| telperion | 143,044,344 | 0 | 0 | 50 (cap) |
| laurelin | 137,876,444 | 0 | 0 | 50 (cap) |

Every info is one of two kinds: `UNSUPPORTED_EXTENSION` (the validator does not implement `EXT_mesh_gpu_instancing`) and `UNUSED_OBJECT` on the instancing accessors and the materials a tree does not use, which follow from the first.

## Scaffold counts at the default `Fit`

| Preset | Curve runs | Joints | Capsules | Trunk capsules |
|---|---:|---:|---:|---:|
| ordinary | 4,328 | 19 | 83 | 16 |
| oregon-white-oak | 5,049 | 28 | 156 | 23 |
| norway-spruce | 33,782 | 91 | 298 | 16 |
| european-beech | 12,978 | 58 | 245 | 21 |
| silver-birch | 7,740 | 31 | 149 | 17 |
| date-palm | 315 | 315 | 1,096 | 2 |
| telperion | 50,467 | 433 | 4,384 | 68 |
| laurelin | 47,813 | 430 | 4,307 | 68 |
