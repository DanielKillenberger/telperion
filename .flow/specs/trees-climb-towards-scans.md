---
id: trees-climb-towards-scans
title: "Trees climb towards scans"
---

## Goal

A species' form is fitted to laser scans of real trees by a search that runs on its own. The beech showed that one reader can measure a scanned tree and a grown one alike (`a-beech-s-limbs-are-measured-against-scanned-beeches`); here its figures become the thing climbed, on London plane first and then on two species of another habit.

## Acceptance Criteria

- **R1** [host] A table says which of the 200 species have usable scans: how many trees, open-grown or forest, in leaf or bare, and the licence as its own page words it. Only sets whose licence is clear and allows commercial use are taken; the others are listed as unclear and not downloaded.
- **R2** [host] The scans are halved before the first look. The search sees one half; the result is reported on the other, beside how far real trees lie from each other, which is the finish line.
- **R3** [host] Trees of like size are compared. Where the scans carry no age they are matched by trunk and height, and that is said. The tree grows with the neighbours the scanned trees had.
- **R4** [host] The search moves form rows only. No `/traits/wood` row moves without a source, no engine row is added, no species gets a branch of its own.
- **R5** [host] Every seed is reported, never the best one, at seeds the search never used.
- **R6** [host] For each species: the gap before and after on unseen trees, what the climb changed, what no row could reach with the figure that shows it, and a picture page of scans beside ours before and after, at one scale and view. Somebody looks at every picture; a better number with a worse tree is a failure of the figures and is said.
- **R7** [host] The proposed rows are brought to the host. No shipped preset or start changes here.

## Boundaries

- The beech and the growth rules it lacks are another worker's. A wall another species hits is reported, not worked around.
- Bark and leaves are not in scans and stay judged against photographs.
- No scan, mesh or point enters the repository.

## Decision Context

- 29 Dec 2026, owner: "can we just start doing climbs against 3d scans of trees? seems to be easier to get higher quality?"
- 29 Dec 2026, found: the Munich street trees do carry species, in the dataset's main table. London plane is fitted to them and not to Russell Square, whose record names no species per tree and whose crowns were partly cut flat when the trees were separated.
- 29 Dec 2026, found: most Munich trees stand in rows with crowns that touch. Only trees with no other scanned tree within 10 m are taken for the plane and the lime, and they grow with `neighbourCloseness` 0.
- City trees are pruned for clearance, so the lowest limb and the crown's width in the lowest fifth are shown and never fitted.
- 29 Dec 2026, found: the search uses whatever the figures leave open. A row whose effect only untrusted figures show stays at the start's value (`primaryRadiusM`, `wanderRadPerM`, `wanderHi`), and the crown's balance over its foot is a figure of its own.
- 29 Dec 2026, host: the first climbed plane is refused; in leaf it was a thicket. No result is reported before it was seen in leaf in the real renderer, and how full a crown is of wood is a figure of its own.
- 29 Dec 2026, host: every climb of a broadleaf holds two limits, neither above today's preset of that species: twig length for each leaf, and the share of wood under 5 mm. Scans cannot see twigs that thin.
- 29 Dec 2026, host: the plane is climbed again after #541, with `shootOrthotropy` free, judging limb angle (near, middle and far third) together with crown width.
- 30 Dec 2026, host: the poplar's first climb over its second, whose top parts into columns. It is climbed again with the parted top as a limit and crown width counted more. The lime rows stay the proposal and are fitted again after #541.
- 30 Dec 2026, host: the twig limits are built into the search, and trees nobody has read are set aside for the next climbs.
- 30 Dec 2026, host: leaf over ground and leaf in a cubic metre of crown join the score of every climb, against a measured value where one is found, else no lower than today's tree.
- 30 Dec 2026, host: the leafy poplar is the choice, the narrow one stays beside it. Nothing ships before the owner has seen poplar, lime and beech. Found: no poplar preset or start exists in the repository, so there is none to change.
- Result and proposed rows: `.flow/evidence/trees-climb-towards-scans/RESULT.md`.
