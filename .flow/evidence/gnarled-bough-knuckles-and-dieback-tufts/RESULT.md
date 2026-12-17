# Gnarled boughs and dieback tufts

At the chosen coefficients the 12 primary specimens show 41 clusters of fine laterals versus 20 before. The effect is clearest on the baobabs. The swollen appearance comes mainly from local branching demand and the existing storage response. The added annual storage term alone contributes less than 1% of local allocation. Some arms remain slim relative to the reference photograph.

## Paired proof

The 87cd93c21 control worktree received only the test drivers. Each sheet reads across in before/after pairs, first whole and then bare on form sheets, first bend and then fan on detail sheets. Rows are seeds 1, 7, 13 and 42. The cameras use identical rules rather than fixed world transforms. The view follows the strongest outward bend or the greatest concentration of fine daughter sockets on an outward bough. A pair can show different branches. The seed 13 single olive base bend view catches a nearby foreground branch.

| Specimen | Views | Live shoots | Turns | Clusters | Growth ms | Through mesh::drawn ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| African, 29 years | [Form](african-form.jpg) · [Detail](african-detail.jpg) | 15,639 → 14,511 | 0 → 11 | 0 → 6 | 120 → 134 | 708 → 756 |
| Madagascar, 100 years | [Form](madagascar-form.jpg) · [Detail](madagascar-detail.jpg) | 9,661 → 8,371 | 0 → 29 | 11 → 15 | 1,775 → 2,355 | 11,101 → 9,389 |
| Olive, 45 years, single | [Form](single-form.jpg) · [Detail](single-detail.jpg) | 20,425 → 18,438 | 2 → 1 | 9 → 20 | 685 → 980 | 1,786 → 2,090 |
| Olive, 45 years, basitony 0.70 | [Form](olive-form.jpg) · [Detail](olive-detail.jpg) | 30,653 → 26,444 | 5 → 9 | 12 → 23 | 1,301 → 1,660 | 6,405 → 7,938 |

These are four-seed totals from a single paired run under the two-thread queue on a shared desk. Growth covers session creation to the requested age. The separate drawn time includes generation through renderer-ready geometry. The three primary rows together grew in 3,469 ms versus 2,580 ms (+34%). End-to-end drawing preparation took 12,235 ms versus 13,595 ms (−10%). Timings vary under concurrent work and do not establish a speed improvement. Shoot counts sum the surviving cohorts and exclude shed growth.

A turn is a same-order change of heading exceeding 0.5 rad with an incoming non-stem radius of at least 15 mm. A cluster is one such calibre of non-stem bearer supporting at least two higher-order daughters below a quarter of its radius. The largest simultaneous fans counted 5 such daughters on African 42 and 19 on Madagascar 7. Three African and seven Madagascar clusters sit on a sharply turned continuation. The mean radius relative to structural wood alone immediately before a turn ranged from 1.10 to 1.35 across African seeds and 1.79 to 1.88 across Madagascar seeds. The olive showed stronger clustering with less distinct turns. Its single-bole examples had no clusters meeting both thresholds together.

No scaffold folds or proximal exit reversals in the 12 primary specimens and seven walk steps under the existing 8 cm scaffold rule with relief. The multi-stem control retains two low trunk folds at 0.173 and 0.188 m above ground on seed 1, also present on master. Seed 13's pre-existing fold and exit reversal disappeared. Seeds 7 and 42 stayed clear. The low stool overlap remains an open surface follow-up.

The seed 42 [form walk](walk-form.jpg) and [detail walk](walk-detail.jpg) use the 12-year African control with storage 0, 0.25, 1, 2.5, 6, 9 and 12. The local response was also checked at 121 steps. Crown reach contracts under the cost of storage and individual buds vary between steps. The young walk illustrates onset, while the mature specimens show the tufts. All four dormant views matched byte for byte, with whole PNG SHA-256 7260ac386e1f99f78de0efc1608cf9cb08340de8a3b932dc4e6a2ef572188aac.

## Reproduction

Use profile ci and run the ignored core tests bough_measurements and bough_dormant_sha under parenchyma_tests::boughs. The latter streams the complete native mesh::build Debug representation through sha256sum. All 12 shipped outputs matched the base. The historical space_hash example is absent. Run the ignored render test knuckles::bough_gallery in umbellate_crown_release_gallery with BOUGH_DIR pointing at raw/before or raw/after. The local raw/PNG-PATHS.txt indexes 184 RTX 3080 PNGs, all verified at 1024×1024.

## Earlier trials

The first trial used the initial coefficients. It produced 93 turns above 0.5 rad on the four Madagascar specimens where the incoming non-stem segment had radius at least 15 mm (base zero). Only one node had two or more laterals below a quarter of parent radius (base 11). It also failed high-focus relief at seed 42, the caudex radius test at seed 7 and the Madagascar swelling test at seed 1. The solver cannot withdraw stored tissue committed in a previous year.

The second trial raised the age ramp to 0.14–0.34, decreased terminal and lateral shortening to 0.25 and 0.35, raised lateral release to 18 and reduced the deposit blend to 0.015 of D. The four-seed umbellate and both African relief tests passed. The caudex still showed a radius reversal (0.036779 to 0.036811 m at seed 7, focus 0), and Madagascar seed 7 had one relief fold. The two olive seed 1 folds occur on run 0, at heights 0.173 and 0.188 m. Neither trial is accepted.
