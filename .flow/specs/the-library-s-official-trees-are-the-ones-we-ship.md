---
id: the-library-s-official-trees-are-the-ones-we-ship
title: "The library's official trees are the ones we ship"
---

## Goal

An official tree opened from the public library is the same tree the Studio, the package and the MCP server ship. Today it is a copy made once, when the library was seeded, and it never changes again.

Found by the owner on 25 Dec 2026: "the yoshino cherry when you play the year the leaves never get big?"

## What is known, and how

Measured on the live site on 25 Dec 2026 against master b023c3b61.

- `/?tree=yoshino-cherry` (the library's entry) sends its worker a family with `/element/length` 0.0146 m, `/bloom/displayPhase` 0.5 and `/bloom/opens` 0.47. The shipped preset has 0.11 m, 0.26 and 0.23. The library's leaves are 1.5 cm long at every season, and the year runs a quarter too early: yellow at 39.25, bare from 39.33 to 39.75.
- `/tree/yoshino-cherry` (the built-in preset) plays the year properly: bloom, growing leaves, a green summer, autumn colour, a bare winter.
- 0.0146 m is the preset's value from ccab236ea (19 Dec 2026), when small leaves stood in for a cherry in bloom; 88112df68 (#307) corrected it on 20 Dec.
- All eleven official entries differ from the shipped presets in 1 to 18 values, and all lack 23 rows added since (`library/hydrate.ts` fills those).
- Cause: `scripts/library-seed.mjs` writes `ON CONFLICT(id) DO NOTHING`, and the seed is run by hand. The rule "Stored trees are never rewritten" (`docs/public-library-deploy.md`) was written for what people publish and was applied to our own trees as well.

Unknown: whether any reader outside the Studio relies on an official entry staying as it was.

## Acceptance Criteria

- **R1:** An official tree has one source, the shipped presets. Opening it from the library, by a `?tree=<preset id>` link, in the Live page, through `GET /api/trees/<id>`, and as a library card's picture gives the shipped family, to the value. No hand step after a merge is needed for that.
- **R2:** A test changes a preset value and fails if any of those readers still returns the earlier one. It is red on today's master.
- **R3:** Trees people publish are stored and returned exactly as today; a test holds that.
- **R4:** Searching, paging, tags and the "official" filter of the library work as before, with the same eleven trees.
- **R5:** On a local build with a database seeded from the 19 Dec presets, the year of the Yoshino cherry is played from its library card, with large pictures of bloom, early summer, midsummer, autumn and winter. The other ten are opened once each.
- **R6:** After the deploy the live library is checked: all eleven equal the shipped presets.
- **R7:** `docs/public-library-deploy.md` says what holds for our own trees and what for published ones.

## Boundaries

- No published tree is changed or deleted; only the owner deletes library trees.
- No change to a species, to the season's course or to the npm package. How quickly a spring leaf reaches full size is `a-spring-leaf-is-full-size-within-weeks`.
- Prefer removing the stored copy's role over a job that keeps two copies equal.

## Decision Context

- 25 Dec 2026, host: lands after 0.6.0 is on npm, since master stands still until then. It carries the accepted Norway spruce (#380) into the library too, which would otherwise keep the old one.
- 25 Dec 2026, owner, asked whether all eleven official trees may switch to the shipped versions: "Yes, always show the current versions". That covers all eleven and closes the spec's one open question.
- 25 Dec 2026, builder: the stored row stays and lists the tree (its id, tags and date), and the API answers its names, family, seed, age and revisions from the shipped presets. Search, tags, paging and counts keep their SQL, and the live database needs no step. The card's picture is drawn from the presets in the page instead of a second request. Two things still follow the row: search reads the stored name (all eleven equal the shipped names today), and a new preset is listed once the seed has added it.

## Evidence

- `.flow/evidence/the-library-s-official-trees-are-the-ones-we-ship/RESULT.md`, with the pictures of R5. R6 is open until the deploy.
