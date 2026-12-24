---
id: the-tree-check-knows-an-engine-gap-and-writes-its-spec
title: The tree check knows an engine gap and writes its spec
---

## Goal

Whoever makes a tree in this repository can run one quality check on it. It says whether the tree is good enough, and for each severe fault whether parameters can mend it, the engine must change, or nobody knows yet. An engine change becomes a spec in the same step.

This is the repository half of `the-tree-check-says-when-the-engine-must-change-and-files-it` (its R1 as far as the repository goes, and R2 to R4). The MCP half stays there.

## Acceptance Criteria

- **R1 One check.** `scripts/tree-check/` holds the one rubric, the rule over the judges' answers, the comparison with sources, and the filing. It measures with `species_metrics`, the module `tune` and `species_measure` already share. The skill `report-engine-gap` is gone and nothing points to it.
- **R2 Three answers, and defects apart.** A severe fault is repairable, needs an engine change, or is not known yet. A parameter that should act and changes nothing is a defect, never an engine gap.
- **R3 Proof.** `gap.py` answers "engine change" only when each named parameter was grown at both ends and between, a picture exists, the missing cause is stated, a continuous parameter asleep at 0 is proposed and the three botanical questions are answered. It names whatever is missing.
- **R4 A spec.** The nearest open, parked and finished specs must be answered by name first. A known gap gets one dated line in its spec, a new one becomes one spec with its evidence, and the next species with the same gap joins it. Nothing is written on `master`.
- **R5 Several stems.** The trunk thickness of a plant that may stand on several stems is marked as not proven and refuses nothing, until `species_measure` counts such stems (R8 of `a-grown-tree-s-leaves-sit-the-way-its-species-says`).
- **R6 Tried.** One real defect and one real gap run through it, and tests hold the rules without a model, a tree or the network.

## Boundaries

- The MCP tool, GitHub issues, imaginary trees and `draft_engine_gap_issue` are not touched.
- No verdict on any species is part of this change.
- No generator or renderer change. `tune` adds one value to `metrics.json`.

## Decision Context

- 23 Dec 2026, parent: land the repository half first; remove the copied skill, "as the owner agreed"; leave the stem count and the leaf rows to their own spec.
- `geometry`, a digest of the vertices where they stand, was added to `tune` because no metric can tell a row that acts weakly from one that does not act. Leaf direction moves none of today's metrics.
- A row of colour or shading leaves the shape as it is, so the report must say what the pictures showed. Tries measured by two builds of the generator are not compared.
- A number in doubt goes to the judge, who reads it in the sheet, and not straight to the owner.
- Two values between the ends are tried because a row can act only as a switch: `/canopy/cauline` changes the tree at 0 and is the same at 0.25, 0.75 and 1.
- Code checks that a proof is complete, not that it is right. Whether the parameters listed are all that could do it stays a judgment, and the spec it writes is read before it is published.
- How many minor faults refuse a tree is a proposal until the owner has judged the pilot species. `rubric.md` says so at its top.
- The first pass over the library, with its measurements of the judges, is on the branch `evidence/tree-check-first-pass`.

## Open Questions

None.
