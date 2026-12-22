---
id: anyone-can-add-their-own-tree-to-the-library
title: Anyone can add their own tree to the library
after: [studio-on-a-phone-shows-the-tree-first]
---

## Goal

Somebody who has made a tree they like, by hand in the Studio or by talking to their AI, puts it in the public library in under a minute, sees it standing there under their name, and can send the link to a friend. Owner, 23 Dec 2026: "focus should be that people can add their own". The launch film ends on this promise ("Yours is next.").

## Acceptance Criteria

- **R1:** Before anything changes, the whole way is walked as a newcomer on a computer (1280 x 900), on a phone (390 x 844) and from an AI client over MCP, on a local stack with the human check in its test mode. Every step, question, refusal and dead end is written down with a picture.
- **R2:** From a finished tree, publishing is in plain sight and asks only for what the library needs: a name for the tree, a name to show as its maker, and agreement to the licence, which has a sensible default explained in one sentence. Everything else (scientific name, tags, notes, sources) is optional, folded away and filled in from what is already known.
- **R3:** Every refusal says what to do next in plain words, beside the field it is about, and nothing typed is lost: after a failed human check, a lost connection, the hourly limit, or a tree too large to store.
- **R4:** After publishing, the person sees their tree in the library at once, marked as new, with one button that copies its link. The link opens that tree on another device.
- **R5:** From an AI client, the AI can prepare everything, and the person finishes with one human check in the Studio. The AI's reply tells them so and where.
- **R6:** The library shows a last tile, "Yours is next", that leads into making a tree, on the computer and on the phone. An empty or offline library still reads well.
- **R7:** Author and licence are remembered on that device for the next tree.
- **R8:** The existing browser test `tests/browser/public-library.mjs` runs to its end again and covers the way through (it cannot finish on master: publishing needs a live picture and the test holds the renderer).
- **R9:** On the live site, the owner publishes one real tree of their own and sees it in the library. No community tree has ever been published there (11 entries, all built in, on 23 Dec 2026), so whether the live human check works is unknown until then.

## Boundaries

- No accounts, likes, comments or moderation tools beyond the admin deletion that exists.
- The human check, the hourly limit, the size bounds and the validation stay as strict as they are.
- Nothing is published to the live library by an agent under this spec.
- Filling the library with our own species is `the-library-opens-with-over-two-hundred-species`.

## Decision Context

- Checked on 23 Dec 2026: the live site is built with a human-check key and shows a publish form; the API answers with 11 entries. The form asks for common name, scientific name, tags, author, licence, research notes and reference addresses.
- Not checked: which of these the server requires, whether the live secrets are set, and how the MCP path reads to a newcomer.

## Open Questions

None.
