---
id: a-side-branch-is-held-back-for-life
title: A side branch is held back for life
after: [the-wood-round-a-tree-has-a-height]
---

## Goal

Our crowns are thin because side shoots are too few and too long (`THIN-CROWN.md` in `.flow/evidence/a-beech-s-limbs-are-measured-against-scanned-beeches/`). How many there are is a parameter. How long they are is not: a side shoot is born half as long as its leader could make it and from its second year on grows as far as the leader does. In a tree the shoots above hold a side branch back as long as they stand. That hold becomes one parameter. No shipped tree changes. The host ordered it on 30 Dec 2026, should existing rows not bring a forest beech of 30 m to .70 m² of leaf in a cubic metre of crown. They did not (Decision Context).

## Acceptance Criteria

- **R1:** `/traits/form/sideAxisReach` is how far a side axis can grow each year after its first, as a share of what it could were nothing above it: .05 to 1, default 1, wire 536.
- **R2:** Every shipped tree is byte-equal to master's at the default: wood, leaves and flowers.
- **R3:** The trunk's own yearly growth is not touched. A branch that becomes a trunk is let go by as much as it has become one.
- **R4:** A lower value draws the crown in and leaves the tree no lower, over many seeds, in a species with one leader and in ones without.
- **R5:** A tree saved before it opens with 1. `[inferred]`
- **R6:** The forest beech is climbed again with it and judged on seeds it was never fitted on, and the drawn tree is judged in leaf, in the forest and alone, at 40 and at 100 years. What it does not reach is said plainly (`CLOSED-CROWN.md`).

## Boundaries

- No preset and no start takes another value. The owner sees the beech first.
- The birth year keeps its constant half. The round roof of an old beech is a separate question.
- No Studio slider yet: it comes with the first species that uses the row.

## Decision Context

- **Rows alone fall short.** With `branchReadiness`, `apicalControl`, `paStepBranch` and five more rows free, the best forest beech has .70 in a cubic metre at 26 m, or .55 at 30 m. On seeds never fitted on.
- **Later years, not the birth year.** The host asked for the ratio with .5 as today's value, which is the birth year's constant. With that ratio free or held the grown tree is the same. The later years make the crown, so the row acts there, and today is 1.
- **What it is.** Apical control: the shoots above hold a side branch's growth back (Wilson 2000, [abstract](https://pubmed.ncbi.nlm.nih.gov/10811784/)). In a strict sense of branching towards the tip, the parent axis stays longer than its side axes ([Barthélémy and Caraglio 2007](https://pmc.ncbi.nlm.nih.gov/articles/PMC2802949/)). No measured ratio for beech was found, so a value is fitted, never sourced.
- **Why it is not `apicalControl` under another name.** `apicalControl` weakens every axis as it ages, the trunk too: how far it grows, how many side buds it opens, what the way up costs. `sideAxisReach` takes length from side axes only. It has no factor of its own on their buds or their weight in the carbon sharing; both follow only as far as a shorter shoot has fewer buds and costs less. The trunk is left alone. Measured on the forest beech at 100 years, six seeds: with the row at 1, `apicalControl` from .05 to .95 gives 17 to 25 m and .80 falling to .50 in a cubic metre, never more than 25 m. With `apicalControl` at .05, the row from 1 down to .2 gives 17 to 33 m, with .73 or more all the way. At the same 24 m the row's tree has .84 and the other's .50. So each reaches trees the other cannot: tall and dense only the row, tall and open only `apicalControl`.
- **The carbon weight is left alone.** Also halving a held axis' weight in the sharing gave a tree of 36 m with half the leaf.
