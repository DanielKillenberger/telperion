---
id: a-saved-tree-opens-through-npm
title: A saved tree opens through npm as it does on the site
---

## Goal

A tree somebody saved opens the same wherever it is opened. Until now only the site could bring an older tree up to date, in `library/hydrate.ts`. Through npm the same tree was refused, or it opened with another tree's values and nobody was told.

## What was measured before

On master `7bec85e9a`, with four families the Library stored on 19 Dec 2026:

- `engine.build` refused all four: `/canopy/divergence is retired`.
- The Yoshino cherry at age 12, with that row taken out by hand, built without an error and had 0 flowers. Through the site's code it had 50,160.

The cause: "read these parameters" and "open this old tree" were one call, but a missing row means two things. In stated parameters it is the default tree's. In a saved tree it is younger than the tree.

## Acceptance Criteria

- **R1:** `TreeEngine.open(saved)` takes a bare family, or a document that holds one in `family` or `family_json`, and returns the whole family in today's parameters. The stored cherry and rosemary keep their flowers.
- **R2:** The core opens a saved tree in one place (`params/saved.rs`). npm, the Studio, the landscape, the gifts, the server function and the scripts all use it, and `library/hydrate.ts` is gone.
- **R3:** For every stored tree at hand the core gives what `hydrate.ts` gave.
- **R4:** What cannot be opened is refused by what stopped it: a row that is missing, unknown or retired with an effect, a document from a newer Telperion, a seed or age that disagrees with the family, an age no tree can be grown to. A gift's design is judged the same way before it is saved. The landscape and the species map, which go on without such a tree, warn in the console.
- **R5:** `engine.build` and `params::parse` read parameters as before, `engine.build` within the same 64 KiB.
- **R6:** A parameter that is added or removed later without an answer for older trees fails a test by name, the rows a tree may leave out included. The tests hold each saved form so far: the Library's families of 19 Dec 2026, bare, and a document of 0.6.2.
- **R7:** README and changelog state the promise: every tree saved with 0.6.0 or later, and every tree in the library, keeps opening through 1.x. It keeps its character; single twigs may differ.

## Boundaries

- npm trees from 0.5.0 and earlier are refused, with the version range and the migration guide in the message (host, 27 Dec 2026). They carry trunk lobes, which were replaced by something else, and lack 13 to 36 more rows. `docs/migration-0.6.0.md` converts a 0.5.0 family by hand.
- C and Unreal keep their reader. It now shares the core's list of what may stand beside a family, and answers as before. One refusal got clearer: a key written as a whole path (`"skeleton/seed"`) is now named in it too.
- `schema_revision` stays 1. It goes to 2 with 1.0.
- Links and trees kept in the browser are a species and what differs from it, not saved trees.

## Decision Context

- 27 Dec 2026, owner: saved trees keep opening through 1.x.
- 27 Dec 2026, host: the conversion is a table of steps, each with the newest `schema_revision` that needs it, because parameters will be renamed or removed once more before 1.0. Such a change adds a step.
- **The server function can load the core.** A local Pages build with `wrangler` bundled `telperion.wasm` as a module (0.8 MB zipped) and opened an old gift draft. So no second copy of the rules stays for the gifts.
- **The pages open through the renderer's module**, which they load anyway, so nobody downloads the core twice.
- **Cost.** `telperion.wasm` grows from 1,716,335 to 1,766,411 bytes (2.9 %), the renderer's module from 4,869,376 to 4,925,604 (1.2 %). Opening one tree takes about 3 ms in Node and 4 ms by the renderer's module.
- **A saved document may hold 1 MiB**, because it brings its sources along. The core judges that once, for npm and the renderer's module.
- **R3 was run over 405 trees:** the four fixtures, two local sets of candidates and the 11 trees of the live Library. All 405 were equal row by row and none was refused. The comparison needed the old file, so it is not kept as a test.
