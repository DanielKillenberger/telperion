---
id: every-new-tree-in-the-library-is-free-for-anyone
title: Every new tree in the library is free for anyone
after: [the-studio-leads-to-trees-nobody-has-named]
---

## Goal

A tree put into the library from now on may be used by anyone for anything, and nobody has to name its finder. The finder's name still stands on the tree.

Owner, 27 Dec 2026, on the claim dialog's "Anyone may use it, even in things they sell, as long as they name you. (CC BY 4.0)": "I don't think anyone should have to name the finder of a tree."

## Acceptance Criteria

- **R1 (one licence):** Every tree claimed or added is stored as CC0 1.0. The claim dialog and the form offer no choice. Both say, above the button, "Anyone may use your tree for anything, without naming you." with "(CC0 1.0)" small behind it, readable at 1280 and 390 px. A licence an earlier visit left in the browser changes nothing.
- **R2 (no silent change):** A request that names another licence, by the API, an AI client's tool or the seed script, is refused in one plain sentence and stores nothing. The tools ask for no licence.
- **R3 (what stands stays):** A stored tree keeps the licence its maker chose, and its card shows it. A tree started from one names the original, its maker and its licence in its notes, when it is added and when it is claimed. So does a tree reached from one by the explorer's steps, on the page or by an AI client.
- **R4 (the name stays):** The finder's or maker's name shows on the card and the page as before.
- **R5 (said everywhere):** README, CHANGELOG, the deploy guide and the AI client's instructions say it.

## Boundaries

- Nothing in the live library is changed. On 27 Dec 2026 it held 11 trees, all our own, by "Telperion" under MIT; none by a visitor.
- The software's own licence is not touched, nor that of our own species. They ship with the software under MIT, and `scripts/library-seed.mjs` goes on listing them so.

## Decision Context

- Owner, 27 Dec 2026: the quote above. Host, the same day: CC0 1.0 as the licence, the wording, and refusal instead of a silent change.
- The notes of a tree started from another stay editable in the form, as before this change.
