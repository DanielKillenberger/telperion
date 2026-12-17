# Dormant outputs

These are the original aerial-root results through `ccfe91863`. The [subsequent rosette stem correction](../rosette-stem-foot/RESULT.md#dormancy) changes Date Palm on both sides of the comparison. The other ten shipped rows remain current.

RTX 3080, seed 1, preset age, paired against `eaac34859`. Each cell gives the SHA-256 common to both runs, compared before writing this table. The native column hashes the full output of `artifact_digest <preset> 1`. The image column hashes the 1024 × 1024 PNG from `headless --preset <preset> --seed 1 --no-figure`. Oak and beech grazing-view PNGs also matched. This compares generated results. Adding the three parameter definitions changes the catalogue and preset metadata.

| Preset | Native output, base = branch | Hero PNG, base = branch |
|---|---|---|
| oregon-white-oak | `6caa5673de3a333adb1cd858ae793bcec3d0e0b3501eb27b349951d1f8f86588` | `1ad3163396c91d6107f13ed3aa1136e836debb5b2b540773eab9c2a10a0d2f6c` |
| norway-spruce | `65f05585f2a96aa09d3e31b249c1f3577167087d8120f15bc6f67433d840982a` | `7238d107a331f11b18a41faf0464459d62226524a7405831ccb9c956682aa0ce` |
| scots-pine | `0800a95cff82d88e162fbf05d40fa126f2828976480807305c2f96aafc305662` | `91c08afa3c13fe86d721e1905dd4842368bc0b4707fee6a0d1f7873902aeda17` |
| japanese-maple | `7eb1f18759a717229faec8cd58e5aab9e8039b9df737d06cd96687b155efb82f` | `451691c945374b5cf1443485e292950ff2e072bd6d5f7797c49aea434927646d` |
| european-beech | `de99dd0f43a3d4d4841134ce2959a77d9ab57a892b8730eccdb7a76f73913e5e` | `4379fe621f10031938a8d0b2aee8536300c2244a92f541c2512c9b82025ee9f4` |
| silver-birch | `bccd991dea6a395c4688198eab1296bb35c3e2e9f1c6e551d0bb4020c591cb6f` | `2e0a3bf3e0143a7fca30e35a06b3b99ad1f5e883d4970f83c1e51480e613fc63` |
| weeping-willow | `02c94440e482654b5e06598cecbe1b0356a18d77a3a5676a1e7c08ae0b238e1e` | `395f94bd646b6e0d50dfa643a08d35e2708ffde12ce5093e58c3c9207fc3ed8c` |
| date-palm | `e5ac114f9d9c0568643b98c29396a742f34a7b3cb2d15c83bf7a7ef9665d66de` | `963a3bfaeb2e73d9b46990493ca0a7a584544fcab4bdd5b3c338aece6ba46035` |
| yoshino-cherry | `8cb2642f3d9b33dab6ebc1b34be9fe1e6ced9bacec563207e973210b0aef71e4` | `82d2d839037b167140058b7af4bd10ba61628298f6691d5edc951fc3cff227b0` |
| telperion | `3109c286152e9493983d2961ace65a547d6015825b4475d8874ad5ec69c1d71e` | `53a2615ed7eab028420ab9f902eb6ee4aff6bde3c68c3a3d9531b67a7dd87d8e` |
| laurelin | `8027c97e5d7530fbd6194bde13186427d7793912f3e6a4393d8d77da144b2992` | `e6841d9c4544037c9ec4feb52a8d04ec7a1588c29303c6ceab371fdd2bcf3d12` |


## Wasm and Forest

Both builds used their own generated catalogue and an independent build directory. At seed 1, default age, Wasm requested surface, structure and motion. The Wasm column hashes each chunk's raw position, normal, index and limb ID bytes in order. Forest hashes WebTreeWorker.growCoarse output at prefix 0.75 and 0.005 m minimum wood radius. These 11 pairs and the hidden Ordinary control all matched.

| Preset | Wasm surface, base = branch | Forest wire, base = branch |
|---|---|---|
| ordinary | `cd211fa9645f7d6cbcb87a81dd68af3a2fa967013e52a4a350f3d4f337dbaa66` | `e90343ebc7f3679d6ba14312fde2b62b6c8d8a9deb8eef2547877177f988ea26` |
| oregon-white-oak | `0a383a3c52d1e5ec203142995fad549192713f932bb6e51d3f0c7df9bf97fce3` | `ca14ba6cd344d7b0e400f1b6a2603310871debeac344afd30a8f4e4a510624d5` |
| norway-spruce | `1e080d7cfb8f4a0ea17e462b819fe88a6b6e06bafcd3c5ab338efd27e55f9e9c` | `bbd4d9c9d4c54c4b3f061021b0b308e72707ad3e4f77202718b8f502a77eed3d` |
| scots-pine | `f416aca9c45471d04e956333da36c573ca5e9968a63234da21606bc4570c6ba0` | `201cce5e7cdd4b6f3d327dd645dd0bc100a4044db2e6bdca7c0a24af536f16e6` |
| japanese-maple | `93c15c3aa6ff97ffee531b659e097e36b0cf5105aa42f71e7ba947cf212f4826` | `00c40751d54fd0c5bcba460082be0bbdedfb89885d4fc90c92c827b44f240e3e` |
| european-beech | `b4c319f72477c08d8b3d0e1922004bd2bfa19112c3785fd9ffd1f3835721f6de` | `916cd9eb239ed29f509b7ab7c65b3af1e3a69718e8477864feaec919ccbb2520` |
| silver-birch | `e6f18c31180550ff9db4416f6cf218d53c8a976cb197b3500899f752c4e1d013` | `cc8b0c58d355f3834d95f2b917a5aa792ad3c8970fc2d358fe68119ee57586d8` |
| weeping-willow | `928a09a301ff2171cd856ff2c19dc1ccbdb4ae260c3e0ac7b02287ba47ec038b` | `ec5d8fb583b41382941ec9e0c330462c68dc32cfc1425c9139e43f1bbc64cfba` |
| date-palm | `3aa062be5ffd36e2bc0e337524691fcb50f53172ed1addd60776366d6bf21857` | `4650945097003b601e7c2c3f83a32397a3929e5eb2d3f02ca30b3ffa4cff8c60` |
| yoshino-cherry | `8bbbfe18ffd60f5a8f3577cbf950612a0f814980343f2f0c9f43d13bf0c7b910` | `2b9b6ec0c9c2bb42f805800ae6b21dd5e8458bd8a3eb93b2c8a910fcbecc42c8` |
| telperion | `7f5043e966e1020acecbbcc6b26b6af387efa45d84465d483b572435cba1846c` | `0072d735f9cb97501deedf42e22eeba2825ca46c224ed558f5a2d60c210f7614` |
| laurelin | `e571719f7051fe5e36a887814c9fccc9854dffdc4403d363fd7b2349bb768304` | `d101c82cd6c55b384b2f5e43dc0844bbf25d032aa13bcf25498396cb25f30ab9` |
