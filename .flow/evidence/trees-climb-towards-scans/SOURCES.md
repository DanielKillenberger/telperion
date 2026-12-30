# The scans, their licences and the species they cover

Read at each source on 29 Dec 2026. No scan, mesh or point is in this repository.

## Taken

**Yazdi, H., Shu, Q., Rötzer, T., Petzold, F. & Ludwig, F. (2024). A multilayered urban tree dataset of point clouds, quantitative structure and graph models.** Scientific Data 11, 28, [doi:10.1038/s41597-023-02873-x](https://doi.org/10.1038/s41597-023-02873-x). Data: figshare collection [10.6084/m9.figshare.c.6788358](https://doi.org/10.6084/m9.figshare.c.6788358).

- Licence at figshare, on each article taken (23947230 clouds, 23943069 table, 23943078 readme): "CC0", linking to creativecommons.org/publicdomain/zero/1.0.
- Licence in the paper: "This article is licensed under a Creative Commons Attribution 4.0 International License, which permits use, sharing, adaptation, distribution and reproduction in any medium or format, as long as you give appropriate credit to the original author(s) and the source".
- Both allow commercial use. The authors are credited wherever figures or pictures of it are shown.

3,755 street trees in 40 street projects in Munich, scanned leafless from 9 to 16 January 2023 with a RIEGL VZ-400i that stopped and scanned from the road. Points here lie 11 to 40 mm apart, middle 17 to 21. The main table names the species of all but 98 trees. The authors "manually identified their species using Google Street View" and checked by field visits, so a hybrid or a close relative may carry the wrong name. No tree has an age.

A single tree is fetched by range request: the archive of trees lies uncompressed inside the 60 GB zip.

## Which of our 200 have scans

Trunk over 20 cm. "Free" means no other scanned tree within 10 m; a tree the authors did not scan may still stand nearer.

| Species | Munich, street, leafless | Free | Wytham Woods, forest, leafless |
|---|---|---|---|
| `small-leaved-lime` | 795 | 78 | |
| `london-plane` | 528 | 51 | |
| `black-locust` | 425 | 78 | |
| `lombardy-poplar` | 275 | 18 | |
| `horse-chestnut` | 239 | 53 | |
| `european-ash` | 76 | 4 | 39 |
| `european-hornbeam` | 29 | 3 | |
| `sycamore-maple` | 27 | 9 | 261 |
| `european-beech` | 12 | | 174 more, see the beech's own `SOURCES.md` |
| `silver-birch` | 12 | | |
| `tulip-tree` | 10 | | |
| `maidenhair-tree` | 4 | | |
| `english-oak` | 4, "Quercus species" | | 35 |
| `common-hazel` | | | 67, none over 20 cm |

Norway maple has 124 free trees in Munich and is not among the 200.

[Wytham Woods](https://zenodo.org/records/7307956) is CC BY 4.0 on its record. Only its species table was read; its trees stood in a closed forest and wait for later.

**Conifers.** No set was found that shows their limbs. They keep their needles, so a reader gets outline, height and trunk and cannot trace a limb. [PANGAEA 942856](https://doi.org/10.1594/PANGAEA.942856) has 205 Norway spruces, 191 Douglas firs, 158 Scots pines, 25 silver firs and 7 larches in forest, scanned in leaf, about 250 of all its 1,491 trees from the ground. Its repository says CC BY-SA 4.0; the paper says CC BY 4.0. Not downloaded; the host keeps the question of ShareAlike open.

## Looked at and not measured

[Russell Square](https://zenodo.org/records/5076045), CC BY 4.0, 74 trees. The record says "Tree species is predominantly London Plane" and names none by tree. Many crowns end in flat faces where the authors' boxes cut them, and points are 40 mm apart. [Malet Street](https://zenodo.org/records/5070663) has the same wording; not downloaded.

## Unclear or out of reach, not used

| Set | Why |
|---|---|
| [Milton Keynes](https://zenodo.org/records/8412120) | the record says CC BY 4.0, its text "Creative Commons Attribution NonCommercial License" |
| FOR-species20K, Zenodo 13255198 | GPL-3 on Zenodo, CC BY-NC on another copy (as told by the host, not read again) |
| [HuashuTrees](https://zenodo.org/records/19621699) | no licence on the record; the paper is CC BY-NC-ND 4.0. It has ginkgo and zelkova |
| [BioDiv-3DTrees](https://doi.org/10.25625/8PB1IF) | the DOI registry says CC BY 4.0; its own site turns automated clients away, so it was not read there |
