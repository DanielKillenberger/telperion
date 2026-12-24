---
id: the-address-follows-the-tree-an-agent-chooses
title: The address follows the tree an agent chooses
---

## Goal

When an agent puts a library tree on the Studio page with `select_preset`, the address stays on the tree that was there before. Reloading, sharing or bookmarking the page then shows another tree. The address should always name the tree on the canvas.

## Acceptance Criteria

- **R1 The chosen tree.** After `select_preset` of library tree B, on a page opened as `/?tree=A` or with no library tree open, the address names B. Reloading it shows B.
- **R2 Edits.** A patch to B keeps B in the address with its age, seed and overrides, as it does when a person opens B from the library and edits it.
- **R3 Steps back.** When the agent or the person goes back to a step before the selection, the address names the tree that step shows.
- **R4 A refused selection.** A selection that is refused, fails to load or is overtaken by a newer one changes neither the tree nor the address.
- **R5 History.** One selection adds one entry to the browser's history. Back shows A under A's address, Forward shows B under B's.
- **R6 One source.** The library id is kept with the tree itself and the address is read from it. `origin`, which compares parameters to decide whether the address is right, goes.
- **R7 Seen.** A test for each of R1 to R5, and one run in a real browser with the MCP session paired.

## Boundaries

- Gifts, saved looks, blends and the two-tree page keep their addresses as they are.
- The MCP tools' names, inputs and answers do not change.

## Decision Context

- Written by the check-tool worker and published by the host on 24 Dec 2026: a defect fix that changes no owner decision.
- Seen on 23 Dec 2026 while building `check_tree`, on the code before that change too: opened as `/?tree=A`, the page still says A after B was selected, and with no tree opened before it says `/tree/european-beech`.
- Where it comes from: `select_preset` calls `host.open(id)` and applies the parameters. A person's click goes through `showLibraryTree` in `apps/studio/GrowerDev.tsx`, which also sets `remoteId` and `remoteBaselineRef`, from which `routeFromStudioState` makes the address.
- Calling `showLibraryTree` from the tool is not enough by reading: its id lives beside the parameters, so a step back would restore A's parameters under B's id. This has not been tried.
- An effect that repaired the id after the fact was tried in that build and dropped, because a refused or overtaken selection could still leave the wrong one. The issue text now asks `sameEntry` at every render whether the address belongs to the tree, and leaves the link out when it does not.

- Built: the address is read from the timeline's step that stands, not from an edit still growing, so a selection reaches it only when its tree is there.
- `origin` went, and with it the `link` that carried it to the tools and the form: the entry's address comes from the tree.
- Saved looks (host, 24 Dec 2026): when an agent selects library tree B on a page opened as `/?look=L`, the address says `/?tree=B`. The boundary means that a look keeps its address while the look, or a change of it, is what the page shows. A step back gives the look's address again.

## Friction

What slowed the build, and what became of it.

- **No test reached the Studio page's address.** The page's logic sits in one component and the unit tests run without a page. Fixed here: `npm run test:studio-address` drives the page with a paired agent in CI.
- **`npm run dev` has no library.** The live proof needed a stand-in for `/api/trees`, about 5 minutes. No change proposed; the full library runs under `wrangler pages dev`.
- **A selection sent right after a refused build is refused with the old error.** Until the earlier tree is built again, `rendered` in `apps/studio/fit/session.ts` still reads the last build's error. It was so before this change, and neither tree nor address changes. It failed one CI run of the page test, which now waits for the tree. Proposed as its own defect: an edit answers for its own build only.

## Open Questions

None.

## Review

Flow-Review: 4560f291afdf4095347634819abe6f467f45f885 NEEDS_WORK round=1 by=openai/gpt-6-astra family=other lenses=1/1 declined=S1
Flow-Review: 3487058b34d70849a06e209475aaf0c74343d37f NEEDS_WORK round=2 by=openai/gpt-6-astra family=other lenses=1/1 declined=S1
Flow-Review: 3560e90851828bd3e772b423e0e24f26e6327894 SHIP round=3 by=openai/gpt-6-astra family=other lenses=1/1 declined=S1
