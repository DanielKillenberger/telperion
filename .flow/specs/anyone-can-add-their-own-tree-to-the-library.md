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
- **R6:** The library shows a last tile, "Yours is next", that leads into making a tree, on the computer and on the phone. An empty or offline library still reads well. On a large screen the library uses the full width: columns follow the width, cards keep a comfortable size, and search, count, "Add yours" and Close stay in reach while it scrolls; the phone keeps two columns. Filled with about 200 trees it opens quickly, scrolls smoothly and loads pictures as they come into view (1280, 1920 and 390 wide).
- **R7:** Author and licence are remembered on that device for the next tree.
- **R8:** The existing browser test `tests/browser/public-library.mjs` runs to its end again and covers the way through (it cannot finish on master: publishing needs a live picture and the test holds the renderer).
- **R9:** On the live site, the owner publishes one real tree of their own and sees it in the library. No community tree has ever been published there (11 entries, all built in, on 23 Dec 2026), so whether the live human check works is unknown until then.
- **R10:** A tree somebody published stays openable and looks the same after a later release adds parameters. An ordinary test names a new parameter row that has no answer for an older stored tree.

## Boundaries

- No accounts, likes, comments or moderation tools beyond the admin deletion that exists.
- The human check, the hourly limit, the size bounds and the validation stay as strict as they are.
- Nothing is published to the live library by an agent under this spec.
- Filling the library with our own species is `the-library-opens-with-over-two-hundred-species`.

## Decision Context

- Checked on 23 Dec 2026: the live site is built with a human-check key and shows a publish form; the API answers with 11 entries. The form asks for common name, scientific name, tags, author, licence, research notes and reference addresses.
- Not checked: which of these the server requires, whether the live secrets are set, and how the MCP path reads to a newcomer.
- R10 added (host, 23 Dec 2026). Reproduced on 3786ef377: families stored under revision 50684d316464c391 were refused with "Missing /material/innerBarkRed", and those that flowered had none left (rosemary 8,584 florets before #307, 0 after).
- R6's full width and 200 trees added (host, 23 Dec 2026). The library grows to 3,840 px and its cards keep their size; at 3840 x 2160 about 140 of the 200 trees stand in one view (host, 23 Dec 2026).
- An older tree keeps its look by moving its flower opening, not its display phase (builder, 23 Dec 2026). Before #307 a tree stood in full leaf whatever date its flowers opened. One display phase cannot show both for a deciduous tree that flowers in spring, so the tree is displayed in summer (0.5) and `opens` moves to put its flowers at the same point. #307 moved the presets' own default the same way, from 0.3 to 0.45.
- The way in is called "Add to library" everywhere, and the form says "Everyone can see it at once, and you cannot take it back yourself." (host, 23 Dec 2026).
- A maker cannot take a tree back; only the owner deletes (owner, 23 Dec 2026: "No, keep it as it is: only I can delete"). The form says so above its button.
- One portrait for every card (host, 23 Dec 2026): a visitor's tree is drawn by the same painter as the built-in and seeded ones, off the page, without the ground. This replaces the live canvas picture of `webgpu-library-thumbnails`. The stored picture stays opaque, so the server's check of it is unchanged; the card has the picture's own colour, and no square shows (builder, 23 Dec 2026).
- An untouched built-in or library tree is not offered; the form says whose it is and leads to Sculpt (host, 23 Dec 2026). Its age and its seed alone do not make it another tree; an AI client is refused in the same words (builder, 23 Dec 2026).
- A tree that was pruned, grew around obstacles or is shown at an earlier year is not offered as it stands, because the library keeps only its parameters. The form says so and offers the way back to the open-sky tree. A blend that is all one tree is that tree (builder, 23 Dec 2026).
- The licence default is CC BY 4.0: anyone may use the tree and must name its maker (builder, 23 Dec 2026).

## Open Questions

None.
