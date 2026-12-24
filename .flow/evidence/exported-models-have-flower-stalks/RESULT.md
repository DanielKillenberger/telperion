# Result: exported models have flower stalks

A GLB of a tree in bloom now holds each flower's stalk, forks included, its cup and the axis of its cluster. `before-after.jpg` shows two exported files loaded in three.js, with the stalks hidden and shown.

## R1, R2, R3: read back from the file

`crates/telperion-export/tests/stalks.rs` parses the GLB:

- Every foot stands on its cluster's seat, on another stalk or on the axis, within half a stalk's width. Checked on a forked cherry, one with hanging axes and 70 flowers a cluster, and a skinned one, where each cluster also stays under one joint.
- Studio's own vertex stage (`organ.wgsl`) runs on the same tree's flowers, compiled through naga to C++. The ends of each stalk and cup match to 5 µm and their widths to 2 µm: forked, hanging with shut flowers, bent by fruit, with rows from the supernatural group, and hanging down to the ground. There Studio flattens an axis against the ground; the file lays it on the ground whole, so it may stand up to about its own half width higher. No tree tried has a fully grown axis that long, so a unit test places one by hand.
- Stalk and cup have the colours of `/material/stalk*`, `/material/cup*` and `/material/stalkShare`.

The first version read the family's plain `/bloom` rows and lost Telperion's 1,895 axes and the length of its stalks. The counts of its picture showed it, and the case with those rows now fails on that mistake.

## R4: size in full bloom

Bytes before and after, default options:

| tree | flowers | skinned | without skin |
| --- | --- | --- | --- |
| Yoshino cherry | 131,335 | 33,037,064 to 43,394,712 | 26,041,712 to 36,377,236 |
| Telperion | 7,577 | 113.61 to 114.99 MB | 88,184,720 after |
| Laurelin | 13,302 | 111.02 to 113.11 MB | 86,466,732 after |

A flower costs about 80 bytes more. The cherry's triangles fall from 91.9 to 89.5 million, since the flower mesh no longer carries stalk triangles nobody draws. Growing and writing it takes 298 ms where it took 274, one run each. The estimate counts the stalks: 43,394,568 bytes for the skinned cherry.

## R5: trees without flowers

SHA-1 of 32 exports before and after: the 22 without flowers are identical (every preset that does not flower, a cherry without flowers and one in autumn; with skin and without). The other ten changed.

## Left as it was

- The export writes the plain `/material` rows, so Telperion and Laurelin have the leaf colours below their supernatural group: dark brown in the picture.
- An exported fruit scales petals and skin by the same number.
