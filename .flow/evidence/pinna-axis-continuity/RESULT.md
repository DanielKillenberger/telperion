# Pinna axis continuity

Independent visual review of `7c974eadd` vetoed the original fern study and the absence of a dormant palmate comparison. The original palmate comparison changed the continuation from omitted to one.

## Reproduction

Checked each native 1024² image for any entirely background-coloured row between its first and last occupied row. Compared all 1,024 8-bit RGB pixels on each row to its leftmost pixel, with no colour tolerance. The spare margins make this pixel a background sample. Preserved originals under `../bipinnate-secondary-rachises/raw/veto-v1/`. The scan found the following counts of blank rows.

| Frame | Blank rows |
|---|---:|
| 15, seeds 1 / 7 | 77 / 77 |
| 15z, seeds 1 / 7 | 33 / 33 |
| mirrored 0° / 115° / 245° | 34 / 63 / 62 |
| toothed 0 / .5 / 1 | 2 / 4 / 81 |
| 15z half | 2 |
| Original 15 and 15z before, both seeds | 0 |

The top of 15 loses rows 68–80, 95–107, 122–134, 149–160, 176–187 and 202–206. The basal stalk loses rows 903–911. In the dormant high-fullness control an additional check found both rows 886–887 to be entirely #ABB1B9.

The standalone test on the unchanged geometry failed with `fern width=0.032, d=0.001, t=0, half-width=-0`. It intersects triangle edges at 513 cross-sections per study and share, without counting the reach of the pinnules.

## R1 · Active coverage on 17 Dec 2026

Continued the connector through the rosette blade with transverse radius `d × peg_radius × (1 − t/2)` plus the residual lamina scaled by `1 − d`. Two corners and two triangles at each end close the pointed fans on the shared element. The disjoint distant strip follows the new projected area. Carried blades keep their original path.

The regression in `a497de6e7` now passes on 15, 15z and the toothed study from base to tip at .001, .5 and 1. It also checks mesh validity at the smallest positive normal f64 share, where coincident f32 corners are omitted. All seven pinna tests, rustfmt and both guards passed under `telperion-heavy 8 --threads 2`. Each guard ran two tests with one ignored helper. The host requested targeted verification for this delta. The original [local gate findings](../bipinnate-secondary-rachises/RESULT.md) still apply.

Repeated the exact row scan on the new RTX 3080 stills (1024², 4 samples per pixel). Result **`0 disconnected of 10`**. Both seeds for 15 and 15z, the three mirrored angles, both active toothed studies and 15z at half continuation all have zero blank interior rows. The four 15 and 15z controls also have zero. Inspected the leaf and whole-tree pairs, the oblique views and [updated sheet](../bipinnate-secondary-rachises/RANKS.jpg). The terminal ranks now meet a visible stem and the basal stalk reaches the blade.

| Study | Active vertices | Leaf triangles before → after | Sites | Whole draws before → after |
|---|---:|---:|---:|---:|
| 15 | 508 | 64 → 340 | 7,424 | 15 → 13 |
| 15z | 340 | 64 → 228 | 7,424 | 17 → 15 |

The four added triangles cost no new draws or sites relative to the previous active revision. Rebuilt Wasm with the 32-bit unlimited value for `maxInstances` in the active probe input, since the native 64-bit value exceeds its input range. Confirmed finite positions and in-range indices at the same triangle counts as native, including 4,712 triangles for Poinciana. For seed 1, Poinciana, Albizia and Jacaranda active leaf and whole views match all six earlier active PNGs byte for byte. No new GPU timing claim.

## R2 · Dormant controls

Compared with `eaac34859` on the same GPU. Palmate uses the parameter omitted on the base and explicitly zero on the candidate, with the same leaf and whole cameras as the active study. Date palm uses the shipped preset unchanged. All six pairs passed both byte comparison and SHA-256. The dormant toothed control has exactly the same pre-existing gap on rows 886–887 on both revisions, retained by host approval to preserve zero-share output.

| Matched pair | SHA-256 of both PNGs |
|---|---|
| palmate-dormant-1-whole | `c4737bfef7b4a9c222825d360310df3205a2a9399d61060a1d1c6376a39b49b6` |
| palmate-dormant-1-leaf | `b1959b1fa99e3bd4908e46e703a309860feedb9bf1bb9506b0632eabbbfca9df` |
| palmate-dormant-7-whole | `bfd3ebee4e8b48e4113e754c874233c5a63e886775bb13f300734a742ed6e08d` |
| palmate-dormant-7-leaf | `b1959b1fa99e3bd4908e46e703a309860feedb9bf1bb9506b0632eabbbfca9df` |
| date-palm-dormant-1-whole | `a23be4d0876927d946d60babc0309d442f7040afbd2d0b292be4310a5afd15ac` |
| toothed | `091287f4015554dcb6d294dc70fb96d20b85afd1f698e1e3374ac74de192dfd3` |

Rebuilt and matched all 11 native and all 11 Wasm shipped preset digests to the base lists in the [original report](../bipinnate-secondary-rachises/RESULT.md). Wasm matched both omitted and explicit zero. The additive catalogue metadata remains separate.

## Refreshed full-resolution evidence

Retained 40 PNGs in `.flow/evidence/bipinnate-secondary-rachises/raw/` for the host's independent review.

- `{15,15z}-{1,7}-{leaf,whole}-{before,after}.png`
- `mirrored-{0,115,245}.png`, `toothed-{base,0,0.5,1}.png`, `15z-half.png`
- `palmate-dormant-{1,7}-{leaf,whole}-{before,after}.png`, `date-palm-dormant-1-whole-{before,after}.png`
- `delta-{poinciana,albizia,jacaranda}-{leaf,whole}.png`
