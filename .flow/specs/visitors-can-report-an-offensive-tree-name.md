---
id: visitors-can-report-an-offensive-tree-name
title: Visitors can report an offensive tree name
---

## Goal

Anybody may name a tree in the public library, and the name is up at once for everybody. A visitor who meets an offensive one has no way to say so, and the owner no way to hear of it. A visitor can report the name of a tree or of its maker, and the owner reads the reports and decides. The owner agreed on 30 Dec 2026 that this comes before 1.0.

## Acceptance Criteria

- **R1:** An opened community tree and a claimed find have a quiet "Report this name" under Tree actions. A tree nobody has named and an official one have none.
- **R2:** One tap opens a small confirm that shows the name and its maker, with an optional short reason. Afterwards it says a plain thank you. A refusal says what to do next and keeps what was typed.
- **R3:** It works with the keyboard and on a phone, its touch targets are at least 44 px high, and it reads well at 1280x900, 390x844 and 375x812.
- **R4:** `POST /api/trees/:id/report` stores the tree's id, the reason (plain text, at most 300 characters) and the time. Bad input is refused by name, and so is a tree that is not a published community tree.
- **R5:** A report passes the checks a publication passes: the human check, whose host must match, and 5 an hour and 20 a day for one visitor. It takes nothing from what that visitor may publish. `[inferred]`
- **R6:** The same visitor reporting the same tree again within the ledger's day is thanked and counts once. The first of two reports is kept; of two sent at the same moment, either may be the first.
- **R7:** The report itself holds nothing about who sent it. The rate ledger keeps what it keeps for a publication, a salted hash with a time, for the same day.
- **R8:** A report hides nothing and changes no tree.
- **R9:** `GET /api/admin/reports` lists each reported tree with its names, count, newest reason and newest time, the latest first. It asks the same guard as the other admin routes, which stays as it is.
- **R10:** While the table is not there, reporting and the list answer 503 with "Reports are not available yet", nothing is charged, and everything else works as before.
- **R11:** Deleting a tree deletes its reports. `[inferred]`

## Boundaries

- No hiding, no threshold and no message to anybody: only the owner deletes trees, by the route there is.
- No page for the owner. The list is JSON, like the rest of moderation.
- The admin guard, sign-in, tokens and access settings stay as they are.
- The migration on the production database is run by the host.

## Decision Context

- **Under Tree actions, not on the tree's title.** That menu stands on every opened tree, on a computer and a phone, and already holds "Claim this tree". A button beside the title would be read as part of the tree.
- **The publishing ledger, under other hashes.** A report's hash is taken over the visitor and the word report, and one more over the tree too. Both lie in `rate_limits` and go with it after a day, so no second store of visitors is needed, and a report never uses up a publication.
- **Counting twice after a day.** Knowing a visitor for longer means keeping them for longer. A count is a hint for the owner and decides nothing.
