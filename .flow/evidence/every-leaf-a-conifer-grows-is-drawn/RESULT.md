# Every leaf a conifer grows is drawn: result

## Correction, 28 Dec 2026

The shares below and in `BASE.md` rest on a miscounted leaf area. `AREA.md` has the corrected table. The Scots pine draws 73 / 79 / 87 % of its leaf at 12 / 30 / 60 years, not 33 / 36 / 40. The other losses stand: weeping willow 52 / 67 / 70, dawn redwood 8 / 10 / 15, Japanese larch 13 / 17 / 22. Of 179 library species, 100 are under 98 %.

## Before any change (R1)

28 Dec 2026, on a681a9888. `BASE.md` has every species. The share is the leaf area drawn over the leaf area the grower counted, one side of each leaf, at full leaf whatever the day. The tool is `cargo run --profile ci -p telperion-core --example leaf_drawn`; 144 shipped trees take 5 s on 4 cores and 570 library trees 18 s on 8.

- Shipped species: seeds 1 to 4. Library species: their own seed, once.
- The library species are the 190 families of 23 Dec (`species/two-hundred`, d46426b44). Four rows retired since (`crownClearFrac`, `crownClearStrength`, `limbLift`, `divergence`) and all bark rows are taken out, and rows added since stand at the baseline's value. So their form may differ a little from the tree seen in December.

The last column of the tables splits the loss by the step of the packer that causes it. The steps multiply, and each is given at its worst age, so they do not add up to the share.

| Word | What the packer does |
|---|---|
| no twig | A needle shoot gets one place per shoot length of twig. Shoots past that are dropped (`allocate_conifer_spans`). |
| twig too short | A shoot whose twig is too short for it is dropped. |
| shrunk | A shoot is made smaller to fit a short twig, or to make room for its neighbours, and nothing makes up the area (`fitted_scale`, `sc.min(cap)`). |
| short twigs | A species with short twigs has fewer leaves (host, 23 Dec 2026). |
| tip tuft | `apicalTuft` makes leaves at free tips smaller (kept on purpose, host, 23 Dec 2026). |
| bare twigs | `cauline` below 1 leaves that share of the twigs bare. |
| bare foot | `basalShedding` bares the foot of the plant. |
