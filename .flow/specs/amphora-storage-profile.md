---
id: amphora-storage-profile
title: Amphora storage profile
after: [monotonic-parenchyma-taper, parenchyma-callus-continuity, umbellate-crown-release]
---

## Goal

Grow the broad lower bole and gradual constriction below the primary arms visible in the operator's ancient baobab photograph. Maintain the mechanical taper of every living fork.

## Acceptance Criteria

- **R1** Change annual storage allocation continuously with the two existing traits. Show a broad lower bole with a gradual pinch in the stocky African example (focus 0.50), and retain full primary boughs in Madagascar (focus 0.92), both at strength 12. Keep existing strength and focus walks, seed diversity, carbon, stress and bough retention checks intact.
- **R2** Verify zero proximal radius or swelling reversals and scaffold folds. Inspect collar grounding, shoulder transitions and callus knots. At zero storage compare SHA-256 of native TreeMesh, Wasm output and GPU output with base on all 12 shipped presets.
- **R3** Pair RTX 3080 1024×1024 whole, bare and shoulder views at seeds 1, 7, 13 and 42 for both examples against 74c34ff2e. Walk focus 0, .25, .5, .75, .95 and strength [inferred] 0, 2.5, 6, 8, 12 at seed 42. Keep raw/{before,after}, PNG-PATHS.txt, JPEG sheets and [RESULT](../evidence/amphora-storage-profile/RESULT.md).
- **R4** Run focused grow, surface, catalogue and identity tests, both guards, package build, artifact budgets, typecheck, npm tests and gate. Require no new local failures, SHIP and 14 green CI checks on an unmerged draft.

## Boundaries

Only grow/storage.rs and parenchyma tests plus render gallery tests and Flow records planned. No shader, fluting, solver, preset, wire or geometry edits.

## Decision Context

Host-approved annual allocation law (17 Dec 2026). For normalized path midpoint x and leaf flux share q as in Deposit::gain, let F be storageFocus and L = 0.075 + 0.68 F + 0.65 F⁶. Deposit per unit new structural wood is 0.9375 × storageParenchyma × secondary growth × q^0.25 / (1 + (x/L)^4). Keep existing zero guards. L is the relative hydraulic distance at half allocation. This phenomenological saturation curve holds allocation close to full near the source and reduces it progressively at longer transport distances. Its constants are model choices. No fixed fork height, post-growth shaping, extra trait or random draw. Each year's live shoots, paths and flow still drive allocation.

The top-down cap in mechanics.rs bounds both child section and storage ratio. A mid-bole maximum wider than the collar would violate the requested zero reversals. Measure the belly by lower-to-upper bole radius contrast with a smooth transition into the arms.

Retain wires 398 and 399 and ranges [0,12] and [0,1]. [Chapotin et al. 2006](https://holbrookgroup.oeb.harvard.edu/publications/biomechanical-perspective-role-large-stem-volume-and-high-water-content-baobab) measured 69–88% parenchyma in wood, equivalent to 2.23–7.33 per remainder. Whole tissue differs from annual allocation. Full-weight new tissue at 12 already reaches 92.3%, at 24 and 30 it would reach 96% and 96.8%. The prior cambial-storage-parenchyma experiment found no girth gain at 16 over 12 as crowns shrank. No evidence supports widening.

The host approved the monotonic interpretation, retention of both bounds, and the 0.9375 allocation factor after the unscaled response gave 3.562626 collar swelling in the existing strength walk. At unit activity the maximum annual storage ratio is (3.5² − 1) = 11.25. Measure lower and upper radii at the trunk rings nearest 20% and 55% of the trunk top height. These sampling positions affect only the gallery.

The host approved single-bole African controls (basitony 0) for the new gallery and relief test, matching the reference. Keep the prior 0.65 high-focus regression unchanged. The secondary-axis findings in RESULT.md remain open for the surface follow-up.

## Friction

A full-weight check before capture would have caught the excess collar swelling. The gallery now places the shoulder camera farther back and reuses its base transform for the candidate. The generation-limit inventory keys its endpoint check by tokens, so retain that check verbatim. These fixes require no new guard or workflow change.

## Digest

[inferred] Test the quartic distance response and five strength samples. Grow a broad lower trunk that narrows smoothly into the arms.

| Check | Scope |
| --- | --- |
| Form and soundness | Two examples, four seeds, both walks, zero folds or reversals |
| Compatibility | 12 dormant presets, three outputs, unchanged catalogue |
| Delivery | Grower and tests only, reviewed green draft, no merge |
| Host decision | Law, scale, bounds and paired framing approved |
